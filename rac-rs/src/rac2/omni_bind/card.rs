//! [b79 S] Memory-card events for the script mods on R&C2 (ABI 1.2 `saving`, `save_loaded`, and the front-end flag `new_game` needs): read
//! from retail's card state machine, never written. R&C1's twin is rac1/omni_bind/card.rs; the facts are in rac2/notes_card.md.
//!
//! Retail's card state machine is FUN_00299898 (boot code, run once per field) with its words in boot data [C rac2/notes_card.md], the same
//! address on every level; on the USA disc 0x80 lower (`omni_bind::usa_boot`, RES_SEGS run 0x133c00..0x13ff04 = -128) [C USA dumps
//! b71/m/d_ld_usa]:
//! - `0x1395bc` the state, `0x1395c4` the queued command (-1 none; 0xd load, 0x13 whole save, 0xf autosave), `0x1395c8` the queued port
//!   (NOT a slot: 0 / [0x1395a8]), `0x1395cc` the result (0 when the state machine takes a command, an error code 0x0e..0x2718 on failure).
//! - `0x139478` (i16, port 0's record at 0x139460 + port * 0xa0) the CURRENT SAVE SLOT: the menu writes it BEFORE it queues 0xd / 0x13
//!   (FUN_002df6d0 and its twin, the Load page), the autosave (0xf) writes the slot it holds; 0..=3 (the Load page's cursor stops at 3),
//!   -1 / -2 / -4 = none / no card. (`0x13947a` is the summary scan's slot, 0x17 is NOT a load.)
//! - States: 0xd -> 0xe full load (open mode 1, block A to 0x1a2c28, block B to 0x1a5428), 0x17 summary scan of the slots, 0xf -> 0x10
//!   autosave write (open mode 2), 0x13 -> 0x14 whole save, 0 / 1 / 2 idle polling. Every end goes to state 0.
//!
//! Once per field (`events::send`, after the EE ran the field, before the mods' `on_frame`):
//! - `saving(slot)` when the state enters 0x10 / 0x13 / 0x14: the slot of the open `saveN.bin`, else the current-slot word (set before the
//!   command was queued, so it is the slot written). Neither known: wait for the file, or the write's end (then the current slot).
//! - `save_loaded(slot)` when the state leaves 0xd / 0xe with the result word 0 (a failed load ends with an error code and sends nothing).
//! - [PC] a session started from a savestate (`RAC2_STATE`, an F9 quick load = a new process): one `save_loaded(current slot)` at the first
//!   field inside a level with a slot and an idle card, so a mod reads the store of the slot the state plays in (the store is the slot's
//!   last CARD save; an F5 quick save does not snapshot it).
//! `front(ram)`: the front end for `new_game` (engine newgame.rs `FrontWatcher`): the level word is -1 (the title, also after Quit Game) or
//! a full load runs (the load writes the save's level word before it ends [C USA d_ld_usa ram00760: level 0 in state 0xe]). New Game leaves
//! it with the level word 0 (Aranos: the intro flight [C hf1/fo2/dumps_no 830..1400]) and no load = `new_game(false)`.
//!
//! RAC_OMNI_TRACE prints every change of the words (`omni-trace: tick N card ...`).

use rac_engine::omni::Event;
use std::sync::Mutex;

/// PAL boot-data addresses [C notes_card.md].
pub const STATE: u32 = 0x13_95bc;
pub const CMD: u32 = 0x13_95c4;
pub const TARGET: u32 = 0x13_95c8;
pub const RESULT: u32 = 0x13_95cc;
pub const CURRENT: u32 = 0x13_9478;
/// The game's save slots are 0..SLOTS.
pub const SLOTS: i32 = 4;
/// The level word's value outside a level (title, front end).
pub const NO_LEVEL: i32 = -1;
/// Levels are 0..LEVELS (omni_bind `BASE.levels`).
const LEVELS: i32 = 27;

