use super::*;

const FIRST: u32 = 0x10_0000;
const T: Table = Table { first: FIRST, end: FIRST + 64 * REC, count: 8 };

fn rec(i: u32) -> u32 {
	FIRST + i * REC
}

/// A record at index `i`: state, group, class index, flags +0x34, class, uid (copy = -1).
fn put(ram: &mut [u8], i: u32, group: u8, idx: u8, flags: u32, class: u16, copy: bool) {
	let a = rec(i) as usize;
	ram[a + 0x20] = 0;
	ram[a + 0x21] = group;
	ram[a + 0x22] = idx;
	ram[a + 0x34..a + 0x38].copy_from_slice(&flags.to_le_bytes());
	ram[a + 0xa8..a + 0xac].copy_from_slice(&((class as u32) << 16).to_le_bytes());
	let uid: u32 = if copy { 0xffff_0000 } else { 0 };
	ram[a + 0xb0..a + 0xb4].copy_from_slice(&uid.to_le_bytes());
}

/// Links `chain` (record indices) through +0x28, the last one 0; returns the head.
fn link(ram: &mut [u8], chain: &[u32]) -> u32 {
	for w in chain.windows(2) {
		wr32(ram, rec(w[0]) + 0x28, rec(w[1]));
	}
	if let Some(&l) = chain.last() {
		wr32(ram, rec(l) + 0x28, 0);
	}
	chain.first().map_or(0, |&i| rec(i))
}

fn walk(ram: &[u8], head: u32) -> Vec<u32> {
	let mut v = Vec::new();
	let mut a = head;
	while a != 0 && v.len() < 100 {
		v.push((a - FIRST) / REC);
		a = rd32(ram, a + 0x28).unwrap();
	}
	v
}

fn ram() -> Vec<u8> {
	vec![0u8; 0x20_0000]
}

fn marks(gs: &[u8]) -> [u8; 256] {
	let mut m = [0u8; 256];
	for &g in gs {
		m[g as usize] = 1;
	}
	m
}

/// Chain 1(idx 1), 2(idx 3), 3(idx 3), 4(idx 7); a copy of class index 3 goes after the last idx-3 node, idx 0 becomes the head,
/// idx 9 goes last.
#[test]
fn a_copy_goes_at_the_end_of_its_class_index_list() {
	let mut r = ram();
	for (i, idx) in [(1, 1), (2, 3), (3, 3), (4, 7)] {
		put(&mut r, i, 0xff, idx, 0, 100, false);
	}
	put(&mut r, 10, 2, 3, 0, 200, true);
	put(&mut r, 11, 2, 0, 0, 201, true);
	put(&mut r, 12, 2, 9, 0, 202, true);
	let head = link(&mut r, &[1, 2, 3, 4]);
	let s = splice(&mut r, T, &marks(&[2]), head, &[(rec(10), 200), (rec(11), 201), (rec(12), 202)], None);
	assert_eq!((s.linked, s.targets), (3, 0));
	assert_eq!(walk(&r, s.head), vec![11, 1, 2, 3, 10, 4, 12]);
}

/// Two copies of one class index keep their order; a copy already on the chain is not linked twice (no cycle).
#[test]
fn copies_keep_their_order_and_one_on_the_chain_is_left() {
	let mut r = ram();
	put(&mut r, 1, 0xff, 2, 0, 100, false);
	put(&mut r, 10, 1, 2, 0, 200, true);
	put(&mut r, 11, 1, 2, 0, 200, true);
	let head = link(&mut r, &[1, 10]);
	let s = splice(&mut r, T, &marks(&[1]), head, &[(rec(10), 200), (rec(11), 200)], None);
	assert_eq!(s.linked, 1);
	assert_eq!(walk(&r, s.head), vec![1, 10, 11]);
}

/// Retail's gates: group not marked, group >= count, state >= 0x80, flag 2 set, group 0xff, not a copy, another class: not linked.
#[test]
fn retail_gates_keep_a_copy_off() {
	let cases: [(u8, u8, u32, bool, u16); 7] =
		[(3, 0, 0, true, 200), (9, 0, 0, true, 200), (2, 0x80, 0, true, 200), (2, 0, 2, true, 200), (0xff, 0, 0, true, 200), (2, 0, 0, false, 200), (2, 0, 0, true, 999)];
	for (k, (group, state, flags, copy, class)) in cases.into_iter().enumerate() {
		let mut r = ram();
		put(&mut r, 1, 0xff, 1, 0, 100, false);
		put(&mut r, 10, group, 1, flags, 200, copy);
		r[rec(10) as usize + 0x20] = state;
		let head = link(&mut r, &[1]);
		let s = splice(&mut r, T, &marks(&[2, 9]), head, &[(rec(10), class)], None);
		assert_eq!((s.linked, walk(&r, s.head)), (0, vec![1]), "case {k}");
	}
}

