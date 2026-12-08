//! Tests of the Modern 2.0 Map page builder [b102 M4].
use super::*;
use crate::modern_area::Words;
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::skin::{scoped, Skin};

pub fn area(level: u32) -> Area {
	Area { kind: Kind::Map, level, planet: "Notak".into(), loc: "Space Station".into(), rows: vec![], cur: None, desc: String::new(), done_desc: false, words: Words::default() }
}

fn built(a: &Area, win: Rect) -> Built {
	let keys = Keys::sample();
	let f = Facts { area: a, device: Device::Keyboard, glyphs: GlyphSet::from_index(0), keys: &keys, aspect: Some(16.0 / 9.0) };
	k::scoped_window(win, || scoped(Skin::V2, || build(&f, &FontMeasure)))
}

#[test]
fn minus_covers_outer_minus_holes() {
	let outer = Rect::new(0.0, 0.0, 100.0, 80.0);
	let holes = [Rect::new(10.0, 10.0, 30.0, 20.0), Rect::new(60.0, 20.0, 20.0, 40.0)];
	let area: f32 = minus(outer, &holes).iter().map(|r| r.w * r.h).sum();
	assert!((area - (8000.0 - 600.0 - 800.0)).abs() < 0.01);
	for p in minus(outer, &holes) {
		assert!(holes.iter().all(|h| !p.overlaps(h)));
	}
}

#[test]
fn windows_keep_holes_inside_the_design_and_text_above_the_footer() {
	for win in [Rect::new(0.0, 0.0, 1280.0, 720.0), Rect::new(-160.0, 0.0, 1600.0, 720.0), Rect::new(0.0, -40.0, 1280.0, 800.0)] {
		let b = built(&area(5), win);
		assert_eq!(b.holes.len(), 2);
		for h in &b.holes {
			assert!(h.rect.x >= 0.0 && h.rect.right() <= 1280.0 && h.rect.y >= 0.0 && h.rect.bottom() <= k::grid::HINT_Y, "{:?}", h.rect);
		}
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
fn slim_has_one_hole_and_the_no_map_text() {
	let b = built(&area(24), Rect::new(0.0, 0.0, 1280.0, 720.0));
	assert_eq!(b.holes.len(), 1);
	let want = upper(&Words::default().no_map);
	assert!(b.prims.iter().any(|p| matches!(p, Prim::Text(t) if t.text == want)));
}

#[test]
fn hole_keeps_the_pictures_aspect() {
	let a = area(5);
	let keys = Keys::sample();
	let f = Facts { area: &a, device: Device::Keyboard, glyphs: GlyphSet::from_index(0), keys: &keys, aspect: Some(21.0 / 9.0) };
	let h = f.hole_in(Rect::new(0.0, 0.0, 500.0, 500.0), MAP_SRC);
	let want = MAP_SRC[2] * 21.0 / 9.0 / MAP_SRC[3];
	assert!((h.rect.w / h.rect.h - want).abs() < 0.01);
}
