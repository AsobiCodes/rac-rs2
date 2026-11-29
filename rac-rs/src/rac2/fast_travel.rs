//! [b56 Q4] Fast travel (R&C1 parity: its row Game -> Fast travel). Default OFF (key `fasttravel=on` in pc_options.txt): nothing runs,
//! nothing is written, retail's whole flight plays. R&C2 PAL, SCES-51607; facts in `E:\ratchet\rac2\notes_fast_travel.md`.
//!
//! WHAT RETAIL DOES [C boot ELF decomp FUN_002e91b0 + FUN_00294370, bank states fg1 0013..0578]: a trip to another planet is the ship's
//! warp flight, game mode 6 with the flight type word `FLIGHT` (0x152ca0, u16) = 2. The level loader (FUN_00294370) is a state
//! machine on `LOADER` (0x1a7300): states 0 and 1 start the reads, state 2 waits while `HOLD` (0x1a7304) is set, states 3..5 finish
//! the load. The flight function runs 3 to 4 random segments of about 180 fields (`t` = field in the segment, `len` = its length, both in
//! the flight's state block); at each segment end: `LOADER < 2` resets the segment count `SEG` (0x152ce8) to 0 (the flight goes on), with
//! `SEG > 1` it clears `HOLD` and returns 1 at once (the loader goes on, the flight draws nothing more), else it starts the next segment.
//! So retail ends the flight at the first segment end after the loader reached state 2, and always plays the closing segment.
//! The closing segment is started by retail's `SEG == 1` branch [C SCES_516.07.c 98685-98697]: scene word 0x152ce4 = 4, the three
//! flight sound handles 0x1b2130 / 0x1b2134 / 0x1b213c freed, `HOLD` = 0 (the loader goes on to states 3..5 while the closing
//! segment plays), the planet picture (FUN_002e8ef8). The landing on the new planet is NOT part of the flight function: it is the
//! new level's own arrival scene after the trip loop returned [C 100711-100757; Off run b57\F\runs\off5: closing segment 1100-1150,
//! arrival scene 1200-1450 in the new level].
//!
//! WHAT THIS DOES ([b57 F] review m1: SEG is never written, retail's own branches end each segment): while the flight is in force
//! and `HOLD` is set, the fade word is kept black (1.25: the flight takes 0.25 off per field). From `LOADER >= 2` on, every random
//! segment is cut short by setting its clock `t` to `len` (the flight's next tick takes the segment-end branch): the first such end
//! starts one random segment (`SEG` 0 -> 1), the next one runs retail's closing branch above (sounds freed, `HOLD` cleared, scene 4).
//! The closing segment is cut short the same way once the loader is done (state 5 and 0x189e84 != -1: retail's own "return 1"
//! test), so the new level gets everything the closing segment normally gives it, only unseen. Black stays until the mode leaves 6;
//! then the fade word is put back to 0.0 when it still holds the 1.25 written here. Every write is made only while the flight
//! function is still at the found address with the same operands (the departed level image is still in memory).
//!
//! WHERE THE WORDS ARE: `FLIGHT`, `LOADER`, `HOLD`, `SEG` sit below 0x1a8000 and are the same in every level image. The fade word and
//! the flight's state block (0x1b8840 in the boot image) move per level image (+0x340 .. +0x5e80): they are read from the flight
//! function's own code, which every level image carries at its own address: its prologue is searched in RAM, its first two
//! `lui` + load / addiu operands are the fade word (lwc1) and the block (addiu), `t` = block + 0x34, `len` = block + 0x40 [C 15
//! flight banks: the offsets of both words from the block are the boot image's in each of them; t 13..119, len 122 / 180 / 188 / 198].
//! Written only when every read looks like a running flight; replays never run it (host/game.rs calls it for live fields only), writes
//! are recorded for a replay of the session (pc_rec.rs).
use rac_engine::pcopts::PcOptions;
use std::sync::Mutex;

/// Options file key; values `on` / `off`, absent = off.
pub const KEY: &str = "fasttravel";