/// An empty chain: the copy becomes the whole chain.
#[test]
fn an_empty_chain_gets_the_copy_as_head() {
	let mut r = ram();
	put(&mut r, 10, 0, 4, 0, 200, true);
	wr32(&mut r, rec(10) + 0x28, 0x1234);
	let s = splice(&mut r, T, &marks(&[0]), 0, &[(rec(10), 200)], None);
	assert_eq!((s.head, walk(&r, s.head)), (rec(10), vec![10]));
}

/// Links keep the table's address form (the first record's high bits).
#[test]
fn links_keep_the_raw_address_form() {
	let mut r = ram();
	let t = Table { first: 0x2000_0000 | FIRST, ..T };
	put(&mut r, 1, 0xff, 1, 0, 100, false);
	put(&mut r, 10, 0, 4, 0, 200, true);
	wr32(&mut r, rec(1) + 0x28, 0);
	let s = splice(&mut r, t, &marks(&[0]), 0x2000_0000 | rec(1), &[(rec(10), 200)], None);
	assert_eq!(rd32(&r, rec(1) + 0x28), Some(0x2000_0000 | rec(10)));
	assert_eq!(s.head, 0x2000_0000 | rec(1));
}

/// A targetable copy (+0x34 & 0x1000) goes before the list's 0; a full list (511 + the 0) is left as it is; a copy without the flag
/// is not added.
#[test]
fn target_list_append_and_cap() {
	let tl = 0x18_0000;
	for (n, want) in [(0u32, 1u32), (3, 1), (TARGET_MAX - 1, 1), (TARGET_MAX, 0)] {
		let mut r = ram();
		put(&mut r, 1, 0xff, 1, 0, 100, false);
		put(&mut r, 10, 0, 1, 0x1000, 200, true);
		put(&mut r, 11, 0, 1, 0, 201, true);
		for i in 0..n {
			wr32(&mut r, tl + 4 * i, rec(1));
		}
		wr32(&mut r, tl + 4 * n, 0);
		wr32(&mut r, tl + 4 * (n + 1), 0xdead_beef);
		let head = link(&mut r, &[1]);
		let s = splice(&mut r, T, &marks(&[0]), head, &[(rec(10), 200), (rec(11), 201)], Some(tl));
		assert_eq!((s.linked, s.targets), (2, want), "n {n}");
		if want == 1 {
			assert_eq!((rd32(&r, tl + 4 * n), rd32(&r, tl + 4 * (n + 1))), (Some(rec(10)), Some(0)), "n {n}");
		} else {
			assert_eq!(rd32(&r, tl + 4 * n), Some(0));
			assert_eq!(rd32(&r, tl + 4 * (n + 1)), Some(0xdead_beef));
		}
	}
}

/// No copy: nothing written (the hook declines before the call anyway).
#[test]
fn no_copies_writes_nothing() {
	let mut r = ram();
	put(&mut r, 1, 0xff, 1, 0, 100, false);
	let head = link(&mut r, &[1]);
	let before = r.clone();
	let s = splice(&mut r, T, &marks(&[0]), head, &[], Some(0x18_0000));
	assert_eq!(s, Spliced { head, linked: 0, targets: 0 });
	assert!(r == before);
}

/// The table pairs of the Aranos twin (C3: +0x18c / +0x24c): group table 0x1fa960, target list 0x1fad20; another shape: None.
#[test]
fn target_list_from_the_build_code() {
	let e = 0x3143f0;
	let words = |a: u32| match a - e {
		0x18c => Some(0x3c03_0020),
		0x190 => Some(0x2463_a960),
		0x24c => Some(0x3c02_0020),
		0x250 => Some(0x2442_ad20),
		_ => Some(0),
	};
	assert_eq!(target_list(words, e), Some(0x1f_ad20));
	let off = |a: u32| if a - e == 0x250 { Some(0x2442_ad24) } else { words(a) };
	assert_eq!(target_list(off, e), None);
	let reg = |a: u32| if a - e == 0x24c { Some(0x3c03_0020) } else { words(a) };
	assert_eq!(target_list(reg, e), None);
}

#[test]
fn both_specs_parse_with_their_length() {
	for s in [BUILD, BUILD_USA] {
		let r = Reloc::parse(s).expect("parses");
		assert_eq!(r.len, 0x2e8);
	}
}

/// Squad copies are asked only while `omni_spawn` lists one: none made = None (the hook declines; x1 byte-identical).
#[test]
fn no_squad_copy_no_list() {
	assert!(crate::omni_spawn::squad_copies().is_none());
}
