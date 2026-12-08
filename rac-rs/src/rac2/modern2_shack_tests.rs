//! Modern 2.0 Ship Shack page tests (build 100, R2d): same contract as 1.0 (rows, buy button, prompt, fixed ship window).
use super::*;
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::skin::{scoped, Skin};

fn shack(rar: u32, stage: u32, cur: usize) -> Shack {
	let entries = (0..4).map(|i| Entry { pick: Pick::Part(i), name: PART_NAMES[i].to_string(), cost: 10 + i as u32, desc: "A part for the ship that does things.".into() }).collect();
	Shack { entries, cur, stage, rar, walk: None }
}

fn b(s: &Shack, v2: bool) -> Built {
	let f = Facts { shop: s, focus: None, scroll: 0, lang: 0, device: Device::Keyboard, glyphs: GlyphSet::from_index(0) };
	scoped(if v2 { Skin::V2 } else { Skin::V1 }, || build(&f, &FontMeasure)).expect("page")
}

#[test]
fn v2_keeps_rows_and_buy() {
	let s = shack(30, 0, 1);
	let (a, c) = (b(&s, false), b(&s, true));
	assert_ne!(a.prims, c.prims);
	assert_eq!(c.rows.len(), 4);
	assert_eq!((c.rows[0].1.x, c.rows[0].1.w), (a.rows[0].1.x, a.rows[0].1.w));
	assert_eq!(c.sel, 1);
	let buy = c.buy.unwrap();
	assert_eq!(c.hit(buy.cx(), buy.cy()), Hit::Buy);
	assert!(b(&shack(1, 0, 0), true).buy.is_none(), "no buy without Raritanium");
}

#[test]
fn v2_prompt_buttons_and_the_ship_window() {
	let c = b(&shack(30, 2, 0), true);
	let (ok, no) = (c.confirm.unwrap(), c.cancel.unwrap());
	assert_eq!(c.hit(ok.cx(), ok.cy()), Hit::Confirm);
	assert_eq!(c.hit(no.cx(), no.cy()), Hit::Cancel);
	let h = hole();
	assert!(ok.bottom() < 720.0 && ok.y > h.bottom(), "the dialog stands below the ship window");
	let plain = b(&shack(30, 0, 0), true);
	assert!(plain.prims.iter().any(|p| matches!(p, Prim::ClipPush { .. })), "scrim is cut around the ship window");
}
