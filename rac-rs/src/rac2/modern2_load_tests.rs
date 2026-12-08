//! Modern 2.0 Save / Load page tests (build 100, R2d): the picture keeps its hole, the 2.0 navy scrim is cut for it.
use super::*;
use crate::modern_load::{Facts, Mode, Slot};
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::skin::{scoped, Skin};

fn slot() -> Slot {
	Slot { planet: "Planet Oozla".into(), site: "Megacorp Outlet".into(), bolts: "1".into(), time: "00:31".into(), date: "95/00/00".into() }
}

fn facts() -> Facts {
	Facts {
		mode: Mode::Load,
		title: false,
		cur: 0,
		caption: "Load Game".into(),
		slots: vec![Some(slot()), None],
		empty: "EMPTY".into(),
		no_save: None,
		rows: vec![],
		site: "Dobbo".into(),
		bolts: 5,
		ask: None,
		pic: true,
		fade: 0.0,
	}
}

#[test]
fn v2_picture_keeps_the_hole_of_1_0_and_has_a_cyan_edge() {
	let panel = Some(Rect::new(107.0, 195.0, 611.0, 200.0));
	let f = facts();
	let p1 = scoped(Skin::V1, || picture(&f, panel)).unwrap();
	let p2 = scoped(Skin::V2, || picture(&f, panel)).unwrap();
	assert_eq!(p1.0, p2.0, "same hole");
	assert_ne!(p1.1, p2.1);
	assert!(p2.1.iter().any(|p| matches!(p, Prim::Text(t) if t.colour == col::GOLD && t.text.contains("OOZLA"))));
}

#[test]
fn v2_scrim_is_cut_around_the_hole() {
	let hole = Rect::new(120.0, 400.0, 200.0, 100.0);
	let prims = vec![Prim::RRect { rect: Rect::new(-5000.0, -5000.0, 10000.0, 15000.0), radius: 0.0, fill: col::NAVY_SCRIM, border: None }];
	let pic = (hole, vec![]);
	let v2 = scoped(Skin::V2, || with_picture(prims.clone(), Some(&pic)));
	assert_eq!(v2.len(), 4, "four strips round the hole");
	for p in &v2 {
		let Prim::RRect { rect, .. } = p else { panic!() };
		assert!(rect.right() <= hole.x + 0.01 || rect.x >= hole.right() - 0.01 || rect.bottom() <= hole.y + 0.01 || rect.y >= hole.bottom() - 0.01, "hole stays clear");
	}
	let v1 = scoped(Skin::V1, || with_picture(prims, Some(&pic)));
	assert_eq!(v1.len(), 1, "1.0 does not know the navy scrim");
}

#[test]
fn v2_picture_ends_above_the_2_0_hint_row() {
	// [b102 C1] the 2.0 hint row sits at page2::HINT_Y (656), not 1.0's 688: the picture under the cards must end above it
	let panel = Rect::new(456.0, 116.0, 776.0, 420.0);
	let v2 = scoped(Skin::V2, || hole(panel));
	assert!(v2.bottom() <= rac_engine::ui::kit::page2::HINT_Y - 20.0 && v2.h > 50.0, "{v2:?}");
	let v1 = scoped(Skin::V1, || hole(panel));
	assert!(v1.h > v2.h, "1.0 keeps its taller picture above 688");
}
