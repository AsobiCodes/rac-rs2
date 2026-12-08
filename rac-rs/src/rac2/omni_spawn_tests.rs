use super::*;

/// Aranos spawn 0x311fb0, words 0..43 (bank state fg1\0012) [C].
const ARANOS_SPAWN: [u32; 44] = [
	0x27bdfff0, 0x3c02001b, 0x8c421ea4, 0xffb00000, 0x0080302d, 0x3c10001b, 0x8e101ea0, 0x0040282d, 0x0202102b, 0x1040002a, 0xffbf0008,
	0x240700ff, 0x92040020, 0x00000000, 0x2c8200fe, 0x54400021, 0x26100100, 0x3c02001b, 0x8c4219c8, 0x8e0300a0, 0x0043102b, 0x5440001b,
	0x26100100, 0x50870001, 0xa2040120, 0x00c0282d, 0x0c0c482a, 0x0200202d, 0x3c02001b, 0x8c421ea0, 0x0000282d, 0x3c03001b, 0x8c631eac,
	0x24060080, 0x02021023, 0x00021203, 0x000211c0, 0x00621821, 0x0060202d, 0x0c0bbd0c, 0xae030068, 0x3c02001b, 0x8c421dc0, 0x10400003,
];

fn words(base: u32, w: &[u32]) -> impl Fn(u32) -> Option<u32> + '_ {
	move |a| a.checked_sub(base).filter(|o| o % 4 == 0).and_then(|o| w.get((o / 4) as usize).copied())
}

#[test]
fn the_aranos_spawn_gives_its_frame_word_init_and_free_count() {
	let w = words(0x311fb0, &ARANOS_SPAWN);
	assert_eq!(spawn_at(&w, 0x311fb0, 0x1b1e9c), Some((0x1b19c8, 0x3120a8, 0x1b1dc0)));
	assert_eq!(spawn_at(&w, 0x311fb0, 0x1b255c), None, "the spawn of another table");
	assert_eq!(spawn_at(&w, 0x311fb4, 0x1b1e9c), None, "not at its start");
	let mut bad = ARANOS_SPAWN;
	bad[14] = 0x2c8200fd;
	assert_eq!(spawn_at(words(0x311fb0, &bad), 0x311fb0, 0x1b1e9c), None, "another compare");
}

/// Aranos init 0x3120a8, words 0..85 (bank state fg1\0012) [C].
const ARANOS_INIT: [u32; 86] = [
	0x27bdffe0, 0x24060100, 0xffb00000, 0xffb10008, 0x00a0802d, 0x0080882d, 0xffbf0010, 0x0c0bbd0c, 0x0000282d, 0x3c02001e, 0x240500ff,
	0x2442a8a0, 0x24060080, 0x02021021, 0x2409007f, 0x90430000, 0x34078080, 0x00073c38, 0x34e78000, 0x00073df8, 0xa2260023, 0x24087f80,
	0xa2230022, 0x3c04001e, 0xa22500a8, 0x2484a6c0, 0xa2250021, 0x306a00ff, 0xa2250061, 0x000a1840, 0xa2250062, 0x00641821, 0x3c02001b,
	0x8c421e9c, 0xfe270038, 0x02221023, 0xa6280036, 0x00021203, 0xa225006d, 0x00021400, 0xa22900a5, 0xae2200ac, 0xa22600a7, 0xa63000aa,
	0xa220006e, 0xa225006c, 0xa22900a4, 0xa22600a6, 0x84620000, 0x10500010, 0x3c04001e, 0x96230034, 0x92220022, 0x2484c8a0, 0x34650005,
	0xae200024, 0x00021080, 0xa6250034, 0xae200098, 0x00441021, 0x8c430000, 0x14600062, 0xae230064, 0x34a20002, 0x1000005f, 0xa6220034,
	0x3c02001e, 0x000a1880, 0x2442a300, 0x00621821, 0x8c640000, 0x14800004, 0xae240064, 0x96220034, 0x34420002, 0xa6220034, 0x92220022,
	0x3c03001e, 0x24639f40, 0x96240034, 0x00021080, 0x3c013f80, 0x44810800, 0x00431021, 0x8c450000, 0xae250024,
];

