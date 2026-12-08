//! [b79 P1] Tests of the host-computed binding words (computed.rs).

use super::*;

fn put(ram: &mut [u8], a: u32, v: i32) {
	ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

/// A RAM image where slot 0x1e (Lancer) is held, its item 0x1e has model class 3 and class 3 holds slot 0x1e; items at 0x300000.
fn held_ram() -> (Vec<u8>, impl Fn(u32) -> Option<u32>) {
	let mut ram = vec![0u8; 0x40_0000];
	put(&mut ram, HELD, 0x1e);
	put(&mut ram, WEAPON_WORD, 0x42);
	ram[(SLOT_MAP + 0x1e) as usize] = 0x1e;
	put(&mut ram, 0x30_0000 + 0xe0 * 0x1e + 0x0c, 3);
	put(&mut ram, CLASS_SLOT + 4 * 3, 0x1e);
	(ram, |id: u32| (id < 0x77).then_some(0x30_0000 + 0xe0 * id))
}

#[test]
fn in_hand_follows_retails_trigger_test() {
	let (mut ram, rec) = held_ram();
	assert_eq!(in_hand_with(&ram, &rec), 0x1e);
	// the hero weapon word 0: not in hand
	put(&mut ram, WEAPON_WORD, 0);
	assert_eq!(in_hand_with(&ram, &rec), -1);
	put(&mut ram, WEAPON_WORD, 0x18f);
	// the model class holds another slot (the weapon is switching): not in hand
	put(&mut ram, CLASS_SLOT + 4 * 3, 0x10);
	assert_eq!(in_hand_with(&ram, &rec), -1);
	put(&mut ram, CLASS_SLOT + 4 * 3, 0x1e);
	// class index out of range, held slot out of range, no item table
	put(&mut ram, 0x30_0000 + 0xe0 * 0x1e + 0x0c, 64);
	assert_eq!(in_hand_with(&ram, &rec), -1);
	put(&mut ram, 0x30_0000 + 0xe0 * 0x1e + 0x0c, 3);
	put(&mut ram, HELD, -1);
	assert_eq!(in_hand_with(&ram, &rec), -1);
	put(&mut ram, HELD, 0x1e);
	assert_eq!(in_hand_with(&ram, |_| None), -1);
	assert_eq!(in_hand_with(&ram, &rec), 0x1e);
}

#[test]
fn the_reader_serves_only_the_computed_block() {
	let ram = vec![0u8; 0x40_0000];
	let mut w = [0xffu8; 4];
	// no item table and nothing held in an empty RAM: 0 and -1
	assert!(read(&ram, ITEM_TABLE, &mut w) && w == [0; 4]);
	assert!(read(&ram, IN_HAND, &mut w) && i32::from_le_bytes(w) == -1);
	let mut b = [0u8; 8];
	assert!(read(&ram, COMPUTED, &mut b) && b[4..] == (-1i32).to_le_bytes());
	let mut one = [0u8; 1];
	assert!(read(&ram, IN_HAND + 3, &mut one) && one[0] == 0xff);
	// outside the block: not ours (the window mapper decides)
	assert!(!read(&ram, COMPUTED + LEN, &mut w));
	assert!(!read(&ram, COMPUTED + LEN - 2, &mut w), "a span past the block");
	// [b80 U] a span over IN_HAND's end now reaches the upgrade request word: served
	assert!(read(&ram, IN_HAND + 2, &mut w));
	assert!(!read(&ram, crate::omni_dyn::BADGE, &mut w));
	assert!(!read(&ram, 0, &mut w));
	assert!(!read(&ram, ITEM_TABLE, &mut []));
}

/// The window mapper has no RAM behind the computed references, so a write fails (read-only fields).
#[test]
fn the_window_mapper_does_not_map_the_computed_block() {
	let ram = vec![0u8; 0x40_0000];
	for k in 0..LEN {
		assert_eq!(crate::omni_dyn::map(&ram, COMPUTED + k, 1), None);
	}
}

/// The in-hand words of D3's scan on both discs: USA = PAL - 0x80 through the disc table (the binding's "ntsc" values are made the same way).
#[test]
fn the_in_hand_words_map_to_the_usa_words_d3_read() {
	for (pal, usa) in [(HELD, 0x18_b068), (WEAPON_WORD, 0x18_a160), (CLASS_SLOT, 0x1a_7398), (SLOT_MAP, 0x13_9568)] {
		for sc in 0..=crate::disc_usa::SCOPE_BOOT {
			assert_eq!(crate::disc_usa::lookup(sc, pal), (usa, true), "{pal:#x} scope {sc}");
		}
	}
}

/// On bank states (skipped without the bank): the item table is found and the in-hand answer is the held slot or -1.
/// [b79 coord] Uses the uncached scan: `omni_dyn_items::table` keeps one process-wide cache with a 500 ms retry block, which a parallel
/// test on another RAM image of the same level key had armed (state 0011 read table 0 in the coordinator's full run).
#[test]
fn on_the_bank_the_table_is_found_and_the_answer_is_sane() {
	for state in ["0011", "0028", "0310"] {
		let Ok(ram) = std::fs::read(format!("DEVTREE/rac2/states/fg1/{state}/eeMemory.bin")) else { return };
		let t = crate::modern_grid::find_items(&ram).unwrap_or(0);
		assert!(t != 0 && t % 4 == 0, "state {state}: table {t:#x}");
		let held = rd(&ram, HELD).unwrap();
		let h = in_hand_with(&ram, |id| (id < crate::omni_dyn_items::RECORDS).then_some(t + id * crate::modern_grid::REC_SIZE));
		assert!(h == -1 || h == held, "state {state}: in hand {h} held {held}");
	}
}

/// [b80 U] The Upgrade words: the cursor word is `upgrade::cursor()` (-1 off the page) and the request word `upgrade`'s word; a read
/// of the request word marks the button wanted.
#[test]
fn the_upgrade_words_are_served() {
	let ram = vec![0u8; 0x1000];
	let mut w = [0u8; 4];
	assert!(read(&ram, WEAPON_CURSOR, &mut w));
	let c = i32::from_le_bytes(w);
	assert!(c == -1 || (0..0x38).contains(&c), "cursor {c}");
	assert!(read(&ram, UPGRADE_REQUEST, &mut w));
	assert!(crate::modern_grid::upgrade::wanted(), "a read asks for the button");
	let mut all = [0u8; LEN as usize];
	assert!(read(&ram, COMPUTED, &mut all) && all[8..12] == w);
}

/// [b82 E] The sharp-text words: served inside the block (the switch is a process global, so only the shape of the answer is checked here:
/// the flag is 0 or 1, the advance 0.0 without a frame or a finite positive number).
#[test]
fn the_sharp_text_words_are_served() {
	let ram = vec![0u8; 0x40_0000];
	let mut w = [0xffu8; 4];
	assert!(read(&ram, SHARP_TEXT, &mut w));
	assert!(u32::from_le_bytes(w) <= 1);
	assert!(read(&ram, TEXT_ADVANCE, &mut w));
	let a = f32::from_le_bytes(w);
	assert!(a == 0.0 || (a.is_finite() && a > 0.0), "{a}");
	assert_eq!((SHARP_TEXT, TEXT_ADVANCE, LEN), (COMPUTED + 0x1c, COMPUTED + 0x20, 0x24));
}
