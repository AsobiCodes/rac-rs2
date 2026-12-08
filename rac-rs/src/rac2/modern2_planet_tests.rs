use super::*;
use crate::modern_planet::{Mission, Words};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::kit::skin2::DESIGN_RECT;

fn planet(n: usize) -> Planet {
	Planet {
		level: 19,
		title: "Planet Grelbin".into(),
		name: "Grelbin".into(),
		loc: "Tundor Wastes".into(),
		rows: (0..n).map(|i| Mission { name: format!("Mission {i}"), done: i % 2 == 1 }).collect(),
		plat: (5, 2, 3),
		words: Words::default(),
	}
}

fn built(p: &Planet, device: Device, aspect: Option<f32>) -> Built {
	build(&Facts { planet: p, device, glyphs: GlyphSet::PlayStation, aspect }, &FontMeasure)
}

fn inside(r: Rect, outer: Rect) -> bool {
	r.x >= outer.x && r.y >= outer.y && r.right() <= outer.right() + 0.01 && r.bottom() <= outer.bottom() + 0.01
}

fn texts(b: &Built) -> Vec<String> {
	b.prims.iter().filter_map(|p| if let Prim::Text(t) = p { Some(t.text.clone()) } else { None }).collect()
}

#[test]
fn hole_and_buttons_inside_the_design_rect() {
	for aspect in [None, Some(4.0 / 3.0), Some(21.0 / 9.0)] {
		let p = planet(3);
		let b = built(&p, Device::Keyboard, aspect);
		assert_eq!(b.holes.len(), 1);
		assert!(inside(b.holes[0].rect, SIDE), "{aspect:?}: hole in the side panel");
		assert_eq!(b.holes[0].src, PLANET_SRC);
		assert_eq!(b.hits.len(), 3);
		for (r, _) in &b.hits {
			assert!(inside(*r, SIDE) && inside(*r, DESIGN_RECT));
			assert!(r.y >= b.holes[0].rect.bottom(), "buttons under the planet");
		}
	}
}

#[test]
fn buttons_press_triangle_circle_cross() {
	let p = planet(2);
	let b = built(&p, Device::Pad, None);
	let bits: Vec<u16> = b.hits.iter().map(|h| h.1).collect();
	assert_eq!(bits, vec![0x10, 0x20, 0x40]);
	for (r, bit) in &b.hits {
		assert_eq!(b.hit(r.cx(), r.cy()), Some(*bit));
	}
	assert_eq!(b.hit(CARD.cx(), CARD.cy()), None);
	assert_eq!(b.hit(5.0, 5.0), None);
}

#[test]
fn texts_show_title_area_missions_and_counts() {
	let p = planet(3);
	let t = texts(&built(&p, Device::Keyboard, None));
	for want in ["PLANET GRELBIN", "Tundor Wastes", "Mission 0", "Mission 2", "5", "2", "3", "1/3", "BLAST OFF", "PLAY MOVIE", "EXIT"] {
		assert!(t.iter().any(|s| s == want), "missing {want}: {t:?}");
	}
}

#[test]
fn many_rows_stay_above_the_platinum_panel() {
	assert_eq!(row_pitch(0, 300.0), 52.0);
	assert_eq!(row_pitch(3, 300.0), 52.0);
	assert!(row_pitch(16, 300.0) * 16.0 <= 300.0 + 0.01);
	let p = planet(16);
	let b = built(&p, Device::Keyboard, None);
	assert!(texts(&b).iter().any(|s| s == "Mission 15"));
}

#[test]
fn empty_mission_list_has_no_count() {
	let p = planet(0);
	let t = texts(&built(&p, Device::Keyboard, None));
	assert!(!t.iter().any(|s| s == "0/0"));
}