/// Aranos init's class tables (map, upd) [C].
const TABLES: (u32, u32) = (0x1da8a0, 0x1da300);

#[test]
fn inits_class_tables_are_read_from_its_code() {
	assert_eq!(init_tables(words(0x3120a8, &ARANOS_INIT), 0x3120a8), Some(TABLES));
	// USA level 17 init 0x311f18: the same words with other lo halves (crate r2l17_07: addiu -0x4ba0, -0x4f40) [C]
	let mut usa = ARANOS_INIT;
	(usa[11], usa[68]) = (0x2442b460, 0x2442b0c0);
	assert_eq!(init_tables(words(0x311f18, &usa), 0x311f18), Some((0x1db460, 0x1db0c0)));
	// the third table (0x1dc8a0, `sw v1, 0x64(s1)` for a class the level did not load) is not the update table
	assert_ne!(init_tables(words(0x3120a8, &ARANOS_INIT), 0x3120a8).map(|t| t.1), Some(0x1dc8a0));
	for (i, v, why) in [(72, 0, "no `sw a0, 0x64(s1)`"), (13, 0, "no `addu v0, s0, v0`"), (15, 0, "no `lbu v1, 0(v0)`"), (66, 0, "no lui")] {
		let mut bad = ARANOS_INIT;
		bad[i] = v;
		assert_eq!(init_tables(words(0x3120a8, &bad), 0x3120a8), None, "{why}");
	}
	assert_eq!(init_tables(words(0x3120a8, &ARANOS_INIT[..72]), 0x3120a8), None, "cut short");
}

#[test]
fn a_record_running_another_update_than_its_classs_is_refused_as_a_death_piece() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (cells, first, start, end) = (0x1b1e9c, 0x1964480u32, 0x1981880u32, 0x199a680u32);
	let src = start + 7 * REC;
	table(&mut ram, cells, first, start, end, src, 0x137e440);
	// Aranos 0012: class 2827 runs 0x3dbcf0; its death pieces (pool children) run the piece update 0x39e3f8 [C]
	wr32(&mut ram, src + 0xa8, 2827 << 16);
	wr8(&mut ram, TABLES.0 + 2827, 9);
	wr32(&mut ram, TABLES.1 + 4 * 9, 0x3dbcf0);
	assert_eq!(class_update(&ram, TABLES.0, TABLES.1, 2827), Some(0x3dbcf0));
	wr32(&mut ram, src + 0x64, 0x39e3f8);
	let e = admit(&ram, cells, TABLES, src, &[]).unwrap_err();
	assert_eq!(e, "death piece / part (update fn 0x39e3f8 differs from the class's 0x3dbcf0)");
	wr32(&mut ram, src + 0x64, 0x3dbcf0);
	let e = admit(&ram, cells, TABLES, src, &[]).err().unwrap_or_default();
	assert!(!e.contains("death piece"), "the class's own update is copyable: {e}");
}

#[test]
fn the_transform_update_is_known_by_its_first_ten_words() {
	assert!(xform_at(words(0x314a98, &XFORM), 0x314a98));
	let mut bad = XFORM;
	bad[9] = 0;
	assert!(!xform_at(words(0x314a98, &bad), 0x314a98));
	assert!(!xform_at(words(0x314a98, &XFORM[..9]), 0x314a98), "cut short");
}

#[test]
fn lo_halves_are_sign_extended() {
	assert_eq!(hilo(0x3c02001b, 0x8c421ea4), 0x1b1ea4);
	assert_eq!(hilo(0x3c04001a, 0x2484b368), 0x19b368);
}

use Slot::{Busy as B, Free as F, Tail as T};

