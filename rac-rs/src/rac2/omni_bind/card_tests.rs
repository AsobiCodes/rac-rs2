//! [b79 S] Tests of the card events (card.rs).

use super::*;

fn w(state: u32, cur: i32, fd: Option<i32>) -> Words {
	Words { state, cmd: -1, target: -1, result: 0, cur, level: 3, fd_slot: fd, fd_pos: 0 }
}

#[test]
fn slot_names() {
	assert_eq!(slot_of_name("save0.bin"), Some(0));
	assert_eq!(slot_of_name("save3.bin"), Some(3));
	assert_eq!(slot_of_name("save12.bin"), None);
	assert_eq!(slot_of_name("icon.sys"), None);
}

#[test]
fn an_autosave_reports_saving_once_with_the_current_slot() {
	let mut c = CardWatcher::default();
	assert!(c.step(&w(2, 1, None)).is_empty());
	assert!(c.step(&w(0xf, 1, None)).is_empty(), "0xf checks the slot record, it writes nothing");
	assert_eq!(c.step(&w(0x10, 1, None)), vec![CardEvent::Saving(1)]);
	assert!(c.step(&w(0x10, 1, Some(1))).is_empty());
	assert!(c.step(&w(0, 1, None)).is_empty());
	assert_eq!(c.step(&w(0x10, 1, None)), vec![CardEvent::Saving(1)], "the next autosave is a new event");
}

#[test]
fn a_whole_save_reports_the_slot_the_menu_wrote_before_it_queued_the_command() {
	let mut c = CardWatcher::default();
	assert!(c.step(&w(2, 0, None)).is_empty());
	// FUN_002df6d0 wrote the slot word (2) and queued 0x13; the state machine takes it.
	assert_eq!(c.step(&w(0x13, 2, None)), vec![CardEvent::Saving(2)]);
	assert!(c.step(&w(0x14, 2, Some(2))).is_empty(), "0x13 -> 0x14 is the same write");
	assert!(c.step(&w(0, 2, None)).is_empty());
	// The open file wins over the slot word.
	let mut c = CardWatcher::default();
	assert_eq!(c.step(&w(0x14, 0, Some(3))), vec![CardEvent::Saving(3)]);
}

#[test]
fn a_write_with_no_slot_known_waits_for_the_file_or_its_end() {
	let mut c = CardWatcher::default();
	assert!(c.step(&w(0x13, -1, None)).is_empty());
	assert_eq!(c.step(&w(0x14, -1, Some(1))), vec![CardEvent::Saving(1)]);
	assert!(c.step(&w(0, -1, None)).is_empty());
	// Never a slot: nothing.
	let mut c = CardWatcher::default();
	assert!(c.step(&w(0x10, -2, None)).is_empty());
	assert!(c.step(&w(0, -2, None)).is_empty());
}

#[test]
fn a_load_reports_save_loaded_when_the_load_states_are_left_without_an_error() {
	let mut c = CardWatcher::default();
	assert!(c.step(&w(0x17, -1, Some(1))).is_empty(), "the summary scan is no load");
	assert!(c.step(&w(2, -1, None)).is_empty());
	assert!(c.step(&w(0xd, 1, None)).is_empty());
	assert!(c.step(&w(0xe, 1, Some(1))).is_empty());
	assert_eq!(c.step(&w(0, 1, None)), vec![CardEvent::SaveLoaded(1)]);
	assert!(c.step(&w(0, 1, None)).is_empty());
	// A failed load (error code in the result word): nothing.
	let mut c = CardWatcher::default();
	c.step(&w(0xe, 2, Some(2)));
	let mut end = w(0, 2, None);
	end.result = 0x1b;
	assert!(c.step(&end).is_empty());
}

#[test]
fn a_savestate_start_sends_one_save_loaded_for_its_slot_in_the_first_level_field() {
	let mut c = CardWatcher::new(true);
	let mut title = w(2, 0, None);
	title.level = NO_LEVEL;
	assert!(c.step(&title).is_empty(), "not at the title");
	assert_eq!(c.step(&w(2, 0, None)), vec![CardEvent::SaveLoaded(0)]);
	assert!(c.step(&w(2, 0, None)).is_empty(), "once");
	// No slot in the state: nothing, ever.
	let mut c = CardWatcher::new(true);
	assert!(c.step(&w(2, -1, None)).is_empty());
	assert!(c.step(&w(2, 3, None)).is_empty());
	// A cold boot: nothing.
	let mut c = CardWatcher::new(false);
	assert!(c.step(&w(2, 0, None)).is_empty());
	// A real load in the first level field: one event, the load's.
	let mut c = CardWatcher::new(true);
	let mut l = w(0xe, 2, Some(2));
	l.level = NO_LEVEL;
	c.step(&l);
	assert_eq!(c.step(&w(0, 2, None)), vec![CardEvent::SaveLoaded(2)]);
	assert!(c.step(&w(0, 2, None)).is_empty());
}

