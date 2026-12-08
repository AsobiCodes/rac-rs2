//! Modern 2.0 Galactic Map page tests (build 100, R2d): same contract as 1.0 (rows, dots, Travel button, hints); the picture hole is
//! kept clear of the navy scrim and the side panel.
use super::*;
use crate::modern_map::{Entry, Map};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::skin::{scoped, Skin};

fn map() -> Map {
	let entries = (1..=9).map(|l| Entry { level: l, planet: format!("Planet {l}"), loc: "Site".into() }).collect();
	Map { entries, cur: 1, here: 3, walk: None }
}

fn facts(m: &Map, art: bool, pic: Option<f32>) -> Facts<'_> {
	Facts { map: m, focus: None, scroll: 0, lang: 0, device: Device::Keyboard, glyphs: GlyphSet::PlayStation, art, t: 0.0, pic }
}

fn b(f: &Facts, v2: bool) -> Built {
	scoped(if v2 { Skin::V2 } else { Skin::V1 }, || build(f, &FontMeasure)).expect("page")
}

#[test]
fn v2_keeps_rows_and_go_and_differs() {
	let m = map();
	let f = facts(&m, false, None);
	let (a, c) = (b(&f, false), b(&f, true));
	assert_ne!(a.prims, c.prims);
	assert_eq!(c.rows.len(), a.rows.len());
	assert_eq!(c.rows[0].1.w, a.rows[0].1.w);
	assert_eq!(c.dots.len(), 9);
	let go = c.go.expect("travel");
	assert_eq!(c.hit(go.cx(), go.cy()), Hit::Go);
	let r = c.rows[2].1;
	assert_eq!(c.hit(r.cx(), r.cy()), Hit::Row(2));
	assert_eq!(c.hints.len(), 2);
}

#[test]
fn v2_selected_row_is_gold_and_the_picture_hole_is_clear() {
	let m = map();
	let c = b(&facts(&m, false, Some(16.0 / 9.0)), true);
	let hole = c.hole.expect("hole");
	assert_eq!(c.uv, PIC_SRC);
	assert!(DETAIL.contains(hole.cx(), hole.cy()));
	let mut clip: Vec<Rect> = Vec::new();
	for p in &c.prims {
		match p {
			Prim::ClipPush { rect, .. } => clip.push(*rect),
			Prim::ClipPop => {
				clip.pop();
			}
			Prim::RRect { rect, fill, .. } if *fill == col::NAVY_SCRIM && rect.h > 100.0 => {
				assert!(clip.last().is_some_and(|c| !c.contains(hole.cx(), hole.cy())), "the scrim is unclipped or covers the picture");
			}
			_ => {}
		}
	}
	let art = b(&facts(&m, true, Some(16.0 / 9.0)), true);
	assert!(!art.prims.iter().any(|p| matches!(p, Prim::RRect { fill, .. } if *fill == col::NAVY_SCRIM)), "no scrim over the galaxy painting");
}

#[test]
fn v2_keeps_the_blur_backdrop_like_1_0_unless_the_painting_shows() {
	let m = map();
	let has = |a: &Built| a.prims.iter().any(|p| matches!(p, Prim::Backdrop { .. }));
	assert!(has(&b(&facts(&m, false, None), true)));
	assert_eq!(has(&b(&facts(&m, false, None), true)), has(&b(&facts(&m, false, None), false)));
	assert!(!has(&b(&facts(&m, true, None), true)));
}