#[test]
fn one_slot_runs_take_the_first_free_slot_or_the_tail() {
	assert_eq!(pick_run(&[B, F, B, T, T, T], 1, 0), Some(1));
	assert_eq!(pick_run(&[B, B, B, T, T, T], 1, 0), Some(3));
	assert_eq!(pick_run(&[B, B, B, B], 1, 0), None, "full");
	assert_eq!(pick_run(&[B, B, B, B], 1, 0), None);
	// no tail marker among the usable slots: the marker is the slot at the pool end
	assert_eq!(pick_run(&[B, F, B], 1, 0), Some(1));
}

#[test]
fn longer_runs_skip_short_gaps_and_may_run_past_the_tail() {
	assert_eq!(pick_run(&[F, B, F, F, B, T, T, T], 2, 0), Some(2));
	assert_eq!(pick_run(&[F, B, F, B, T, T, T], 3, 0), Some(4));
	assert_eq!(pick_run(&[F, B, F, B, T, T], 3, 0), None, "the run would leave the pool");
	assert_eq!(pick_run(&[F, F, B, T], 2, 0), Some(0));
	// the run's first slot is free or the tail itself, never past the tail
	assert_eq!(pick_run(&[B, B, T, T], 2, 0), Some(2));
}

#[test]
fn a_run_must_leave_the_kept_free_slots() {
	let mut s = vec![B; 10];
	s.extend([F, F, F]);
	s.extend([T; 3]);
	assert_eq!(pick_run(&s, 1, 5), Some(10), "6 free, 1 taken, 5 left");
	assert_eq!(pick_run(&s, 1, 6), None);
	assert_eq!(pick_run(&s, 2, 4), Some(10));
	assert_eq!(pick_run(&s, 0, 0), None);
}

#[test]
fn pointers_into_the_originals_pvar_or_record_move_to_the_copys() {
	let rb = |v| rebase(v, 0x199bc00, 0x80, 0x199c000, 0x1984180, 0x1985000);
	assert_eq!(rb(0x199bc00), 0x199c000);
	assert_eq!(rb(0x199bc7c), 0x199c07c);
	assert_eq!(rb(0x199bc80), 0x199bc80, "past the pvar: the next moby's");
	assert_eq!(rb(0x1984180 + 0x10), 0x1985010);
	assert_eq!(rb(0x1984280), 0x1984280, "the next record");
	assert_eq!(rb(0x1972280), 0x1972280, "the owner");
	assert_eq!(rb(0x3f800000), 0x3f800000);
}

#[test]
fn the_copy_keeps_the_slot_owned_words_and_gets_uid_minus_one() {
	let src: Vec<u8> = (0..0x100u32).map(|i| i as u8).collect();
	let mut fresh = vec![0u8; 0x100];
	fresh[0x28..0x2c].copy_from_slice(&0x1122_3344u32.to_le_bytes());
	fresh[0x68..0x6c].copy_from_slice(&0x0199_c000u32.to_le_bytes());
	fresh[0xa4..0xa8].copy_from_slice(&NO_CELL.to_le_bytes());
	fresh[0xac..0xb0].copy_from_slice(&0x0046_0000u32.to_le_bytes());
	let out = merged(&src, &fresh, |v| v);
	assert_eq!(&out[0x28..0x2c], &fresh[0x28..0x2c], "update link");
	assert_eq!(&out[0x68..0x6c], &fresh[0x68..0x6c], "pvar");
	assert_eq!(&out[0xa0..0xb0], &fresh[0xa0..0xb0], "free stamp, cell key, class word, index");
	assert_eq!(&out[0x10..0x1c], &src[0x10..0x1c], "position");
	assert_eq!(&out[0xb4..0x100], &src[0xb4..0x100], "bolts, owner, matrix");
	assert_eq!(out[0xb0], 0xff);
	assert_eq!(&out[0xb2..0xb4], &[0xff, 0xff]);
	assert_eq!(out[0xb1], src[0xb1]);
	let moved = merged(&src, &fresh, |v| v ^ 1);
	assert_eq!(&moved[0x10..0x14], &(u32::from_le_bytes(src[0x10..0x14].try_into().unwrap()) ^ 1).to_le_bytes(), "words are rebased");
	assert!((0..0x100).filter(|&o| slot_owned(o)).count() == 4 + 4 + 16);
}