#[test]
fn the_front_end_is_no_level_or_a_load_in_progress() {
	let mut x = w(2, -1, None);
	x.level = NO_LEVEL;
	assert!(front_of(&x));
	x.level = 0;
	assert!(!front_of(&x), "the intro flight after New Game");
	x.state = 0xe;
	assert!(front_of(&x), "a load has written the save's level word before it ends");
	x.state = 0x17;
	assert!(!front_of(&x));
}

#[test]
fn the_words_are_read_from_ram_with_the_slot_as_a_signed_half() {
	let mut ram = vec![0u8; 0x20_0000];
	let put = |ram: &mut Vec<u8>, a: u32, v: u32| ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
	put(&mut ram, STATE, 0x10);
	put(&mut ram, CMD, u32::MAX);
	put(&mut ram, CURRENT, 0xbeef_0002); // the high half is the summary scan's slot (0x13947a)
	put(&mut ram, 0x1a7a78, 5);
	let x = words_of(&ram, |a| a, 0x1a7a78, Some((2, 8)));
	assert_eq!((x.state, x.cmd, x.cur, x.level, x.fd_slot, x.fd_pos), (0x10, -1, 2, 5, Some(2), 8));
	put(&mut ram, CURRENT, 0xfffe);
	assert_eq!(words_of(&ram, |a| a, 0x1a7a78, None).cur, -2);
}

/// Real RAM of runs where they are on this PC (skipped elsewhere): the title, the intro after New Game, a USA load.
#[test]
fn real_dumps() {
	let pal = |f: &str| std::fs::read(format!("DEVTREE/scratch_rc2_hf/hf1/fo2/dumps_no/{f}")).ok();
	if let (Some(title), Some(intro)) = (pal("ram00540.bin"), pal("ram00900.bin")) {
		let t = words_of(&title, |a| a, 0x1a7a78, None);
		assert_eq!((t.state, t.cmd, t.level), (2, -1, -1));
		assert!(front_of(&t));
		let i = words_of(&intro, |a| a, 0x1a7a78, None);
		assert_eq!(i.level, 0);
		assert!(!front_of(&i));
	}
	if let Ok(usa) = std::fs::read("DEVTREE/scratch_rc2_b42/b71/m/d_ld_usa/ram00760.bin") {
		let u = words_of(&usa, |a| a - 0x80, 0x1a79f8, None);
		assert_eq!((u.state, u.cmd, u.cur, u.level), (0xe, -1, 0, 0));
		assert!(front_of(&u), "the USA load has written level 0 while it runs");
	}
}

/// [b79 P1] The card words route through `va` (disc_usa_tests' constant scan): on USA every scope must give the boot-data map's address.
#[test]
fn card_words_route_the_same_in_every_usa_scope() {
	for pal in [STATE, CMD, TARGET, RESULT, CURRENT] {
		let boot = crate::disc_usa::lookup(crate::disc_usa::SCOPE_BOOT, pal);
		assert!(boot.1 && boot.0 == pal - 0x80, "{pal:#x}: {boot:?}");
		for sc in 0..crate::disc_usa::SCOPE_BOOT {
			assert_eq!(crate::disc_usa::lookup(sc, pal), boot, "{pal:#x} scope {sc}");
		}
	}
}

fn lv(state: u32, level: i32, result: i32) -> Words {
	Words { state, level, result, ..w(state, 0, None) }
}

#[test]
fn a_load_from_the_title_is_front_end_until_it_ends() {
	let mut t = FrontTracker::default();
	assert!(t.step(&lv(0, -1, 0)));
	assert!(t.step(&lv(0xd, -1, 0)));
	assert!(t.step(&lv(0xe, 0, 0)), "the load has written the level word, still the front end");
	assert!(!t.step(&lv(0, 0, 0)), "the level plays");
}

#[test]
fn a_load_begun_inside_a_level_is_never_the_front_end() {
	let mut t = FrontTracker::default();
	assert!(!t.step(&lv(0, 0, 0)));
	assert!(!t.step(&lv(0xd, 0, 0)));
	assert!(!t.step(&lv(0xe, 0, 0)));
	assert!(!t.step(&lv(0, 0, 0x0e)), "a failed load on level 0 must not look like a New Game start");
}

#[test]
fn a_later_title_load_is_front_end_again() {
	let mut t = FrontTracker::default();
	t.step(&lv(0xe, 3, 0));
	assert!(!t.step(&lv(0, 3, 0)));
	assert!(t.step(&lv(0, -1, 0)), "Quit Game: level word -1");
	assert!(t.step(&lv(0xd, -1, 0)));
	assert!(t.step(&lv(0xe, 5, 0)));
}