/// The flight type word (u16): 2 = the warp flight between planets.
const FLIGHT: usize = 0x152ca0;
/// The level loader's state (u32), its hold (u32) and the flight's segment count (u32).
const LOADER: usize = 0x1a7300;
const HOLD: usize = 0x1a7304;
const SEG: usize = 0x152ce8;
/// Loader state at which retail's flight may end, and the segment count of the closing segment.
const LOADER_READY: u32 = 2;
const LAST_SEG: u32 = 2;
/// The loader's last state [C FUN_00294370 case 5; it waits on the word 0x189e84 there, != -1 = done]. Used by the tests only.
#[cfg(test)]
const LOADER_LAST: u32 = 5;
/// Black: the flight takes 0.25 off its fade word per field before it draws.
const BLACK: f32 = 1.25;
/// The flight function's first words (boot 0x2e91b0): prologue, saves of s1 s4 s0 s2 s3 s5.
const PROLOGUE: [u32; 7] = [0x27bd_ff40, 0xffb1_0068, 0xffb4_0080, 0xffb0_0060, 0xffb2_0070, 0xffb3_0078, 0xffb5_0088];
/// Where the flight function can be (the boot image's copy 0x2e91b0 and the level images' copies 0x35.... .. 0x3a....).
const CODE: std::ops::Range<usize> = 0x2c_0000..0x80_0000;
/// Offsets of `t` and `len` in the state block.
const T_OFF: u32 = 0x34;
const LEN_OFF: u32 = 0x40;

/// The key's value: on only for "on" (any case).
pub fn on(o: &PcOptions) -> bool {
	o.extra_get(KEY).is_some_and(|v| v.trim().eq_ignore_ascii_case("on"))
}

/// The row was set (modern menu or launcher): writes or clears the key; true = the options file changed.
pub fn apply(o: &mut PcOptions, v: bool) -> bool {
	let was = on(o);
	o.extra_set(KEY, v.then(|| "on".to_string()));
	was != v
}

/// The words of the running flight function: where its fade word and its state block are in this level image.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Words {
	fade: u32,
	t: u32,
	len: u32,
}

/// What one field does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
	Nothing,
	/// Keep the fade black.
	Black,
	/// Black, and end the running segment at the flight's next tick (`t` = `len`; retail's own segment-end branch runs).
	Skip,
}

/// Pure: the field's action from the loader state, its hold, the segment count and whether this file already skips this flight.
/// `_loader_done` (state 5 and its word set) does not change the result: the closing segment plays whole either way; the caller
/// passes false and the parameter only keeps the table test's input.
fn decide(loader: u32, hold: u32, seg: u32, _loader_done: bool, skipping: bool) -> Act {
	if hold == 0 && !skipping {
		return Act::Nothing; // not held (no trip's load), or retail's closing segment already runs (the row went On mid-flight)
	}
	// The closing segment plays whole (black): the new level's arrival scene depends on what it builds up over its length.
	if seg < LAST_SEG && loader >= LOADER_READY {
		Act::Skip
	} else {
		Act::Black
	}
}

/// Pure: the two operands of the flight function's code: the first `lui` + load (the fade word, the first access) and the first
/// `lui` + `addiu` after it (the state block). None when the code does not have that shape.
fn words_of(code: &[u32]) -> Option<Words> {
	let sx = |v: u32| (v & 0xffff) as u16 as i16 as i32;
	let mut hi = [None::<u32>; 32];
	let (mut fade, mut blk) = (None, None);
	for &w in code {
		let (op, rs, rt) = (w >> 26, ((w >> 21) & 31) as usize, ((w >> 16) & 31) as usize);
		if op == 0xf {
			hi[rt] = Some((w & 0xffff) << 16);
		} else if let (Some(h), true) = (hi[rs], matches!(op, 0x23 | 0x31 | 0x9)) {
			let a = h.wrapping_add(sx(w) as u32);
			if fade.is_none() {
				if op != 0x31 {
					return None; // the first access is the fade's lwc1
				}
				fade = Some(a);
			} else if op == 0x9 {
				blk = Some(a);
				break;
			}
		}
	}
	let (fade, blk) = (fade?, blk?);
	((0x1a_0000..0x20_0000).contains(&fade) && (0x1a_0000..0x20_0000).contains(&blk)).then_some(Words { fade, t: blk + T_OFF, len: blk + LEN_OFF })
}

