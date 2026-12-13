//! [PC] [b47 X3] R&C2's retail "Quit Game" question (Options list row kind 0xc) in the modern look. The game's own box runs
//! underneath (Cross = Yes, Triangle = No, nothing else read); the modern list hides its picture, so the page draws the box itself
//! from the game's texts and the window's answers are sent to the game as a Cross / Triangle pulse (`modern_walk::Walk::press`).
//! Facts [C, runs b47\x3\runs\q357c (level of state 0357) + b46\w4\runs\quit2 (level 0), 2026-11-12]: while the box is up the game
//! mode word is 4 (3 in the list) and a dialog record {type 9, a code pointer, 2} sits in the block after the mode word: 0x14f8
//! behind it on level 0 (0x1aa478), 0x14b8 behind it on the level of 0357 (0x1aa438; idle {1, 0, 1}), so the record is found by
//! its shape inside a window, not by an address. Title 0xbc5 "Quit Game?", body 0xbde.
use crate::modern_pages::{word, QUIT_ASK};
use rac_engine::ui::kit::page::{Dialog, DialogButton};
use rac_engine::ui::keycaps::{self, Cap};
use rac_engine::ui::prim::Symbol;

/// Text ids [C]: the box's title and body.
pub const TITLE_ID: u32 = 0xbc5;
pub const BODY_ID: u32 = 0xbde;
/// The dialog type word of the quit box [C].
const TYPE_QUIT: u32 = 9;
/// Mode word value while a dialog box is up [C].
const MODE_BOX: u32 = 4;
/// Where the {9, ptr, 2} record sits behind the mode word on PAL / USA: +0x14b8 / +0x14f8 [C].
const WINDOW: std::ops::Range<usize> = 0x1480..0x1540;
/// The Japan disc's window: +0x14f8 (level 0) and +0x1438 (Grelbin, level 19) [C scratch_jp tour_new/f5 dumps; the PAL floor 0x1480
/// missed Grelbin and the box opened unseen]. No other {9, ptr, 2} lies in +0x1000..+0x1800 of those dumps. JP only (review JP2 #1:
/// the wider window is proven on JP dumps only).
const WINDOW_JP: std::ops::Range<usize> = 0x1400..0x1580;

fn rd(ram: &[u8], a: usize) -> Option<u32> {
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The quit box is up: the mode word (`mode`, `pc_input::find_mode`) is 4 and the dialog record {9, code pointer, 2} is in the
/// window behind it (the Japan disc's wider one while `disc_usa::jp`).
pub fn up(ram: &[u8], mode: usize) -> bool {
	up_on(ram, mode, crate::disc_usa::jp())
}

/// `up` with the disc given (`jp`): pure over RAM.
pub fn up_on(ram: &[u8], mode: usize, jp: bool) -> bool {
	if rd(ram, mode) != Some(MODE_BOX) {
		return false;
	}
	(if jp { WINDOW_JP } else { WINDOW }).step_by(4).any(|o| {
		let a = mode + o;
		matches!((rd(ram, a), rd(ram, a + 4), rd(ram, a + 8)), (Some(TYPE_QUIT), Some(p), Some(2)) if (0x10_0000..0x400_0000).contains(&p))
	})
}

/// The modern box: the game's body text (fallback the port's own words), Cross = Yes, Triangle = No. [J2T] On the Japanese disc
/// the Yes lead shows Circle (`input::confirm_shown`; JP retail's box takes Circle [C tour_new rc2\p3_sql: KeyG at 4500 -> logos]
/// and Cross [C rc2\runs\p4_quit_x: Space at 4500 -> logos at 4650], so the window's Cross pulse in `modern_optlist::box_field`
/// still answers) and the words are the disc's own (`modern_card_box::yes_no_words`).
pub fn dialog(body: Option<&str>, lang: usize) -> Dialog {
	dialog_with(body, lang, rac_engine::ui::input::confirm_shown(Symbol::Cross), crate::modern_card_box::yes_no_words(lang))
}

/// `dialog` with the Yes lead and the Yes / No words given (pure).
pub fn dialog_with(body: Option<&str>, lang: usize, yes_lead: Symbol, (yes, no): (String, String)) -> Dialog {
	let b = |symbol, cap, text: String| DialogButton { symbol, key: keycaps::name(cap).to_string(), text };
	let line = body.filter(|s| !s.is_empty()).map_or_else(|| word(&QUIT_ASK, lang).to_string(), str::to_string);
	Dialog { lines: vec![line], buttons: vec![b(yes_lead, Cap::Enter, yes), b(Symbol::Triangle, Cap::Esc, no)] }
}

#[cfg(test)]
mod tests {
	use super::*;

	fn ram(mode_at: usize, rec_at: usize, mode: u32, rec: [u32; 3]) -> Vec<u8> {
		let mut r = vec![0u8; 0x20_0000];
		r[mode_at..mode_at + 4].copy_from_slice(&mode.to_le_bytes());
		for (i, v) in rec.iter().enumerate() {
			r[rec_at + 4 * i..rec_at + 4 * i + 4].copy_from_slice(&v.to_le_bytes());
		}
		r
	}

	#[test]
	fn found_on_both_levels_and_only_with_mode_4() {
		for jp in [false, true] {
			assert!(up_on(&ram(0x1a8f80, 0x1aa478, 4, [9, 0x2844d0, 2]), 0x1a8f80, jp));
			assert!(up_on(&ram(0x1a8f80, 0x1aa438, 4, [9, 0x287160, 2]), 0x1a8f80, jp));
			assert!(up_on(&ram(0x1a8f00, 0x1aa3f8, 4, [9, 0x288450, 2]), 0x1a8f00, jp), "+0x14f8");
			assert!(!up_on(&ram(0x1a8f80, 0x1aa438, 3, [9, 0x287160, 2]), 0x1a8f80, jp), "the list (mode 3)");
			assert!(!up_on(&ram(0x1a8f80, 0x1aa438, 4, [1, 0, 1]), 0x1a8f80, jp), "idle record");
			assert!(!up_on(&ram(0x1a8f80, 0x1aa438, 4, [8, 0x287160, 2]), 0x1a8f80, jp), "another dialog type");
		}
		assert!(up_on(&ram(0x1a8f00, 0x1aa338, 4, [9, 0x28b670, 2]), 0x1a8f00, true), "JP Grelbin: +0x1438");
	}

	/// Review JP2 #1: PAL / USA keep the old window 0x1480..0x1540; only the Japan disc looks wider.
	#[test]
	fn pal_window_unchanged_jp_window_wider() {
		let m = 0x1a8f00;
		for (off, pal, jp) in [(0x1438, false, true), (0x147c, false, true), (0x1480, true, true), (0x153c, true, true), (0x1540, false, true), (0x157c, false, true), (0x1580, false, false), (0x13fc, false, false)] {
			let r = ram(m, m + off, 4, [9, 0x28b670, 2]);
			assert_eq!(up_on(&r, m, false), pal, "PAL / USA +{off:#x}");
			assert_eq!(up_on(&r, m, true), jp, "JP +{off:#x}");
		}
		assert!(!up(&ram(m, m + 0x1438, 4, [9, 0x28b670, 2]), m), "unit tests run with no Japan disc: the PAL window");
	}

	#[test]
	fn dialog_has_yes_no() {
		let d = dialog(Some("Quit?"), 0);
		assert_eq!(d.lines, vec!["Quit?".to_string()]);
		assert_eq!(d.buttons.len(), 2);
		assert!(!dialog(None, 0).lines[0].is_empty());
	}
}
