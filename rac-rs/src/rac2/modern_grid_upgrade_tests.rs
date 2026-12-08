//! [b80 U] Tests of the Upgrade button's rules (modern_grid_upgrade.rs).

use super::*;

#[test]
fn the_button_is_wanted_only_shortly_after_a_read() {
	assert!(!wanted_at(100, 0), "never read");
	assert!(wanted_at(100, 100));
	assert!(wanted_at(100 + WANT_FIELDS, 100));
	assert!(!wanted_at(101 + WANT_FIELDS, 100));
	// the field counter wraps
	assert!(wanted_at(3, u32::MAX - 2));
}

#[test]
fn a_press_counts_up_and_names_the_slot() {
	let a = next_request(0, 0x1e);
	assert_eq!(a, (1 << 8) | 0x1e);
	let b = next_request(a, 0x2a);
	assert_eq!(b, (2 << 8) | 0x2a);
	// the counter wraps past 24 bits to 1, never to 0 (0 = never pressed)
	assert_eq!(next_request(0xffff_ff00 | 0x10, 0x10) >> 8, 1);
	assert_ne!(next_request(0xffff_ff00, 0), 0);
}

#[test]
fn the_cursor_slot_is_an_owned_cell_of_the_page() {
	let items = [30, 42, 0, 24, 23, 41, 26, 45];
	let all = |_: u32| true;
	assert_eq!(cursor_slot([1, 1, 0], &items, 4, all), 42);
	assert_eq!(cursor_slot([1, 0, 1], &items, 4, all), 23);
	assert_eq!(cursor_slot([1, 2, 0], &items, 4, all), -1, "a hole");
	assert_eq!(cursor_slot([1, 1, 0], &items, 4, |it| it != 42), -1, "not owned");
	assert_eq!(cursor_slot([0, 1, 0], &items, 4, all), -1, "no cursor");
	assert_eq!(cursor_slot([1, 4, 0], &items, 4, all), -1, "column out of range");
	assert_eq!(cursor_slot([1, 0, 2], &items, 4, all), -1, "row out of range");
}

#[test]
fn the_button_sits_beside_equip_inside_the_detail_panel() {
	use crate::modern_grid_page::{BUTTON, DETAIL_PANEL, VIEWPORT};
	assert!(RECT.x >= BUTTON.right() + 8.0 && RECT.y == BUTTON.y && RECT.h == BUTTON.h);
	assert!(RECT.right() <= VIEWPORT.right() && RECT.right() <= DETAIL_PANEL.right());
}