/// Writing states: autosave and whole-image write.
pub fn is_writing(state: u32) -> bool {
	matches!(state, 0x10 | 0x13 | 0x14)
}

/// Full-load states (0x17, the summary scan, is not one).
pub fn is_loading(state: u32) -> bool {
	matches!(state, 0xd | 0xe)
}

fn slot(s: i32) -> Option<i32> {
	Some(s).filter(|s| (0..SLOTS).contains(s))
}

/// The words one field shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
	pub state: u32,
	pub cmd: i32,
	pub target: i32,
	pub result: i32,
	/// The current-slot word (i16), as read.
	pub cur: i32,
	/// The level word (the game's `level_word`).
	pub level: i32,
	/// The slot of the `saveN.bin` card file the game has open, if any.
	pub fd_slot: Option<i32>,
	/// The read / write position of that file (trace only).
	pub fd_pos: u32,
}

/// What the card did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardEvent {
	Saving(i32),
	SaveLoaded(i32),
}

/// `"save3.bin"` -> 3; anything else None.
pub fn slot_of_name(name: &str) -> Option<i32> {
	let n = name.strip_prefix("save")?.strip_suffix(".bin")?;
	if n.len() != 1 {
		return None;
	}
	n.parse().ok()
}

/// The front end for `new_game`: no level, or a full load in progress.
pub fn front_of(w: &Words) -> bool {
	w.level == NO_LEVEL || is_loading(w.state)
}

#[derive(Debug, Default)]
pub struct CardWatcher {
	/// The state of the last field (None before the first).
	prev: Option<u32>,
	/// The slot of the load in progress.
	loading: Option<i32>,
	/// A write was entered and its slot is not known yet.
	pending: bool,
	/// [PC] The session started from a savestate and its one `save_loaded` is not sent yet.
	start: bool,
	/// The words of the last field (for the trace line).
	last: Option<Words>,
}

impl CardWatcher {
	/// `from_state`: the session started from a savestate (one `save_loaded` once the state plays in a level).
	pub fn new(from_state: bool) -> CardWatcher {
		CardWatcher { start: from_state, ..CardWatcher::default() }
	}

	/// True when the words differ from the last field's (the trace prints a line then).
	pub fn changed(&mut self, w: &Words) -> bool {
		self.last.replace(*w) != Some(*w)
	}

