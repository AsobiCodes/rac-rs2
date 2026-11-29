use super::*;

#[test]
fn gate_needs_page_six_under_the_pause_root() {
	assert!(gate(6, 2, 0x1fb8000));
	assert!(!gate(6, 2, 0));
	assert!(!gate(6, 3, 0x1fb8000));
	assert!(!gate(4, 2, 0x1fb8000));
}

#[test]
fn step_follows_the_retail_cursor_runs() {
	// Observed on level 9 (runs/o_nav): from Items (0,1) Down goes to Head, then Items (0,0), then (0,1).
	assert_eq!(step((2, 0, 1), DOWN), (0, 0, 0));
	assert_eq!(step((0, 0, 0), DOWN), (2, 0, 0));
	assert_eq!(step((2, 0, 0), DOWN), (2, 0, 1));
	// Up the other way round.
	assert_eq!(step((2, 0, 0), UP), (0, 0, 0));
	assert_eq!(step((0, 0, 0), UP), (2, 0, 1));
	// Right from the last Items column enters the Collectibles; Right there wraps; Left from column 0 leaves to Items (3, 1).
	assert_eq!(step((2, 3, 0), RIGHT), (3, 0, 0));
	assert_eq!(step((3, 0, 0), RIGHT), (3, 1, 0));
	assert_eq!(step((3, 1, 0), RIGHT), (3, 0, 0));
	assert_eq!(step((3, 0, 0), LEFT), (2, 3, 1));
	assert_eq!(step((2, 0, 1), LEFT), (2, 3, 1));
	assert_eq!(step((3, 1, 0), DOWN), (3, 1, 1));
	assert_eq!(step((3, 1, 1), DOWN), (3, 1, 0));
}

#[test]
fn every_cell_reaches_every_cell() {
	let cells: Vec<(usize, usize)> = (0..4).flat_map(|g| (0..GROUP_LEN[g]).map(move |k| (g, k))).collect();
	for &a in &cells {
		for &b in &cells {
			assert_eq!(a == b, press_toward(a, b).is_none(), "{a:?} -> {b:?}");
		}
	}
}

#[test]
fn walking_the_first_presses_lands_on_the_target() {
	let cells: Vec<(usize, usize)> = (0..4).flat_map(|g| (0..GROUP_LEN[g]).map(move |k| (g, k))).collect();
	for &a in &cells {
		for &b in &cells {
			let mut cur = a;
			for _ in 0..20 {
				let Some(p) = press_toward(cur, b) else { break };
				let (g, c, r) = step(pos(cur.0, cur.1), p);
				cur = (g, r * COLS[g] + c);
			}
			assert_eq!(cur, b, "{a:?} -> {b:?}");
		}
	}
}

#[test]
fn walk_pulses_two_on_two_off_then_crosses_on_arrival() {
	let mut w = Walk { target: Some((2, 1)), confirm: true, ..Walk::default() };
	// From Items (0,0): one Down = Items (0,1) is cell 4 (not 1), so the walk goes Right first.
	let sel = (2, 0);
	let first: Vec<u16> = (0..4).map(|_| w.step(sel)).collect();
	assert_eq!(first, vec![RIGHT, RIGHT, 0, 0]);
	let mut w = Walk { target: Some((2, 1)), confirm: true, ..Walk::default() };
	let out: Vec<u16> = (0..4).map(|_| w.step((2, 1))).collect();
	assert_eq!(out, vec![BIT[CROSS], BIT[CROSS], 0, 0]);
}

#[test]
fn walk_gives_up_after_the_press_limit_and_back_is_triangle() {
	let mut w = Walk { target: Some((3, 3)), ..Walk::default() };
	let mut presses = 0;
	for _ in 0..200 {
		if w.step((0, 0)) != 0 {
			presses += 1;
		}
	}
	assert_eq!(presses, 2 * MAX_PRESSES as usize);
	assert!(!w.busy());
	let mut w = Walk { back: true, ..Walk::default() };
	assert_eq!(w.step((0, 0)), BIT[TRIANGLE]);
}

#[test]
fn descriptions_read_in_full_and_line_breaks_become_spaces() {
	// A one-record text table: {ptr, id, 0, 0}.
	let mut ram = vec![0u8; 0x10_0000 + 0x2000];
	ram[0x10_0000..0x10_0004].copy_from_slice(&0x10_1000u32.to_le_bytes());
	ram[0x10_0004..0x10_0008].copy_from_slice(&0xfd3u32.to_le_bytes());
	let s = b"This item allows you\x01to repair broken pieces of machinery. ";
	let text: Vec<u8> = s.iter().copied().cycle().take(300).collect();
	ram[0x10_1000..0x10_1000 + 300].copy_from_slice(&text);
	let out = text_in(&ram, 0x10_0000, 1, 0xfd3);
	assert!(out.starts_with("This item allows you to repair"), "{out}");
	assert!(out.len() > 120);
}

