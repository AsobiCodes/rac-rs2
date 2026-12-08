//! Modern 2.0 vendor page tests (build 100, R2c): the 2.0 page keeps the 1.0 contract (rows, buy button, prompt, hints, hole).
use super::*;
use crate::modern_vendor::{Row, Shop};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::skin::{scoped, Skin};

fn row(name: &str, ammo: bool, price: u32, owned: u32, max: u32) -> Row {
	Row { slot: 0, ammo, name: name.into(), price, owned, max }
}

fn shop() -> Shop {
	Shop { rows: vec![row("Lancer", false, 1000, 0, 0), row("Lancer ammo", true, 10, 20, 100), row("Bomb Glove", false, 50000, 0, 0)], cur: 0, bolts: 5000, ..Shop::default() }
}

fn facts(s: &Shop, model: Option<f32>) -> Facts<'_> {
	Facts { shop: s, focus: None, scroll: 0, lang: 0, device: Device::Keyboard, glyphs: GlyphSet::PlayStation, model }
}

fn b2(f: &Facts) -> Built {
	scoped(Skin::V2, || build(f, &FontMeasure)).expect("page")
}

#[test]
fn v2_differs_from_v1_and_keeps_the_rows() {
	let s = shop();
	let f = facts(&s, None);
	let (v1, v2) = (scoped(Skin::V1, || build(&f, &FontMeasure)).unwrap(), b2(&f));
	assert_ne!(v1.prims, v2.prims);
	assert_eq!(v2.rows.len(), 3);
	assert_eq!(v2.rows.len(), v1.rows.len());
	assert_eq!(v2.rows[0].1, v1.rows[0].1, "same row rects");
	assert_eq!(v2.all_row, v1.all_row);
	assert_eq!(v2.hit(v2.rows[1].1.cx(), v2.rows[1].1.cy()), Hit::Row(1));
	assert!(v2.hit(v2.all_row.unwrap().cx(), v2.all_row.unwrap().cy()) == Hit::AllRow);
}

#[test]
fn v2_buy_button_and_unaffordable() {
	let mut s = shop();
	let b = b2(&facts(&s, None));
	let buy = b.buy.expect("buy");
	assert_eq!(b.hit(buy.cx(), buy.cy()), Hit::Buy);
	s.cur = 2;
	assert!(b2(&facts(&s, None)).buy.is_none());
	assert_eq!(b.hints.len(), 2);
}

#[test]
fn v2_prompt_and_hole() {
	let mut s = shop();
	s.cur = 1;
	s.stage = 1;
	s.qty = 3;
	let b = b2(&facts(&s, None));
	assert!(b.prompt && b.confirm.is_some() && b.cancel.is_some() && b.less.is_some() && b.more.is_some());
	assert_eq!(b.hit(b.confirm.unwrap().cx(), b.confirm.unwrap().cy()), Hit::Confirm);
	s.stage = 0;
	let h = b2(&facts(&s, Some(16.0 / 9.0)));
	let hole = h.hole.expect("hole");
	assert!(hole.w > 0.0 && DETAIL.contains(hole.cx(), hole.cy()));
}

#[test]
fn v2_buy_all_card() {
	let mut s = shop();
	s.all_focus = true;
	let b = b2(&facts(&s, Some(1.78)));
	assert!(b.buyall && b.hole.is_none());
	assert!(b.buy.is_some());
}
