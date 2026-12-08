use super::*;
use crate::modern_grid::Group;
use crate::modern_grid_page as page;
use rac_engine::ui::skin::{scoped, scoped_cards, Skin};

fn facts(page: Page, sel: (usize, usize)) -> Facts {
	let cell = |item| Cell { item, owned: item % 3 != 0, name: format!("n{item}"), ammo: Some((5, 10)), icon: 0xea61, ..Default::default() };
	let groups = if page == Page::Weapons {
		vec![Group { label: String::new(), cols: 4, cells: (1..=24).map(cell).collect() }]
	} else {
		vec![Group { label: "Hand".into(), cols: 3, cells: (1..=6).map(cell).collect() }, Group { label: "Back".into(), cols: 2, cells: (7..=8).map(cell).collect() }, Group { label: "Foot".into(), cols: 3, cells: (9..=11).map(cell).collect() }]
	};
	Facts { page, groups, sel, tabs: vec!["Weapons".into(), "Gadgets".into()], site: "Veldin".into(), bolts: 1, equip: "Equip".into(), no_ammo: String::new(), level: 6 }
}

fn build(page: Page, sel: (usize, usize)) -> Built {
	build_look(&facts(page, sel), &rac_engine::ui::font::FontMeasure, 4.0 / 3.0, &Look::default())
}

#[test]
fn honeycomb_cells_hit_by_hexagon_and_stay_in_the_area() {
	scoped(Skin::V2, || scoped_cards(false, || {
		let b = build(Page::Weapons, (0, 1));
		assert!(!b.cells.is_empty() && b.cells.len() == b.hex.len());
		for (_, r) in &b.cells {
			assert!(r.x >= 100.0 && r.right() <= 735.0 && r.y >= 190.0 && r.bottom() <= 645.0, "{r:?}");
		}
		let (at, r) = b.cells[0];
		assert_eq!(b.cell_at(r.cx(), r.cy()), Some(at));
		assert_eq!(b.cell_at(r.x + 1.0, r.y + 1.0), None, "a rect corner is outside the hexagon");
		assert!(grid::SIDE_PANEL.contains(b.hole.cx(), b.hole.cy()), "the preview hole lies in the side panel");
		assert!(b.button.is_some_and(|r| r.bottom() <= grid::SIDE_PANEL.bottom()));
	}));
}

#[test]
fn card_grid_hits_rects_and_selection_is_drawn_gold() {
	scoped(Skin::V2, || scoped_cards(true, || {
		let b = build(Page::Weapons, (0, 1));
		assert!(b.hex.is_empty());
		let (at, r) = b.cells[0];
		assert_eq!(b.cell_at(r.x + 1.0, r.y + 1.0), Some(at));
		let gold = b.prims.iter().any(|p| matches!(p, Prim::Text(t) if t.colour == col::GOLD && t.text == "n2"));
		assert!(gold, "the selected item's name is gold in the side panel");
	}));
}

#[test]
fn gadgets_group_cells_are_all_placed() {
	scoped(Skin::V2, || scoped_cards(false, || {
		let b = build(Page::Gadgets, (0, 1));
		let f = facts(Page::Gadgets, (0, 1));
		let owned = f.groups.iter().flat_map(|g| g.cells.iter()).filter(|c| c.owned).count();
		assert_eq!(b.cells.len(), owned);
	}));
}

/// FNV-1a of the Debug text of `prims` (stable: the prims hold only numbers, strings and enums).
fn fingerprint(prims: &[rac_engine::ui::prim::Prim]) -> u64 {
	format!("{prims:?}").bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// [b101 R2a] F7: the Modern 1.0 page really compares the 1.0 prims (build 100's test only checked `hex.is_empty()`): 1.0 ignores the
/// card / hex flag, starts with its own panel fill, and its whole prim list is pinned by a fingerprint taken from the build 100 code
/// (whose V1 path is byte-identical to build 99's, review E).
#[test]
fn modern1_build_is_unchanged_by_the_branch() {
	let (w, g) = scoped(Skin::V1, || (build(Page::Weapons, (0, 1)), build(Page::Gadgets, (0, 1))));
	assert!(w.hex.is_empty());
	assert!(page::VIEWPORT.contains(w.hole.cx(), w.hole.cy()));
	let cards = scoped(Skin::V1, || scoped_cards(true, || build(Page::Weapons, (0, 1))));
	assert_eq!(w.prims, cards.prims, "1.0 ignores the menugrid key");
	match &w.prims[0] {
		Prim::RRect { rect, radius, .. } => assert_eq!((*rect, *radius), (page::GRID_PANEL, 16.0), "1.0 starts with its own panel"),
		p => panic!("{p:?}"),
	}
	assert_eq!((fingerprint(&w.prims), fingerprint(&g.prims)), (0xfa2c_a610_7e26_448a, 0x90ae_dc59_db29_2a04));
}

#[test]
fn gadgets_scale_down_to_fit_the_area() {
	scoped(Skin::V2, || scoped_cards(false, || {
		let mut f = facts(Page::Gadgets, (0, 1));
		f.groups = (0..4).map(|i| Group { label: format!("G{i}"), cols: 2, cells: (1..=8).map(|n| Cell { item: n + 10 * i, owned: true, name: "x".into(), ..Default::default() }).collect() }).collect();
		let b = build_look(&f, &rac_engine::ui::font::FontMeasure, 4.0 / 3.0, &Look::default());
		assert!(b.cells.len() >= 30);
		for (_, r) in &b.cells {
			assert!(r.y >= 195.0 && r.bottom() <= 640.0, "{r:?}");
		}
		assert!(gadget_scale(16, 36.0, 399.0) < 0.78 && gadget_scale(3, 0.0, 399.0) == 0.78);
	}));
}