#[test]
fn a_pool_childs_pvar_is_its_slots_block_and_a_placed_ones_the_gap() {
	let mut ram = vec![0u8; 0x0200_0000];
	let cells = 0x1b1e9c;
	let (first, start, end, base) = (0x1964480u32, 0x1981880u32, 0x199a680u32, 0x199a780u32);
	for (k, v) in [first, start, end, 0, base].iter().enumerate() {
		wr32(&mut ram, cells + 4 * k as u32, *v);
	}
	let child = start + 3 * REC;
	assert_eq!(pvar_size(&ram, cells, child, base + 3 * PV), Ok(PV));
	assert!(pvar_size(&ram, cells, child, base + 4 * PV).is_err());
	// three placed mobys with pvars 0x19cbb60, 0x19cbb60 + 0x4d0, + 0x1000 more
	for (k, p) in [0x19cbb60u32, 0x19cc030, 0x19cd030].iter().enumerate() {
		wr32(&mut ram, first + (k as u32 + 1) * REC + 0x68, *p);
	}
	assert_eq!(pvar_size(&ram, cells, first + REC, 0x19cbb60), Ok(0x4d0));
	assert!(pvar_size(&ram, cells, first + 2 * REC, 0x19cc030).unwrap_err().contains("too big"));
	assert!(pvar_size(&ram, cells, first + 3 * REC, 0x19cd030).unwrap_err().contains("unknown"));
}

#[test]
fn an_owner_link_ties_only_when_it_names_a_live_record_of_the_table() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (first, end) = (0x1964480u32, 0x199a680u32);
	let (src, owner) = (first + 9 * REC, first + 4 * REC);
	assert!(!owned_by_live(&ram, first, end, src), "no owner");
	wr32(&mut ram, src + 0xb8, owner);
	wr8(&mut ram, owner + 0x20, 1);
	assert!(owned_by_live(&ram, first, end, src), "a live wave manager / spawner");
	wr8(&mut ram, owner + 0x20, 0xfd);
	assert!(!owned_by_live(&ram, first, end, src), "a dead (deleted placed) owner: Aranos' pool children");
	wr8(&mut ram, owner + 0x20, 1);
	wr32(&mut ram, src + 0xb8, owner + 0x10);
	assert!(!owned_by_live(&ram, first, end, src), "not a record start");
	wr32(&mut ram, src + 0xb8, src);
	assert!(!owned_by_live(&ram, first, end, src), "itself");
}

#[test]
fn a_held_stamp_is_never_due_never_the_fence_and_names_its_copy() {
	let copy = 0x1981f80;
	let s = held_stamp(copy);
	assert!(s >= 0xfe00_0000, "never due for any frame count below 2^32 - 2^25");
	assert_ne!(s, STAMP_MAX);
	assert_eq!(stamp_owner(s), Some(copy));
	assert_ne!(held_stamp(copy), held_stamp(copy + REC));
	assert_eq!(stamp_owner(STAMP_MAX), None, "a fence");
	assert_eq!(stamp_owner(0x0001_2345), None, "retail's frame + 2");
	assert_eq!(stamp_owner(0), None);
}

#[test]
fn a_failed_find_is_kept_for_its_level_until_the_retry_time() {
	let t = Instant::now();
	let f = Fns { spawn: 0x311fb0, init: 0x3120a8, xform: 0x314a98, frame: 0x1b19c8, free: 0x1b1dc0, map: TABLES.0, upd: TABLES.1 };
	assert_eq!(cached(None, 0, 0x1b1e9c, t), None, "nothing cached: scan");
	let miss = Some((0, 0x1b1e9c, Found::No(t)));
	assert_eq!(cached(miss, 0, 0x1b1e9c, t + Duration::from_secs(1)), Some(None), "no scan per call");
	assert_eq!(cached(miss, 0, 0x1b1e9c, t + RETRY), None, "asked again after the retry time");
	assert_eq!(cached(miss, 1, 0x1b1e9c, t), None, "another level");
	assert_eq!(cached(miss, 0, 0x1b255c, t), None, "another table");
	assert_eq!(cached(Some((0, 0x1b1e9c, Found::Yes(f))), 0, 0x1b1e9c, t), Some(Some(f)));
}

