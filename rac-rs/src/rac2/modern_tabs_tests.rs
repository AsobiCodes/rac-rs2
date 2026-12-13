use super::*;

#[test]
fn modern_tabs_switch_sends_back_once_then_cross_at_the_root() {
	let mut s = Switch::new(2);
	assert_eq!(s.on_sub(0), (true, false)); // Weapons up, Quick Select asked: Triangle once
	assert_eq!(s.on_sub(0), (false, false));
	s.age += RESEND; // [b45 P4A] B28: a Triangle the page did not take is sent again
	assert_eq!(s.on_sub(0), (true, false));
	assert!(s.on_root()); // root: cursor + Cross
	assert!(!s.on_root()); // not again before RESEND fields
	s.age += RESEND;
	assert!(s.on_root());
	assert_eq!(s.on_sub(2), (false, true)); // the asked page ends it
}

#[test]
fn modern_tabs_switch_lives_through_retail_page_gaps() {
	let mut s = Switch::new(5);
	assert!(!s.gone(true)); // Weapons up, no Cross yet: keep
	assert!(!s.gone(false)); // Triangle: one field with no page
	assert!(s.on_root());
	assert!(!s.gone(false)); // Cross: one field with no page
	assert!(s.gone(true)); // a page after the Cross (Options: classic): over
}

#[test]
fn modern_tabs_switch_dropped_when_the_pause_closes() {
	let mut s = Switch::new(3);
	assert!(!s.gone(false));
	assert!(!s.gone(false));
	assert!(s.gone(false)); // three fields with no page: Start closed the pause
}

// [b126 Q2d] rac-rs2#28: L1 / R1 on a sub page ask the previous / next tab, wrapping over 7 rows (+ the extra Achievements tab).
#[test]
fn modern_tabs_bumpers_wrap_both_ways_with_and_without_the_extra_tab() {
	use rac_engine::input::binds::{BIT, L1, R1};
	let (l1, r1) = (BIT[L1], BIT[R1]);
	assert_eq!(bumper_tab(0, 7, l1), Some(6)); // Weapons -> Special
	assert_eq!(bumper_tab(0, 8, l1), Some(7)); // Weapons -> Achievements
	assert_eq!(bumper_tab(6, 7, r1), Some(0)); // Special -> Weapons
	assert_eq!(bumper_tab(6, 8, r1), Some(7)); // Special -> Achievements
	assert_eq!(bumper_tab(4, 8, r1), Some(5)); // Help -> Options
	assert_eq!(bumper_tab(4, 8, l1), Some(3)); // Help -> Items
	assert_eq!(bumper_tab(3, 8, l1 | r1), None); // both: nothing
	assert_eq!(bumper_tab(3, 8, 0), None);
	assert_eq!(bumper_tab(3, 0, r1), None);
}

#[test]
fn modern_tabs_bumpers_strip_the_shoulders_and_ask_one_switch() {
	use rac_engine::input::binds::{BIT, CROSS, R1};
	*lock() = None;
	SH_PREV.store(0, Ordering::Relaxed);
	SH_EAT.store(0, Ordering::Relaxed);
	note_pad(BIT[R1] | BIT[CROSS]);
	assert_eq!(bumpers(4, BIT[R1] | BIT[CROSS]), BIT[CROSS]); // the game never gets R1 here
	assert_eq!(lock().map(|s| s.tab), Some(5)); // Help -> Options
	assert_eq!(eat(BIT[R1]), 0); // held on: not the root's Right
	note_pad(BIT[R1]); // still held: no new edge, no second switch
	*lock() = None;
	assert_eq!(bumpers(4, BIT[R1]), 0);
	assert!(lock().is_none());
	note_pad(0); // released: nothing eaten any more
	assert_eq!(eat(BIT[R1]), BIT[R1]);
	*lock() = None;
}
