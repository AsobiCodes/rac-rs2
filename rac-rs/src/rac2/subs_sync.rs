//! [PC] The "Subtitles" row (user 2026-11-11, "Yes, add both") kept in step with the game's own Subtitles byte `addrs::SUBS_ON`
//! (0x1a7c1e, the Options > Subtitles item retail PAL v1.00 never shows [C rac2/notes_menus.md item 5]; the movie subtitles are
//! drawn while it is nonzero, item 7 / movie_subs.rs). The byte is in the card's Options block (save table entry 0x26 =
//! {0x1a7c18, 0x28} [C 0x256138]), so a loaded save brings its own value: both ways, then.
//! - Row -> byte: the row's value is written into the byte at the first look and whenever the row changes (menu or launcher).
//! - Byte -> row: when the game changed the byte (a loaded save), the row follows it (`subtitles=` in pc_options.txt).
//! Off (the default) with a byte of 0 = nothing is ever written (retail).
use std::sync::Mutex;

/// What the game thread does this field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
	None,
	/// Write the game's byte (the row changed, or the first look).
	Byte(u8),
	/// Write the row (the game changed the byte).
	Row(bool),
}

/// `seen` = the byte as the last field left it (None: first look), `byte` = now, `row` = the row in force.
pub fn decide(seen: Option<u8>, byte: u8, row: bool) -> Act {
	let on = byte != 0;
	if on == row {
		return Act::None;
	}
	match seen {
		Some(s) if s != byte => Act::Row(on),
		_ => Act::Byte(row as u8),
	}
}

static SEEN: Mutex<Option<u8>> = Mutex::new(None);

/// [b75 O] The byte the modern Options list's Subtitles row (USA, `modern_optlist_set::act`) wrote: the next `watch` turns the row
/// after it as after any change of the byte, but prints no "the game's byte changed" line for it (the list logs its write).
/// [b76 A, review O-n5] With the number of `watch` calls when it was made: only the next `watch` takes it.
static LIST: Mutex<Option<(u8, u64)>> = Mutex::new(None);

/// [b76 A] The number of `watch` calls so far (a replay and the fields before `LANG_WATCH_FROM` make none).
static WATCHES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Game thread: the Options list row is writing `v` into the byte (before the next field).
pub fn note_list(v: u8) {
	*LIST.lock().unwrap_or_else(|e| e.into_inner()) = Some((v, WATCHES.load(std::sync::atomic::Ordering::Relaxed)));
}

/// [b76 A, review O-n5] The note the `watch` call number `calls` (the calls before it) may take: one made after the previous
/// `watch` call. A note made in a replay or before `LANG_WATCH_FROM` (no `watch` ran after it, or none ran before it) is dropped,
/// so it never silences a later genuine "game's byte changed" line. Pure.
fn fresh(note: Option<(u8, u64)>, calls: u64) -> Option<u8> {
	note.filter(|&(_, at)| calls >= 1 && at == calls).map(|(v, _)| v)
}

/// Whether the byte `now` is the list row's own write (taken at every look: a later change is the game's again). Pure over `note`.
fn own(note: Option<u8>, now: u8) -> bool {
	note == Some(now)
}

/// Game thread, every field from `options::LANG_WATCH_FROM` (host/game.rs).
pub fn watch(m: &mut ee_oracle::Machine) {
	crate::modern_rows_input::sync(m); // [b45 P2] the Left / Right and Up / Down rows -> the game's camera words
	// (host/game.rs calls this for live runs only: a replay must not write the player's options or the game byte.)
	let byte = m.rd8(crate::disc_usa::va(crate::addrs::SUBS_ON));
	let row = crate::modern_rows_video::subtitles(&crate::options::get());
	let calls = WATCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	let list = own(fresh(LIST.lock().unwrap_or_else(|e| e.into_inner()).take(), calls), byte);
	let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
	match decide(*seen, byte, row) {
		Act::None => *seen = Some(byte),
		Act::Byte(v) => {
			// [J2W] REVIEW_B m1: never a write where the JP map has no place for the byte
			if let Some(a) = crate::disc_usa::va_known(crate::addrs::SUBS_ON) {
				m.cpu.mem.wr8(a, v);
				crate::pc_rec::note_write(crate::pc_rec::Stage::After, a, &[v]); // a replay writes it as made (pc_rec.rs)
			}
			*seen = Some(v);
			eprintln!("rac2: Subtitles row {}: the game's Subtitles byte set", if v != 0 { "On" } else { "Off" });
		}
		Act::Row(on) => {
			*seen = Some(byte);
			if !list {
				eprintln!("rac2: the game's Subtitles byte changed (boot, a loaded save or the game's own page): Subtitles row {}", if on { "On" } else { "Off" });
			}
			if let Err(e) = crate::options::change(|o| crate::modern_rows_video::set(o, crate::modern_rows_video::KEY_SUBTITLES, on)) {
				eprintln!("rac2: PC options: cannot save subtitles: {e}");
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn row_and_byte_stay_in_step() {
		// Default: Off and 0, nothing written.
		assert_eq!(decide(None, 0, false), Act::None);
		assert_eq!(decide(Some(0), 0, false), Act::None);
		// First look with the row On: the byte follows.
		assert_eq!(decide(None, 0, true), Act::Byte(1));
		// The row changed (byte unchanged since the last field): the byte follows.
		assert_eq!(decide(Some(1), 1, false), Act::Byte(0));
		assert_eq!(decide(Some(0), 0, true), Act::Byte(1));
		// The game changed the byte (a loaded save): the row follows.
		assert_eq!(decide(Some(1), 0, true), Act::Row(false));
		assert_eq!(decide(Some(0), 1, false), Act::Row(true));
		// Any nonzero byte is On.
		assert_eq!(decide(Some(2), 2, true), Act::None);
	}

	// [b75 O] item 8: the Options list row's own write turns the row without the "game changed the byte" line; a note that does not
	// match the byte now (the game wrote again, or the write never landed) is the game's change.
	#[test]
	fn the_list_rows_own_write_is_not_the_games() {
		assert!(own(Some(1), 1) && own(Some(0), 0));
		assert!(!own(None, 1) && !own(Some(1), 0));
		assert_eq!(decide(Some(0), 1, false), Act::Row(true), "the row still follows the byte");
	}

	// [b76 A, review O-n5] A note no `watch` call took in time (a replay, before LANG_WATCH_FROM, an older field) is dropped.
	#[test]
	fn a_note_from_before_the_watch_ran_is_dropped() {
		assert_eq!(fresh(Some((1, 5)), 5), Some(1), "made after the 5th call: the 6th takes it");
		assert_eq!(fresh(Some((1, 4)), 5), None, "made before an earlier call: stale");
		assert_eq!(fresh(Some((1, 0)), 0), None, "made before the first call (replay / before LANG_WATCH_FROM)");
		assert_eq!(fresh(None, 3), None);
	}
}