fn rd32(ram: &[u8], a: usize) -> Option<u32> {
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The operands of the flight function whose prologue starts at `base` (None when the prologue or the shape is not there).
fn words_at(ram: &[u8], base: usize) -> Option<Words> {
	let pro: Vec<u32> = (0..PROLOGUE.len()).filter_map(|i| rd32(ram, base + i * 4)).collect();
	if pro[..] != PROLOGUE[..] {
		return None;
	}
	let code: Vec<u32> = (0..112).filter_map(|i| rd32(ram, base + i * 4)).collect();
	words_of(&code)
}

/// The flight function in this RAM (search the prologue in the code range, the lowest hit): its address and its operands.
fn locate(ram: &[u8]) -> Option<(usize, Words)> {
	let pat: Vec<u8> = PROLOGUE.iter().flat_map(|w| w.to_le_bytes()).collect();
	let hay = ram.get(CODE)?;
	let at = (0..hay.len().saturating_sub(pat.len())).step_by(4).find(|&i| hay[i..i + pat.len()] == pat[..])?;
	let base = CODE.start + at;
	words_at(ram, base).map(|w| (base, w))
}

/// State kept between fields (game thread), from the first flight field to the first field out of the flight.
struct St {
	/// [b57 F] review m2: None = this flight's code was not found: searched ONCE per flight (was: the 5.4 MB scan every field).
	found: Option<(usize, Words)>,
	/// A segment was cut short (the flight is skipped from here on).
	ended: bool,
	/// The highest segment count already logged (one line per step).
	logged: Option<u32>,
}

/// [b57 F] review m3: the fade word may go back to 0.0 only while the flight function the words were read from is still in
/// memory at the same place with the same operands (the departed level image has not been replaced: the address is still that
/// image's fade word), and only when it still holds this file's black.
fn restore_ok(ram: &[u8], base: usize, w: Words) -> bool {
	words_at(ram, base) == Some(w) && rd32(ram, w.fade as usize) == Some(BLACK.to_bits())
}

static STATE: Mutex<Option<St>> = Mutex::new(None);

/// The flight is in force: mode 6 (space_flight.rs) and the flight type word 2.
fn flying(ram: &[u8]) -> bool {
	crate::space_flight::in_flight(ram) && ram.get(crate::disc_usa::va(FLIGHT)..crate::disc_usa::va(FLIGHT) + 2).is_some_and(|b| u16::from_le_bytes([b[0], b[1]]) == 2)
}

fn wr32(m: &mut ee_oracle::Machine, a: u32, v: u32) {
	if m.rd32(a) != v {
		m.cpu.mem.wr32(a, v);
		crate::pc_rec::note_write(crate::pc_rec::Stage::After, a, &v.to_le_bytes());
	}
}

/// Game thread, every live field after the frame (host/game.rs). Off and idle: one options read and one RAM read.
pub fn field(m: &mut ee_oracle::Machine) {
	let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
	if st.is_none() && !on(&crate::options::get()) {
		return;
	}
	let fl = on(&crate::options::get()) && flying(&m.cpu.mem.ram);
	if !fl {
		if let Some(s) = st.take() {
			// Left the flight (or the row went Off): the fade goes back to 0 when it is still the black written here, in the same
			// level image (m3).
			if let Some((base, w)) = s.found {
				if restore_ok(&m.cpu.mem.ram, base, w) {
					wr32(m, w.fade, 0f32.to_bits());
				}
				eprintln!("rac2: Fast travel: the flight is over{}", if s.ended { " (ended early)" } else { " (not ended: retail's own end)" });
			}
		}
		return;
	}
	if st.is_none() {
		let found = locate(&m.cpu.mem.ram);
		if found.is_none() {
			eprintln!("rac2: Fast travel: the flight code was not found in this level image: retail's flight plays");
		}
		*st = Some(St { found, ended: false, logged: None });
	}
	let Some(s) = st.as_mut() else { return };
	let Some((base, words)) = s.found else { return };
	// m1: every write only while the departed level image (the flight function the words were read from) is still in memory.
	if words_at(&m.cpu.mem.ram, base) != Some(words) {
		return;
	}
	let (loader, hold, seg) = (m.rd32(crate::disc_usa::va(LOADER) as u32), m.rd32(crate::disc_usa::va(HOLD) as u32), m.rd32(crate::disc_usa::va(SEG) as u32));
	match decide(loader, hold, seg, false, s.ended) {
		Act::Nothing => {}
		Act::Black => wr32(m, words.fade, BLACK.to_bits()),
		Act::Skip => {
			let (t, len) = (m.rd32(words.t), m.rd32(words.len));
			// Only when the block reads as a running flight segment (len a few hundred fields, t inside it); after retail's last
			// segment end t stays past len, so nothing is written again.
			if (1..2000).contains(&len) && t < len {
				wr32(m, words.t, len);
				s.ended = true;
				if s.logged.is_none_or(|l| seg > l) {
					s.logged = Some(seg);
					let what = match seg {
						0 => "a random segment ends at its next tick (retail starts one more)",
						1 => "the last random segment ends at its next tick (retail's closing branch runs)",
						_ => "the last random segment ends at its next tick", // seg 2 never gets here: Skip needs seg < LAST_SEG
					};
					eprintln!("rac2: Fast travel: loader state {loader}, segment count {seg}: {what}");
				}
			}
			wr32(m, words.fade, BLACK.to_bits());
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn key_default_off() {
		let mut o = PcOptions::new();
		assert!(!on(&o));
		assert!(apply(&mut o, true) && on(&o));
		assert!(!apply(&mut o, true), "no change");
		assert!(apply(&mut o, false) && !on(&o) && o.extra_get(KEY).is_none());
	}

	#[test]
	fn decide_skips_segments_through_retails_own_branches() {
		assert_eq!(decide(1, 1, 0, false, false), Act::Black, "reads running: black only");
		assert_eq!(decide(2, 1, 0, false, false), Act::Skip, "state 2 waiting for the hold: cut the random segment");
		assert_eq!(decide(2, 1, 1, false, true), Act::Skip, "SEG 1: cut it, retail's closing branch runs next");
		assert_eq!(decide(3, 0, 2, false, true), Act::Black, "closing segment, loader busy: black, the segment plays");
		assert_eq!(decide(5, 0, 2, true, true), Act::Black, "closing segment, loader done: it still plays whole");
		assert_eq!(decide(3, 0, 2, false, false), Act::Nothing, "retail's own closing (not skipped by us): left alone");
		assert_eq!(decide(1, 0, 0, false, false), Act::Nothing, "no hold: not a trip's load");
	}

	/// The same field order as the flight function: the decisions on a simulated trip never write SEG, end the closing segment only
	/// after the loader is done, and reach the end in a few fields once the loader is ready.
	#[test]
	fn simulated_trip_reaches_retails_closing_branch() {
		// (loader, hold, seg): the flight's state after each tick; Skip makes the next tick end the segment.
		let (mut loader, mut hold, mut seg, mut done, mut skipping) = (2u32, 1u32, 0u32, false, false);
		let mut closing_branch_ran = false;
		for field in 0..40 {
			let act = decide(loader, hold, seg, done, skipping);
			if act == Act::Skip {
				skipping = true;
				// The next tick: retail's segment end [C 98665-98699].
				assert!(seg <= 1, "field {field}: the closing segment is never cut");
				if seg == 1 {
					closing_branch_ran = true;
					hold = 0;
				}
				seg += 1;
			} else if hold == 0 && loader < LOADER_LAST {
				loader += 1; // the loader goes on while the closing segment plays
			} else if loader == LOADER_LAST {
				done = true;
			}
			if seg == 2 && done {
				assert!(closing_branch_ran);
				return; // retail's own closing end (not simulated)
			}
		}
		panic!("the trip did not end");
	}

	/// The flight function's first operands as the boot image has them: `lui at,0x1b; lwc1 f0,0x15a0(at)` = the fade word 0x1b15a0,
	/// then `lui v1,0x1c; addiu s1,v1,0x8840` (sign-extended: -0x77c0) = the state block 0x1b8840.
	#[test]
	fn operands_of_the_boot_images_prologue() {
		let lui = |r: u32, v: u32| 0x3c00_0000 | r << 16 | v;
		let code = [lui(1, 0x1b), 0xc400_0000 | 1 << 21 | 0x15a0, lui(3, 0x1c), 0x2400_0000 | 3 << 21 | 17 << 16 | 0x8840];
		let w = words_of(&code).expect("shape");
		assert_eq!((w.fade, w.t, w.len), (0x1b_15a0, 0x1b_8840 + T_OFF, 0x1b_8840 + LEN_OFF));
		assert!(words_of(&[lui(1, 0x1b), 0x8c20_15a0, lui(3, 0x1c), 0x2471_8840]).is_none(), "the first access must be the lwc1");
		assert!(words_of(&[]).is_none());
	}

	/// The real flight banks (the dev PC's PCSX2 states of the whole-game run, fg1): the located words sit where the offline scan of
	/// the code found them, and the counters read as a running flight.
	#[test]
	fn the_words_in_real_flight_banks() {
		// (bank, fade word, state block): level images shift both [C scan of 15 banks, 2026-11-14].
		for (bank, fade, blk) in [("0000", 0x1b_15a0u32, 0x1b_8840u32), ("0126", 0x1b_3060, 0x1b_e2c0), ("0327", 0x1b_1d20, 0x1b_cf40)] {
			let Ok(ram) = std::fs::read(format!("E:/ratchet/rac2/states/fg1/{bank}/eeMemory.bin")) else { return };
			let (base, w) = locate(&ram).expect("flight code");
			assert_eq!(words_at(&ram, base), Some(w), "bank {bank}: the same words at the found address");
			assert_eq!((w.fade, w.t, w.len), (fade, blk + T_OFF, blk + LEN_OFF), "bank {bank}");
			assert!(flying(&ram), "bank {bank} is a flight");
			let (t, len) = (rd32(&ram, w.t as usize).unwrap(), rd32(&ram, w.len as usize).unwrap());
			assert!(t <= len && (100..=200).contains(&len), "bank {bank}: t {t} len {len}");
		}
	}
}