/// A table at `cells` with records from `first`, pool `start..end`; `src` a live enemy (class header `hdr`, +0x46 = 5).
fn table(ram: &mut [u8], cells: u32, first: u32, start: u32, end: u32, src: u32, hdr: u32) {
	for (k, v) in [first, start, end].iter().enumerate() {
		wr32(ram, cells + 4 * k as u32, *v);
	}
	wr8(ram, src + 0x20, 0);
	wr32(ram, src + 0x24, hdr);
	wr32(ram, hdr + 0x44, 5 << 16);
	wr8(ram, src + 0x21, 0xff);
}

#[test]
fn a_copy_is_refused_also_when_made_does_not_list_it() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (cells, first, start, end) = (0x1b1e9c, 0x1964480u32, 0x1981880u32, 0x199a680u32);
	let src = start + 7 * REC;
	table(&mut ram, cells, first, start, end, src, 0x137e440);
	wr32(&mut ram, src + 0xb0, 0xffff_00ff);
	assert!(is_copy(&ram, src));
	assert_eq!(admit(&ram, cells, TABLES, src, &[]).unwrap_err(), "is a copy", "restored by a quick load: uid -1");
	wr32(&mut ram, src + 0xb0, 0);
	assert!(!is_copy(&ram, src));
	assert_ne!(admit(&ram, cells, TABLES, src, &[]).err().as_deref(), Some("is a copy"), "a retail enemy (uid 0)");
}

#[test]
fn a_squad_member_keeps_a_loaded_group_and_an_unloaded_one_is_refused() {
	// retail's own range test: group <= the level's group count word (Maktar 52, Barlow 55 on the bank states) [C]
	assert!(group_ok(0xff, 0x21), "no group");
	assert!(group_ok(20, 52), "Maktar arena squad 20");
	assert!(group_ok(52, 52), "the last loaded group");
	assert!(!group_ok(53, 52), "past the count");
	assert!(!group_ok(0, -1), "a level without groups");
	let mut ram = vec![0u8; 0x0200_0000];
	let (cells, first, start, end) = (0x1b1e9c, 0x1964480u32, 0x1981880u32, 0x199a680u32);
	let src = start + 7 * REC;
	table(&mut ram, cells, first, start, end, src, 0x137e440);
	wr32(&mut ram, cells + 0x1c, 0x21);
	wr8(&mut ram, src + 0x21, 5);
	let e = admit(&ram, cells, TABLES, src, &[]).err().unwrap_or_default();
	assert!(!e.contains("squad"), "a squad member is copyable: {e}");
	wr8(&mut ram, src + 0x21, 0x22);
	assert_eq!(admit(&ram, cells, TABLES, src, &[]).unwrap_err(), "squad group 34 the level did not load");
}

#[test]
fn a_squad_members_copy_keeps_the_originals_group_byte() {
	let mut src = vec![0u8; 0x100];
	src[0x20..0x24].copy_from_slice(&[0x01, 0x14, 0x3d, 0x80]);
	let out = merged(&src, &vec![0u8; 0x100], |v| v);
	assert_eq!(out[0x21], 0x14, "group 20 kept: never 0xff (Barlow 0x454aa8 reads table[+0x21] with no 0xff test)");
}

#[test]
fn the_free_count_keeps_retails_low_pool_line() {
	assert!(room(101, 1));
	assert!(!room(100, 1), "retail's kill function drops fewer bolts under 100 free");
	assert!(room(116, 16));
	assert!(!room(115, 16));
	assert!(!room(0, 1));
}