	/// The events of this field.
	pub fn step(&mut self, w: &Words) -> Vec<CardEvent> {
		let mut out = Vec::new();
		let prev = self.prev.replace(w.state).unwrap_or(0);
		let cur = slot(w.cur);
		let fd = w.fd_slot.and_then(slot);
		if is_writing(w.state) && !is_writing(prev) {
			match fd.or(cur) {
				Some(s) => out.push(CardEvent::Saving(s)),
				None => self.pending = true,
			}
		} else if self.pending {
			if let Some(s) = fd.filter(|_| is_writing(w.state)) {
				out.push(CardEvent::Saving(s));
				self.pending = false;
			} else if !is_writing(w.state) {
				// The write ended without a slot ever seen: the current slot, if any.
				self.pending = false;
				out.extend(cur.map(CardEvent::Saving));
			}
		}
		if is_loading(w.state) {
			if let Some(s) = fd.or(cur) {
				self.loading = Some(s);
			}
		} else if is_loading(prev) {
			// A load that failed ends with an error code in the result word.
			if let Some(s) = self.loading.take().filter(|_| w.result == 0) {
				out.push(CardEvent::SaveLoaded(s));
			}
		}
		if self.start && (0..LEVELS).contains(&w.level) && !is_loading(w.state) && !is_writing(w.state) {
			// [PC] The first field a savestate plays in a level: its slot (none: nothing, ever). A real load in this field replaces it.
			self.start = false;
			if !out.iter().any(|e| matches!(e, CardEvent::SaveLoaded(_))) {
				out.extend(cur.map(CardEvent::SaveLoaded));
			}
		}
		out
	}
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The words out of a RAM image (`map`: applied after `va`; the identity in the game, a disc's map in tests) and the open card file.
pub fn words_of(ram: &[u8], map: impl Fn(u32) -> u32, level_word: u32, fd: Option<(i32, u32)>) -> Words {
	Words {
		state: rd(ram, map(va(STATE))),
		cmd: rd(ram, map(va(CMD))) as i32,
		target: rd(ram, map(va(TARGET))) as i32,
		result: rd(ram, map(va(RESULT))) as i32,
		cur: rd(ram, map(va(CURRENT))) as u16 as i16 as i32,
		level: rd(ram, level_word) as i32,
		fd_slot: fd.map(|f| f.0),
		fd_pos: fd.map_or(0, |f| f.1),
	}
}

/// [b79 P1] The card words are boot data (below `OVL_LO`): `va` gives the same address in every USA scope as the boot-data map
/// (`omni_bind::usa_boot`; unit test `card_words_route_the_same_in_every_usa_scope`), so the machine's reads pass them through `va` and
/// `words_of`'s own map is the identity (tests give it a disc's map with `va` = PAL).
fn map(a: u32) -> u32 {
	a
}

fn va(pal: u32) -> u32 {
	crate::disc_usa::va(pal)
}

/// The words out of the machine: RAM and the open card files.
pub fn read(c: &ee_oracle::cpu::Cpu) -> Words {
	let fd = c.mc.fds.iter().flatten().find_map(|f| f.path.last().and_then(|n| slot_of_name(n)).map(|s| (s, f.pos)));
	words_of(&c.mem.ram, map, rac_engine::omni::game::get().level_word, fd)
}

/// [b80 R m2] The front-end flag with a memory: a load counts as front end only when it STARTED while the level word was -1 (title, front
/// end). A load begun inside a level (retail's pause Load page, if it loads there) or a failed load on level 0 is not the front end: it
/// must not send title events, a title prescan or a `new_game(false)` once it ends.
#[derive(Debug, Default)]
pub struct FrontTracker {
	/// A load is running and it began with the level word at -1.
	from_front: bool,
	prev_loading: bool,
}

impl FrontTracker {
	pub fn step(&mut self, w: &Words) -> bool {
		let loading = is_loading(w.state);
		if loading && !self.prev_loading {
			self.from_front = w.level == NO_LEVEL;
		} else if !loading {
			self.from_front = false;
		}
		self.prev_loading = loading;
		w.level == NO_LEVEL || (loading && self.from_front)
	}
}

/// `mods_omni::tick`, before the host's tick: the front-end flag (`omni::note_front`) out of the RAM.
pub fn front(ram: &[u8]) -> bool {
	static T: Mutex<Option<FrontTracker>> = Mutex::new(None);
	let w = words_of(ram, map, rac_engine::omni::game::get().level_word, None);
	T.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(FrontTracker::default).step(&w)
}

/// `Game::card`: this field's events, once per field from the host's `events::send` (only while events can reach a loaded mod).
pub fn events(c: &ee_oracle::cpu::Cpu, tick: u64) -> Vec<Event> {
	static W: Mutex<Option<CardWatcher>> = Mutex::new(None);
	let mut g = W.lock().unwrap_or_else(|e| e.into_inner());
	let w = g.get_or_insert_with(|| CardWatcher::new(crate::states::start_dir().is_some()));
	let words = read(c);
	if w.changed(&words) {
		rac_engine::omni::trace_line(tick, || {
			format!(
				"card state {:#x} cmd {} target {} result {} cur {} level {} open file slot {:?} pos {}",
				words.state, words.cmd, words.target, words.result, words.cur, words.level, words.fd_slot, words.fd_pos
			)
		});
	}
	w.step(&words)
		.into_iter()
		.map(|e| match e {
			CardEvent::Saving(s) => Event::Saving(s),
			CardEvent::SaveLoaded(s) => Event::SaveLoaded(s),
		})
		.collect()
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
