//! Tests of the Modern 2.0 Missions page builder [b102 M4].
use super::*;
use crate::modern2_area_map::Keys;
use crate::modern_area::{Area, Kind, Mission, Words};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::input::{Device, GlyphSet};
use rac_engine::ui::skin::{scoped, Skin};

fn area(level: u32, rows: usize, cur: Option<usize>, done_desc: bool) -> Area {
	let rows = (0..rows).map(|i| Mission { name: format!("Mission {i}"), done: i % 2 == 1 }).collect();
	Area { kind: Kind::Missions, level, planet: "Notak".into(), loc: "Space".into(), rows, cur, desc: "Go and do the thing with the thing.".into(), done_desc, words: Words::default() }
}

fn built(a: &Area, win: Rect) -> Built {
	let keys = Keys::sample();
	let f = Facts { area: a, device: Device::Keyboard, glyphs: GlyphSet::from_index(0), keys: &keys, aspect: Some(16.0 / 9.0) };
	k::scoped_window(win, || scoped(Skin::V2, || build(&f, &FontMeasure)))
}

fn texts(b: &Built) -> Vec<String> {
	b.prims.iter().filter_map(|p| if let Prim::Text(t) = p { Some(t.text.to_string()) } else { None }).collect()
}

#[test]
fn rows_description_and_one_hole() {
	for win in [Rect::new(0.0, 0.0, 1280.0, 720.0), Rect::new(-160.0, 0.0, 1600.0, 720.0), Rect::new(0.0, -40.0, 1280.0, 800.0)] {
		let b = built(&area(5, 4, Some(1), false), win);
		assert_eq!(b.holes.len(), 1);
		let h = b.holes[0].rect;
		assert!(h.x >= 0.0 && h.right() <= 1280.0 && h.bottom() <= k::grid::HINT_Y);
		let t = texts(&b);
		assert!(t.iter().any(|s| s.contains("Mission 3")), "all four rows listed");
		assert!(t.iter().any(|s| s.contains("Go and do")));
		for p in &b.prims {
			if let Prim::Text(t) = p {
				assert!(t.y <= k::grid::HINT_Y + 0.01);
				if t.px > k::HINT_PX {
					assert!(t.y < k::grid::HINT_Y - 16.0, "{}", t.text);
				}
			}
		}
	}
}

#[test]
fn done_row_says_mission_completed() {
	// [b102 review n1] the reader's localised done text (`a.desc`) is drawn; the English line only when it is empty.
	let mut a = area(5, 3, Some(1), true);
	a.desc = "Mission accomplie.".into();
	let t = texts(&built(&a, Rect::new(0.0, 0.0, 1280.0, 720.0)));
	assert!(t.iter().any(|s| s == "Mission accomplie.") && !t.iter().any(|s| s == "Mission Completed."));
	a.desc.clear();
	let t = texts(&built(&a, Rect::new(0.0, 0.0, 1280.0, 720.0)));
	assert!(t.iter().any(|s| s == "Mission Completed."));
}

#[test]
fn level_24_has_an_empty_list_and_keeps_the_video_hole() {
	let b = built(&area(24, 0, None, false), Rect::new(0.0, 0.0, 1280.0, 720.0));
	assert_eq!(b.holes.len(), 1);
	assert!(!texts(&b).iter().any(|s| s.contains("Mission ")));
}

#[test]
fn first_row_keeps_the_cursor_visible() {
	assert_eq!(first_row(Some(0), 20), 0);
	assert_eq!(first_row(Some(10), 20), 4);
	assert_eq!(first_row(Some(19), 20), 13);
	assert_eq!(first_row(None, 3), 0);
}
