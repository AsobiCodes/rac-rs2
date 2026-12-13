use super::*;
use crate::modern_screen::{DOWN, UP};

#[test]
fn extra_ui_late_drag_and_back_cannot_reach_another_record() {
	let mut q = crate::modern_optlist::Requests { record: 0, queue: vec![] };
	q.push(1, Req::Row(1, true));
	q.push(2, Req::Volume(1, 200));
	q.push(2, Req::Volume(1, 900));
	assert_eq!(q.take(2), [Req::Volume(1, 900)]);
	q.push(2, Req::Volume(1, 500));
	q.push(2, Req::Back);
	assert!(q.take(1).is_empty());
	assert!(q.take(2).is_empty());
	q.push(1, Req::Row(2, false));
	q.push(1, Req::Row(2, true));
	assert_eq!(q.take(1), [Req::Row(2, false), Req::Row(2, true)]);
}

/// Simulate the retail handler's edge test on rows and its held test
/// on volume. Unlike a RAM-write test this catches movement on the wrong bar.
fn feed(s: &mut Sound, req: Req) -> (usize, usize) {
	let mut c = Controller::default();
	let (mut last, mut moves, mut confirms) = (0, 0, 0);
	for field in 0..400 {
		let requests = [req];
		let b = c.step(s, 0, last, if field == 0 { &requests } else { &[] });
		let edge = b & !last;
		if edge & (UP | DOWN) != 0 {
			s.cursor = (s.cursor + if edge == UP { 2 } else { 1 }) % 3;
			moves += 1;
		}
		if b & (LEFT | RIGHT) != 0 {
			assert!(s.cursor < 2);
			let value = if s.cursor == 0 { &mut s.sfx } else { &mut s.music };
			*value = if b == LEFT { value.saturating_sub(3) } else { (*value + 3).min(VOLUME_MAX) };
		}
		if edge & BIT[CROSS] != 0 {
			assert_eq!(s.cursor, 2);
			s.stereo = !s.stereo;
			confirms += 1;
		}
		if b == 0 && !c.walk.busy() && c.slide.is_none() { return (moves, confirms) }
		last = b;
	}
	panic!("volume or row did not settle");
}

#[test]
fn extra_ui_sound_selects_then_adjusts_only_the_requested_track() {
	let mut s = Sound { cursor: 2, music: 101, ..Default::default() };
	assert_eq!(feed(&mut s, Req::Volume(0, VOLUME_MAX)), (2, 0));
	assert_eq!((s.sfx, s.music, s.stereo), (1024, 101, false));
	assert_eq!(feed(&mut s, Req::Volume(1, 0)), (1, 0));
	assert_eq!((s.sfx, s.music), (1024, 0));
	assert_eq!(feed(&mut s, Req::Volume(1, 512)), (0, 0));
	assert_eq!(s.music, 513);
	assert_eq!(feed(&mut s, Req::Row(2, false)), (1, 0));
	assert!(!s.stereo);
	assert_eq!(feed(&mut s, Req::Row(2, true)), (0, 1));
	assert!(s.stereo);
}

#[test]
fn extra_ui_sound_cancels_on_real_input_back_or_unresponsive_page() {
	let mut c = Controller::default();
	let s = Sound::default();
	let req = Req::Volume(0, 800);
	assert_eq!(c.step(&s, 0, 0, &[req]), RIGHT);
	assert_eq!(c.step(&s, DOWN, RIGHT, &[]), DOWN);
	assert_eq!(c.step(&s, 0, DOWN, &[]), 0);
	assert_eq!(c.step(&s, 0, 0, &[req]), RIGHT);
	assert_eq!(c.step(&s, 0, RIGHT, &[Req::Back]), 0);
	assert_eq!(c.step(&s, 0, 0, &[]), BIT[TRIANGLE]);
	let mut c = Controller::default();
	assert_eq!(c.step(&s, 0, 0, &[req]), RIGHT);
	for _ in 0..8 { c.step(&s, 0, RIGHT, &[]); }
	assert!(c.slide.is_none());
	assert_eq!(c.step(&s, 0, 0, &[]), 0);
}
