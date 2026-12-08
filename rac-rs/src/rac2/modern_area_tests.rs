//! Tests of the Map / Missions page reader [b102 M4]: synthetic RAM with a Notak-like mission table.
use super::*;

const AT: u32 = 0x10_1000;

fn put(ram: &mut [u8], a: u32, v: u32) {
	ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

fn rec(ram: &mut [u8], n: u32, name: u32, index: u32, status: u32) {
	let a = AT + n * REC;
	put(ram, a, name);
	put(ram, a + 0x10, index << 16);
	put(ram, a + 0x14, name + 0x10);
	put(ram, a + 0x24, status);
}

/// Statuses 0 / 1 / (zero record) / 2 / 2.
fn ram() -> Vec<u8> {
	let mut r = vec![0u8; 0x20_0000];
	rec(&mut r, 0, 0x1100, 0, 0);
	rec(&mut r, 1, 0x1101, 1, 1);
	rec(&mut r, 3, 0x1102, 2, 2);
	rec(&mut r, 4, 0x1103, 3, 2);
	r
}

fn name(id: u32) -> Option<String> {
	Some(format!("m{id:x}"))
}

#[test]
fn records_pass_one_zero_record() {
	let r = ram();
	let v = records(&r, AT);
	assert_eq!(v.iter().map(|x| x.index).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
	assert!(zero_at(&r, AT + 2 * REC));
}

#[test]
fn listed_skips_hidden_and_marks_cursor_and_done() {
	let (rows, cur, _) = listed(&ram(), AT, 2, &name);
	assert_eq!(rows.len(), 3);
	assert_eq!(cur, Some(1));
	assert_eq!(rows.iter().map(|m| m.done).collect::<Vec<_>>(), vec![false, true, true]);
	assert_eq!(listed(&ram(), AT, 0, &name).1, None, "a hidden mission is no row");
}

#[test]
fn table_is_found_from_the_cursor_and_walked_back() {
	let r = ram();
	assert_eq!(find_table(&r, 3, &|id| id == 0x1103), Some(AT));
	assert_eq!(find_table(&r, 3, &|_| false), None);
	let at0 = find_table(&r, 0, &|id| id == 0x1100);
	assert!(at0.is_some_and(|s| records(&r, s).iter().any(|x| x.index == 0 && x.name == 0x1100)), "index 0: the zero words without a name are passed");
}

#[test]
fn a_table_that_is_never_found_is_scanned_three_times_per_opening() {
	// [b102 review m2] one scan, then one per MISS_WAIT fields, at most MAX_MISSES per page opening; `closed` starts afresh.
	let mut g = Game::default();
	let mut scans = 0;
	for _ in 0..1000 {
		scan(&mut g, || {
			scans += 1;
			None
		});
	}
	assert_eq!(scans, MAX_MISSES);
	closed(&mut g);
	scan(&mut g, || Some(AT));
	assert_eq!(g.table, Some(AT), "the next opening scans at once");
	scan(&mut g, || panic!("a known table is not looked for"));
}

#[test]
fn bad_records_are_refused() {
	let mut r = ram();
	put(&mut r, AT + 0x24, 7);
	assert!(rec_at(&r, AT).is_none());
	put(&mut r, AT + 0x24, 1);
	put(&mut r, AT + 0x10, 0x0001_0001);
	assert!(rec_at(&r, AT).is_none());
}

#[test]
fn kind_follows_the_page_ids_and_parent() {
	let mut r = vec![0u8; 0x20_0000];
	let (page, parent) = (0x1000u32, 0x2000u32);
	assert_eq!(kind_of(&r, MAP_ID, page), Some(Kind::Map));
	assert_eq!(kind_of(&r, MISSIONS_ID, page), None);
	put(&mut r, page + 0xe0, parent);
	put(&mut r, parent + 0xe4, MAP_ID);
	assert_eq!(kind_of(&r, MISSIONS_ID, page), Some(Kind::Missions));
	assert_eq!(kind_of(&r, MAP_ID, page), None);
	// [b102 review m4] a garbage parent near the top of the address space wraps (no overflow panic with overflow checks on).
	put(&mut r, page + 0xe0, 0xffff_fff0);
	assert_eq!(kind_of(&r, MISSIONS_ID, page), None);
	assert_eq!(kind_of(&r, MISSIONS_ID, 0xffff_fff0), None);
}

#[test]
fn slim_is_level_24() {
	let a = Area { kind: Kind::Map, level: 24, planet: String::new(), loc: String::new(), rows: vec![], cur: None, desc: String::new(), done_desc: false, words: Words::default() };
	assert!(a.slim());
}