#[test]
fn held_slots_carry_their_copys_stamp_and_the_tail_moves_after_the_run() {
	let mut ram = vec![0u8; 0x0200_0000];
	let start = 0x1981880u32;
	let slots = [B, B, T, T, T, T];
	let slot = start + 2 * REC;
	hold(&mut ram, slot, 3, &slots, 2);
	for j in 1..3 {
		assert_eq!(rd8(&ram, slot + j * REC + 0x20), 0xfe);
		assert_eq!(rd32(&ram, slot + j * REC + 0xa0), Some(held_stamp(slot)));
	}
	assert_eq!(rd8(&ram, slot + 3 * REC + 0x20), 0xff, "the tail marker after the run");
}

/// A live copy at slot `i` holding the next `k - 1` slots.
fn live_copy(ram: &mut [u8], start: u32, i: u32, k: u32) {
	let c = start + i * REC;
	wr8(ram, c + 0x20, 0);
	wr32(ram, c + 0xb0, 0xffff_00ff);
	for j in 1..k {
		wr8(ram, c + j * REC + 0x20, 0xfe);
		wr32(ram, c + j * REC + 0xa0, held_stamp(c));
	}
}

#[test]
fn a_gone_copy_frees_only_the_slots_its_own_stamp_names() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (start, end) = (0x1981880u32, 0x1981880u32 + 20 * REC);
	let slot = |i: u32| start + i * REC;
	// RV105 S2 m3: after F9 copy A sits at slot 8 (k 3, holding 9 and 10); `made` still names copy B at slot 9 from before the load
	live_copy(&mut ram, start, 8, 3);
	assert!(orphans(&ram, start, end).is_empty(), "A's held slots stay held: no slot inside A's pvar is freed");
	// a plain free slot (retail's stamp) and a fence are never touched
	wr8(&mut ram, slot(15) + 0x20, 0xfe);
	wr32(&mut ram, slot(15) + 0xa0, 0x1234);
	wr8(&mut ram, slot(16) + 0x20, 0xfe);
	wr32(&mut ram, slot(16) + 0xa0, STAMP_MAX);
	assert!(orphans(&ram, start, end).is_empty());
	// A killed (retail delete: state 0xfe): both its held slots go back
	wr8(&mut ram, slot(8) + 0x20, 0xfe);
	assert_eq!(orphans(&ram, start, end), vec![slot(9), slot(10)]);
	// A's slot taken by a retail moby (uid 0): not a copy, so its old held slots are orphans too
	wr8(&mut ram, slot(8) + 0x20, 0);
	wr32(&mut ram, slot(8) + 0xb0, 0);
	assert_eq!(orphans(&ram, start, end), vec![slot(9), slot(10)]);
}

#[test]
fn a_held_slot_past_a_gap_or_too_far_from_its_copy_is_an_orphan() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (start, end) = (0x1981880u32, 0x1981880u32 + 40 * REC);
	let slot = |i: u32| start + i * REC;
	live_copy(&mut ram, start, 2, 4);
	// slot 4 lost its stamp (taken back): slot 5 no longer joins the copy
	wr32(&mut ram, slot(4) + 0xa0, 0);
	assert_eq!(orphans(&ram, start, end), vec![slot(5)]);
	// a stamp naming a copy more than MAX_K - 1 slots back
	let mut ram = vec![0u8; 0x0200_0000];
	live_copy(&mut ram, start, 2, MAX_K);
	assert!(orphans(&ram, start, end).is_empty(), "the longest pvar a copy takes");
	let far = slot(2 + MAX_K);
	wr8(&mut ram, far + 0x20, 0xfe);
	wr32(&mut ram, far + 0xa0, held_stamp(slot(2)));
	assert_eq!(orphans(&ram, start, end), vec![far]);
}

#[test]
fn the_copy_is_filed_with_inits_bounds_word() {
	let mut ram = vec![0u8; 0x0200_0000];
	let (src, hdr) = (0x1984580u32, 0x137e440u32);
	assert_eq!(filing_word(&ram, src), 0, "no class header");
	wr32(&mut ram, src + 0x24, hdr);
	wr32(&mut ram, hdr + 0x10, 0x13b6860);
	wr32(&mut ram, src + 0x98, 0);
	assert_eq!(filing_word(&ram, src), 0x13b6860, "Aranos 0012 class 2827: the record's +0x98 is 0, init's is the header's +0x10");
}