#[test]
fn retail_wrapping_of_the_items_page_from_the_draw_code() {
	// FUN_003460a8 / FUN_00346210 / FUN_00346348: column 2 wraps in Items, column 3 leaves to Armor (up) or Collectibles (down).
	assert_eq!(step((2, 2, 1), DOWN), (2, 2, 0));
	assert_eq!(step((2, 2, 0), UP), (2, 2, 1));
	assert_eq!(step((2, 3, 1), DOWN), (3, 0, 0));
	assert_eq!(step((2, 3, 0), UP), (1, 0, 0));
	assert_eq!(step((2, 1, 1), DOWN), (0, 1, 0));
	assert_eq!(step((3, 1, 0), UP), (3, 1, 1));
	assert_eq!(step((3, 0, 0), UP), (2, 3, 1));
	assert_eq!(step((2, 3, 1), RIGHT), (3, 0, 0));
}

#[test]
fn platinum_bolt_counters_follow_the_retail_helpers() {
	let mut ram = vec![0u8; 0x200000];
	for k in [0usize, 5, 9, 111] {
		ram[0x19b2f8 + k] = 1;
	}
	ram[0x1396c8] = 2;
	assert_eq!(platinum(&ram), (4, 2, 2));
	ram[0x1396c8] = 9;
	assert_eq!(platinum(&ram), (4, 9, 0));
}

/// [b72 I] An Items cell table {icon, 0, 0, item, 0} at `a`.
fn put_items(ram: &mut [u8], a: usize) {
	for (k, &it) in ITEMS.iter().enumerate() {
		let e = a + 10 * k;
		ram[e..e + 2].copy_from_slice(&(0xea60u16 + k as u16).to_le_bytes());
		ram[e + 6..e + 8].copy_from_slice(&(it as u16).to_le_bytes());
	}
}

#[test]
fn items_table_at_the_pal_distance_or_searched_after_the_weapons_table() {
	// PAL: Weapons + 0x4170 (Aranos 0x282998 -> 0x286b08); USA: + 0x43d0 (0x282978 -> 0x286d48) [C RAM b71/m/d_pa_* 3450].
	let w = 0x10_0000u32;
	let mut ram = vec![0u8; 0x12_0000];
	put_items(&mut ram, (w + 0x4170) as usize);
	assert_eq!(items_near(&ram, w), Some(w + 0x4170));
	let mut ram = vec![0u8; 0x12_0000];
	put_items(&mut ram, (w + 0x43d0) as usize);
	assert_eq!(items_near(&ram, w), None, "PAL: a miss at +0x4170 is None (no search)");
	crate::disc_usa::tests::as_usa(|| assert_eq!(items_near(&ram, w), Some(w + 0x43d0)));
	assert_eq!(items_near(&vec![0u8; 0x12_0000], w), None);
}

#[test]
fn long_text_takes_pal_ids_and_moves_them_on_usa() {
	// One record: the USA id of PAL 0xfd6 (Platinum Bolt description) = 0xfd6 + 8050.
	crate::disc_usa::tests::as_usa(|| {
		let ram = texts_ram(&[(0xfd6 + 8050, b"Bolts")]);
		let t = Texts::find(&ram).expect("table");
		assert_eq!(long_text(&ram, &t, 0xfd6), "Bolts");
		assert_eq!(text_in(&ram, t.start, t.n, 0xfd6), ""); // the raw id is no record on USA
	});
	let ram = texts_ram(&[(0xfd6, b"Bolts")]);
	let t = Texts::find(&ram).expect("table");
	assert_eq!(long_text(&ram, &t, 0xfd6), "Bolts"); // PAL: the id itself
}

/// [b72 I] A text table at 0x10_0000 that `Texts::find` takes: the anchors Weapons / Gadgets (ids of the disc that runs) first.
fn texts_ram(recs: &[(u32, &[u8])]) -> Vec<u8> {
	let mut ram = vec![0u8; 0x1c_0000];
	let tid = crate::modern_screen::tid;
	let all: Vec<(u32, &[u8])> = [(tid(0xb62), &b"Weapons"[..]), (tid(0xb63), &b"Gadgets"[..])].into_iter().chain(recs.iter().copied()).collect();
	for (k, (id, s)) in all.iter().enumerate() {
		let (r, p) = (0x10_0000 + 16 * k, 0x10_1000 + 0x100 * k);
		ram[r..r + 4].copy_from_slice(&(p as u32).to_le_bytes());
		ram[r + 4..r + 8].copy_from_slice(&id.to_le_bytes());
		ram[p..p + s.len()].copy_from_slice(s);
	}
	ram
}
