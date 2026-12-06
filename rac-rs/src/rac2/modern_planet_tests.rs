use super::*;

fn ram() -> Vec<u8> {
	vec![0u8; 0x30_0000]
}

fn w32(r: &mut [u8], a: u32, v: u32) {
	r[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

fn w16(r: &mut [u8], a: u32, v: u16) {
	r[a as usize..a as usize + 2].copy_from_slice(&v.to_le_bytes());
}

fn rec(r: &mut [u8], a: u32, name: u16, flags: u16, status: i16) {
	w16(r, a, name);
	w16(r, a + 0x10, flags);
	w16(r, a + 0x24, status as u16);
}

#[test]
fn gate_wants_id_0x10_under_the_galactic_map() {
	let mut r = ram();
	let (page, map) = (0x25e420, 0x25e228);
	w32(&mut r, page + 0xe0, map);
	w32(&mut r, map + 0xe4, MAP_ID);
	assert!(gate(&r, PANEL_ID, page));
	assert!(!gate(&r, 0xf, page));
	assert!(!gate(&r, 0xc, page));
	w32(&mut r, map + 0xe4, 0xb);
	assert!(!gate(&r, PANEL_ID, page), "parent must be the map page");
	w32(&mut r, page + 0xe0, 0);
	assert!(!gate(&r, PANEL_ID, page), "no parent: not the panel");
}

#[test]
fn the_mission_list_is_found_before_the_title_table() {
	let mut r = ram();
	let list = 0x28bd80; // PAL Tabora [C K3b]
	let titles = list + TITLES_OFF;
	for l in 0..LEVELS {
		w32(&mut r, titles + 8 * l, 0xb45 + l);
		w32(&mut r, titles + 8 * l + 4, 0xb2b + l);
		w32(&mut r, list + 4 * l, if l == 9 { 0 } else { 0x289670 + 0x40 * l });
	}
	let pal = |id: u32| id;
	assert_eq!(find_list(&r, &pal), Some(list));
	// The ids of the running disc: a USA-mapped signature does not match PAL ids.
	assert_eq!(find_list(&r, &|id: u32| id + 0x1000), None);
	// A pointer outside RAM: not the list.
	w32(&mut r, list + 4 * 3, 0x4000_0000);
	assert_eq!(find_list(&r, &pal), None);
}

#[test]
fn title_rule_and_ids() {
	assert_eq!(title_ids(19), (Some(0xb58), Some(0xb3e)));
	assert_eq!(title_ids(0), (Some(0xb45), Some(0xb2b)));
	assert_eq!(title_ids(25), (Some(0x1b23), None));
	assert_eq!(title_ids(26), (Some(0x1b24), Some(0x1b22)));
	assert_eq!(title_ids(27), (None, None));
	assert_eq!(title(19, "Planet", "Grelbin"), "Planet Grelbin");
	assert_eq!(title(19, "Planet %s", "Grelbin"), "Planet Grelbin");
	for l in [2, 5, 10, 23, 24, 25, 26] {
		assert_eq!(title(l, "Planet", "X"), "X", "level {l} has no Planet word");
	}
	assert_eq!(title(6, "", "Notak"), "Notak");
}

#[test]
fn clean_strips_glyph_and_colon() {
	assert_eq!(clean("\u{e012} Exit"), "Exit");
	assert_eq!(clean("Found:"), "Found");
	assert_eq!(clean(" Blast Off "), "Blast Off");
	assert_eq!(clean("Play Movie"), "Play Movie");
}

#[test]
fn words_read_ids_with_backstops() {
	let w = Words::read(&|id| match id {
		0xb60 => Some("\u{e012} Ende".to_string()),
		0xbcc => Some("Gefunden:".to_string()),
		_ => None,
	});
	assert_eq!(w.exit, "Ende");
	assert_eq!(w.found, "Gefunden");
	assert_eq!(w.blast_off, "Blast Off");
	assert_eq!(WORD_IDS[8], 0xbe2);
	assert_eq!(WORD_IDS[7], 0x1b61);
}

#[test]
fn rows_follow_the_retail_rule() {
	let mut r = ram();
	let t = 0x2586a0;
	rec(&mut r, t, 0x11d7, 0, 1); // open
	rec(&mut r, t + REC, 0x11d9, 0, 2); // done
	rec(&mut r, t + 2 * REC, 0x11db, 0, 0); // not given: skipped
	rec(&mut r, t + 3 * REC, 0x11dd, 1, 2); // flags 1 + done: skipped
	rec(&mut r, t + 4 * REC, 0x11e1, 1, 1); // flags 1 open: listed
	rec(&mut r, t + 5 * REC, 0xffff, 2, 1); // flags 2: skipped
	rec(&mut r, t + 7 * REC, 0x1200, 0, 1); // behind the end
	let name = |id: u32| Some(format!("{id:x}"));
	let v = rows(&r, t, &name);
	assert_eq!(
		v,
		vec![Mission { name: "11d7".into(), done: false }, Mission { name: "11d9".into(), done: true }, Mission { name: "11e1".into(), done: false }]
	);
	assert!(rows(&r, t + 6 * REC, &name).is_empty(), "first name 0: empty table");
	assert!(rows(&r, 0, &name).is_empty());
}

#[test]
fn rows_stop_at_the_cap() {
	let mut r = ram();
	let t = 0x200000;
	for k in 0..40 {
		rec(&mut r, t + k * REC, 0x1100 + k as u16, 0, 1);
	}
	assert_eq!(rows(&r, t, &|_| Some("m".into())).len(), MAX_RECS);
}
