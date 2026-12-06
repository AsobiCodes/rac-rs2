//! Tests of the R&C2 modern page door (modern_open.rs) on a made-up RAM laid out like level 23's dump (runs/w2d/l23/ram00190.bin).
use super::*;

const CROSS_B: u16 = 0x40;
const G: u32 = 0x1ff9c0;
const BASE: u32 = 0x1a90cc;
const LIST_BASE: u32 = 0x1fb8000;
const OPTIONS: u32 = 0x28ec70;
const PAUSE: u32 = 0x28c508;
const TABLE: u32 = 0x294618;
/// The Options rows' text ids and the page ids they open (HelpDesk, Save, Load, Controls, Sound, Camera; Quit opens none).
const ROWS: [(u32, u32); 7] = [(0xba4, 19), (0xba5, 30), (0xba6, 31), (0xb72, 22), (0xba8, 32), (0xba9, 29), (0xbac, 0)];

fn wr(ram: &mut [u8], a: u32, v: u32) {
	ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

/// RAM with the code shapes at `code`, the Options list current (`page`), list depth `depth`, row `row`.
fn ram(code: u32, page: u32, depth: u32, row: u32) -> Vec<u8> {
	let mut m = vec![0u8; 0x200_0000];
	// andi v0,a0,0x10; beqz v0,+0xd; lui v0,0x20; addiu v0,v0,-0x640 (G = 0x1ff9c0); lw v1,0x14(v0); lw v1,0xe0(v1)
	for (k, w) in [0x3082_0010u32, 0x1040_000d, 0x3c02_0020, 0x2442_f9c0, 0x8c43_0014, 0x8c63_00e0].into_iter().enumerate() {
		wr(&mut m, code + 4 * k as u32, w);
	}
	// lui v0,0x1b; lw v0,-0x6f34(v0); nop; lui a0,3; ori a0,a0,0xc210
	for (k, w) in [0x3c02_001bu32, 0x8c42_90cc, 0, 0x3c04_0003, 0x3484_c210].into_iter().enumerate() {
		wr(&mut m, code + 0x100 + 4 * k as u32, w);
	}
	wr(&mut m, G + 0x14, page);
	wr(&mut m, PAUSE + 0xe4, 2);
	wr(&mut m, OPTIONS + 0xe0, PAUSE);
	wr(&mut m, OPTIONS + 0xe4, 8);
	wr(&mut m, BASE, LIST_BASE);
	let l = LIST_BASE + 0x3c210;
	wr(&mut m, l + 0x31c, depth);
	wr(&mut m, l + 0x1b8 + 4 * depth, row);
	wr(&mut m, l + 0x314, TABLE);
	for (i, (text, id)) in ROWS.into_iter().enumerate() {
		let item = TABLE + 0x14 * i as u32;
		wr(&mut m, item + 4, text);
		if id != 0 {
			let target = 0x290000 + 0x200 * i as u32;
			wr(&mut m, item + 0xc, target);
			wr(&mut m, target + 0xe0, OPTIONS);
			wr(&mut m, target + 0xe4, id);
		}
	}
	m
}

fn snap_of(m: &[u8]) -> Option<Snap> {
	snap(m, &find(m)?)
}

#[test]
fn finds_the_menu_globals_by_code_shape() {
	let m = ram(0x35f088, OPTIONS, 1, 5);
	assert_eq!(find(&m), Some(Locs { g: G, base: BASE, at: 0x35f088, base_from: 0x35f188 }));
	assert_eq!(find(&vec![0u8; 0x200_0000]), None, "no shape, no hook");
}

#[test]
fn cross_on_the_camera_row_opens_the_modern_page() {
	let m = ram(0x35f088, OPTIONS, 1, 5);
	let s = snap_of(&m).unwrap();
	assert_eq!((s.page_id, s.depth, s.text, s.target_id), (8, 1, 0xba9, 29));
	assert!(decide(Some(&s), CROSS_B, true, true));
	assert!(decide(Some(&s), CROSS_B | 0x4000, true, true), "a Down riding along");
}

#[test]
fn cross_on_any_other_row_passes_through() {
	for row in [0u32, 1, 2, 3, 4, 6] {
		let m = ram(0x35f088, OPTIONS, 1, row);
		assert!(!decide(snap_of(&m).as_ref(), CROSS_B, true, true), "row {row}");
	}
}

#[test]
fn no_cross_classic_or_refused_pipes_never_open() {
	let m = ram(0x35f088, OPTIONS, 1, 5);
	let s = snap_of(&m);
	assert!(!decide(s.as_ref(), 0, true, true), "no Cross");
	assert!(!decide(s.as_ref(), 0x20, true, true), "Circle");
	assert!(!decide(s.as_ref(), 0x10, true, true), "Triangle");
	assert!(!decide(s.as_ref(), CROSS_B, false, true), "Classic menu style");
	assert!(!decide(s.as_ref(), CROSS_B, true, false), "UI pipes refused");
}

#[test]
fn stale_list_after_the_menu_closed_is_not_a_door() {
	// After Start closes the pause menu, G+0x14 is 0 but the list keeps depth 1 / row 5 [C: runs/w2d/c23 fields 190 / 260].
	let m = ram(0x35f088, 0, 1, 5);
	assert_eq!(snap_of(&m), None);
	assert!(!decide(None, CROSS_B, true, true));
	// The pause list current (id 2) with the stale Options row: not the Options page.
	let m = ram(0x35f088, PAUSE, 1, 5);
	assert!(!decide(snap_of(&m).as_ref(), CROSS_B, true, true));
	// A list deeper than the Options list (a sub page's list).
	let m = ram(0x35f088, OPTIONS, 2, 5);
	assert!(!decide(snap_of(&m).as_ref(), CROSS_B, true, true));
}

#[test]
fn a_moved_level_is_found_again() {
	let a = ram(0x35f088, OPTIONS, 1, 5);
	let b = ram(0x350580, OPTIONS, 1, 5);
	assert_eq!(find(&a).map(|l| l.at), Some(0x35f088));
	assert_eq!(find(&b).map(|l| l.at), Some(0x350580));
	assert_eq!(g_at(&b, 0x35f088), None, "the cached place no longer holds the shape: `snap_now` scans again");
}

// [b87 N] Menu style Original: the style words and the title door.

#[test]
fn menu_style_words_round_trip() {
	for (i, st, key) in [(0, Style::Modern, None), (1, Style::Original, Some("original")), (2, Style::Classic, Some("classic"))] {
		assert_eq!(st.index(), i);
		assert_eq!(Style::from_index(i), st);
		assert_eq!(st.key(), key);
		assert_eq!(Style::parse(key.unwrap_or("modern")), Some(st));
	}
	assert_eq!(Style::parse(" ORIGINAL "), Some(Style::Original), "trimmed, any case");
	assert_eq!(Style::parse("Classic"), Some(Style::Classic));
	assert_eq!(Style::parse("retro"), None, "unknown word");
	assert_eq!(Style::from_index(7), Style::Modern, "out of range = Modern");
	assert_eq!(Style::from_index(-1), Style::Modern);
	let mut o = rac_engine::pcopts::PcOptions::default();
	assert_eq!(file_style(&o), Style::Modern, "no key = Modern");
	o.extra_set("menustyle", Some("original".to_string()));
	assert_eq!(file_style(&o), Style::Original);
	o.extra_set("menustyle", Some("bogus".to_string()));
	assert_eq!(file_style(&o), Style::Modern, "unknown word in the file = Modern");
}

#[test]
fn title_door_only_for_original_cross_on_the_ps2_screen_row() {
	use crate::modern_optlist::set::{ID_ADJUST, ID_PROGRESSIVE, ID_LANGUAGE, ID_VIBRATION, ID_WIDE};
	for row in [ID_ADJUST, ID_PROGRESSIVE] {
		assert!(title_decide(Style::Original, Some(row), CROSS_B, true), "{row:#x}");
		assert!(title_decide(Style::Original, Some(row), CROSS_B | 0x4000, true), "a Down riding along");
		assert!(!title_decide(Style::Modern, Some(row), CROSS_B, true), "Modern: its own list maps the row");
		assert!(!title_decide(Style::Classic, Some(row), CROSS_B, true), "Classic keeps retail's PS2 screen page");
		assert!(!title_decide(Style::Original, Some(row), 0x20, true), "Circle");
		assert!(!title_decide(Style::Original, Some(row), 0, true), "no button");
		assert!(!title_decide(Style::Original, Some(row), CROSS_B, false), "UI pipes refused");
	}
	for row in [ID_LANGUAGE, ID_WIDE, ID_VIBRATION, CAMERA_TEXT] {
		assert!(!title_decide(Style::Original, Some(row), CROSS_B, true), "{row:#x}");
	}
	assert!(!title_decide(Style::Original, None, CROSS_B, true), "no title Options list");
}

/// A PAL title with its Options list current, retail's list cursor on `cur`; rows Language, 16:9, Adjust screen, Vibration.
fn title_ram(cur: u32, title_word: u32) -> (Vec<u8>, Snap) {
	const TG: u32 = 0x1f2840;
	const ROOT: u32 = 0x1f3000;
	const OPT: u32 = 0x1f3200;
	const TBL: u32 = 0x1f4000;
	let mut m = vec![0u8; 0x200_0000];
	wr(&mut m, TG, title_word); // the title state word (= G at the title)
	wr(&mut m, 0x1a8c60, 3); // the main loop runs the title menu
	wr(&mut m, TG + 0x14, OPT);
	wr(&mut m, ROOT + 0xe4, 2);
	wr(&mut m, OPT + 0xe4, 8);
	wr(&mut m, OPT + 0xe0, ROOT);
	wr(&mut m, crate::modern_optlist::title_list_table(), TBL);
	wr(&mut m, crate::modern_optlist::title_list_cursor(), cur);
	for (k, id) in [0xbb1u32, 0x10fc, 0x1b73, 0xbab].into_iter().enumerate() {
		let row = TBL + 0x14 * k as u32;
		let rec = 0x1f5000 + 0x200 * k as u32;
		wr(&mut m, row, 0x3f80_0000);
		wr(&mut m, row + 4, id);
		wr(&mut m, row + 0xc, rec);
		wr(&mut m, rec + 0xe0, OPT);
	}
	let s = Snap { page_id: 8, page: OPT, g: TG, ..Snap::default() };
	(m, s)
}

#[test]
fn the_title_options_list_row_is_read() {
	assert_eq!(crate::modern_optlist::title_list_table(), 0x1ff6a00, "PAL list widget");
	for (cur, id) in [(0u32, 0xbb1u32), (1, 0x10fc), (2, 0x1b73), (3, 0xbab)] {
		let (m, s) = title_ram(cur, 4);
		assert_eq!(title_row(&m, &s), Some(id), "cursor {cur}");
	}
	let (m, s) = title_ram(2, 4);
	assert!(title_decide(Style::Original, title_row(&m, &s), CROSS_B, true), "Original: Cross on Adjust screen opens the door");
	let (m, s) = title_ram(9, 4);
	assert_eq!(title_row(&m, &s), None, "cursor past the rows");
	let (m, s) = title_ram(2, 1);
	assert_eq!(title_row(&m, &s), None, "the title's panels not up (state word 1)");
	let (mut m, s) = title_ram(2, 4);
	wr(&mut m, crate::modern_screen::MANAGER, 0x1fb8000);
	assert_eq!(title_row(&m, &s), None, "a pause manager: the pause Options list, not the title's");
	let (mut m, s) = title_ram(2, 4);
	wr(&mut m, 0x1f5000 + 0xe0, 0x1f3400);
	assert_eq!(title_row(&m, &s), None, "the widget holds another page's list");
	let (m, s) = title_ram(2, 4);
	assert_eq!(title_row(&m, &Snap { page_id: 29, ..s }), None, "not the Options page");
}

#[test]
fn modern1_is_a_modern_style_with_row_index_zero() {
	assert_eq!(Style::parse("modern1"), Some(Style::Modern1));
	assert_eq!(Style::Modern1.key(), Some("modern1"));
	assert_eq!(Style::Modern1.index(), 0, "the row shows Modern 2.0's slot: the next press moves on to Original");
	assert_eq!(Style::from_index(Style::Modern1.index()), Style::Modern, "writing the row's 0 gives Modern 2.0");
	let mut o = rac_engine::pcopts::PcOptions::default();
	o.extra_set("menustyle", Some("modern1".to_string()));
	assert_eq!(file_style(&o), Style::Modern1);
	sync_row_label(&o);
	assert_eq!(rac_engine::ui::live::get("menustyle", 0).as_deref(), Some("Modern 1.0"));
	o.extra_set("menustyle", None);
	sync_row_label(&o);
	assert_eq!(rac_engine::ui::live::get("menustyle", 0), None);
}

/// [b103 M2] (R42) A level-key change re-finds; a G shape that stays "valid" while an earlier one appears is replaced by the settle
/// re-finds; a base shape that moves is re-found; outside the settle window no finds run.
#[test]
fn the_menu_places_are_re_found_after_a_level_change() {
	let mut c = LocsCache::new();
	let mut m = ram(0x40_0000, OPTIONS, 1, 5);
	assert_eq!(c.get(&m, 10, 19, false).map(|l| l.at), Some(0x40_0000));
	assert_eq!(c.finds, 1);
	for t in 11..30 {
		c.get(&m, t, 19, false);
	}
	assert_eq!(c.finds, 1, "a valid cache, no settle find before SETTLE_EVERY");
	// The level key changes: a find at once (same answer here).
	c.get(&m, 30, 20, false);
	assert_eq!(c.finds, 2);
	// The new level's shape arrives BELOW the old one, the old one stays intact: the settle re-find takes the new one.
	let new = ram(0x30_0000, OPTIONS, 1, 5);
	m[0x30_0000..0x30_0200].copy_from_slice(&new[0x30_0000..0x30_0200]);
	assert_eq!(c.get(&m, 31, 20, false).map(|l| l.at), Some(0x40_0000), "not due yet");
	assert_eq!(c.get(&m, 30 + SETTLE_EVERY, 20, false).map(|l| l.at), Some(0x30_0000), "the settle find");
	// A base shape that is overwritten is re-found at once (here: none left at 0x300100 -> the one at 0x400100).
	m[0x30_0100..0x30_0114].fill(0);
	let l = c.get(&m, 31 + SETTLE_EVERY, 20, false).expect("re-found");
	assert_eq!((l.at, l.base_from, l.base), (0x30_0000, 0x40_0100, BASE));
	// Past the settle window: no more finds while the cache holds.
	let before = c.finds;
	for t in (SETTLE_FIELDS + 100)..(SETTLE_FIELDS + 400) {
		c.get(&m, t, 20, false);
	}
	assert_eq!(c.finds, before);
}

#[test]
fn settle_due_counts_fields() {
	assert!(!settle_due(10, 0, 0));
	assert!(settle_due(SETTLE_EVERY, 0, 0));
	assert!(!settle_due(SETTLE_FIELDS + 1, 0, 0), "the window is over");
	assert!(!settle_due(100, 0, 90));
}

/// [b103 M2] Cost of one `find` on the user's level-19 state (when this PC has it): printed, a settle find runs every SETTLE_EVERY
/// fields for SETTLE_FIELDS fields after a level change.
#[test]
fn find_cost_on_the_user_state() {
	let Ok(m) = std::fs::read("DEVTREE/scratch_rc2_b42/b103/M/state19/eeMemory.bin") else { return };
	let t0 = std::time::Instant::now();
	let l = find(&m).expect("shapes");
	let dt = t0.elapsed();
	eprintln!("M2 find on state19: {:?} -> {:x?}", dt, l);
	assert_eq!(l.g, 0x1ff900);
}
