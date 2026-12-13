//! [PC] "Modern 2.0" skin of R&C2's Quick Select page (build 100, package R2b): the same `Built` (cells, ring slots, arrows, button)
//! and the same hit rects as `modern_qs_page::build_with` (Modern 1.0 untouched), drawn with the kit: a section line over chamfer
//! cells (gold selection with glow), the ring in a 9-slice side panel with hex plates for the eight slots (selected = gold ring),
//! the item name in gold, a keycap Equip button. Child module of `modern_qs_page`.
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::kit::skin2::grid;

/// [b101 R2a] (item 14) The side panel stands under the header bar like the other 2.0 pages' (`grid::SIDE_PANEL`); the ring, the
/// hand grid and the Equip button are laid out inside it (build 100 had the 1.0 panel from y 116, over the tab bar and the bolts).
const SIDE: Rect = grid::SIDE_PANEL;
const R2: f32 = 80.0;
const SLOT2: f32 = 44.0;
const RING_C: (f32, f32) = (SIDE.x + SIDE.w * 0.5, SIDE.y + 30.0 + R2 + SLOT2 * 0.66 + 7.0);
const ARROW2: f32 = 36.0;
const HAND_Y2: f32 = 462.0;
/// [jp F3] 46 (was 40: the 34-unit card was 3 units shorter than icon + name, the name sat on / past the card's bottom border).
/// Two rows end at 554, two units above `BUTTON2` (556); the gap to the button = the 6-unit gap between the cards.
const HAND_H2: f32 = 46.0;
/// [jp F3] Clear space between a card's border and its icon (top) / the name's ink (bottom).
const CELL_PAD: f32 = 3.0;
/// The name's band under the icon: a 2-unit gap and the 11-unit line centred 10 under the icon, its ink reaching 15.5 under it.
const NAME_GAP: f32 = 2.0;
const NAME_BAND: f32 = 13.0;
const NAME_INK: f32 = 15.5;

/// [jp F3] Icon size, icon top and the name's centre line for a card: the wanted circle, capped so icon + name fit inside `rect`
/// with `CELL_PAD` on both sides, the pair centred. The weapons' cards (circle = h + 6 - 38, at least 18, with h >= 59) never reach the cap: unchanged.
fn stack(rect: Rect, want: f32) -> (f32, f32, f32) {
	let band = NAME_GAP + NAME_BAND;
	// Centred on circle + band, the ink ends at h / 2 + circle / 2 + NAME_INK - band / 2: keep it CELL_PAD above the bottom.
	let circle = want.min(rect.h - 2.0 * (CELL_PAD + NAME_INK) + band).max(8.0);
	let top = rect.y + (rect.h - (circle + band)) * 0.5;
	(circle, top, top + circle + 10.0)
}
const BUTTON2: Rect = Rect::new(SIDE.x + 40.0, SIDE.y + SIDE.h - 84.0, SIDE.w - 80.0, 36.0);

fn slot_at(i: usize) -> (f32, f32) {
	let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
	(RING_C.0 + a.cos() * R2, RING_C.1 + a.sin() * R2)
}

fn cell(out: &mut Vec<Prim>, f: &Facts, c: &Cell, rect: Rect, selected: bool, circle: f32) {
	let look = if selected { k::Look::Selected } else if c.owned { k::Look::Owned } else { k::Look::Empty };
	k::boxed(out, rect, look);
	if !c.owned {
		return;
	}
	let (circle, top, name_y) = stack(rect, circle);
	pic(out, c.icon, Rect::new(rect.cx() - circle / 2.0, top, circle, circle), if selected { col::GOLD } else { col::CYAN });
	k::text(out, rect.cx(), name_y, FontRole::Medium, 11.0, if selected { col::GOLD } else { col::BODY }, Align::Center, rect.w - 6.0, 0.0, &c.name);
	if let Some((n, max)) = c.ammo {
		k::bar(out, Rect::new(rect.x + 12.0, rect.bottom() - 7.0, rect.w - 24.0, 3.0), n as f32 / max.max(1) as f32, true);
	}
	if f.in_ring(c.item) {
		k::equipped_dot(out, Rect::new(rect.right() - 25.0, rect.y - 3.0, 36.0, 36.0));
	}
}

/// [b113] The Weapons page's honeycomb scale (`modern2_grid::plan`, 4 columns).
const HEX_MAX: f32 = 0.88;

/// [b113] (user: "change the left weapons view to hexagons as well") The weapons' honeycomb: `WEAPON_COLS` columns (retail's cursor
/// grid) x `rows`, scaled to fit under the section line (at most the Weapons page's 0.88) and centred there.
fn honeycomb(rows: usize, n: usize) -> Vec<Rect> {
	let top = grid::SECTION_Y + 22.0;
	let a = Rect::new(grid::GRID_AREA.x, top, grid::GRID_AREA.w, grid::GRID_AREA.bottom() - top);
	let (w, h) = grid::span(WEAPON_COLS, rows, grid::HEX_PITCH);
	let p = grid::HEX_PITCH.scaled((a.w / w).min(a.h / h).min(HEX_MAX));
	grid::cells_with(WEAPON_COLS, rows, grid::centred(WEAPON_COLS, rows, p, a), p, n)
}

/// [b113] One weapon as a hex plate, drawn like the Weapons page's: the icon (gold when selected), the ammo bar inside the hexagon,
/// the gold dot when it is in the ring.
fn hex_cell(out: &mut Vec<Prim>, f: &Facts, c: &Cell, r: Rect, selected: bool) {
	let look = if selected { k::Look::Selected } else if c.owned { k::Look::Owned } else { k::Look::Empty };
	k::plate(out, r.cx(), r.cy(), r.w, look);
	if !c.owned {
		return;
	}
	let d = r.w * 0.46;
	let cy = r.cy() - r.h * 0.06;
	pic(out, c.icon, Rect::new(r.cx() - d / 2.0, cy - d / 2.0, d, d), if selected { col::GOLD_LIGHT } else { col::CYAN });
	if let Some((n, max)) = c.ammo {
		crate::modern_grid_page::grid2::hex_ammo_bar(out, r, n as f32 / max.max(1) as f32);
	}
	if f.in_ring(c.item) {
		k::equipped_dot(out, r);
	}
}

fn ring(out: &mut Vec<Prim>, f: &Facts) -> ([Rect; 8], Rect, Rect) {
	k::side_panel(out, SIDE);
	let mut slots = [Rect::new(0.0, 0.0, 0.0, 0.0); 8];
	for (i, hit) in slots.iter_mut().enumerate() {
		let (sx, sy) = slot_at(i);
		*hit = Rect::new(sx - SLOT2 / 2.0, sy - SLOT2 / 2.0, SLOT2, SLOT2);
		let item = f.ring.get(i).filter(|s| s.item != 0);
		let look = if i as u32 == f.ring_target() { k::Look::Selected } else if item.is_some() { k::Look::Owned } else { k::Look::Empty };
		k::plate(out, sx, sy, SLOT2 + 12.0, look);
		if let Some(s) = item {
			let d = SLOT2 * 0.62;
			pic(out, s.icon, Rect::new(sx - d / 2.0, sy - d / 2.0, d, d), col::TEXT);
			if let Some((n, max)) = ring_ammo(f, s.item) {
				k::bar(out, Rect::new(sx - SLOT2 * 0.35, hit.bottom() + 4.0, SLOT2 * 0.7, 3.0), n as f32 / max.max(1) as f32, true);
			}
		}
	}
	let y = RING_C.1 - ARROW2 / 2.0;
	let (prev, next) = (Rect::new(SIDE.x + 46.0, y, ARROW2, ARROW2), Rect::new(SIDE.right() - 46.0 - ARROW2, y, ARROW2, ARROW2));
	for (r, g) in [(prev, "<"), (next, ">")] {
		k::row_box(out, r, k::CUT_ROW, false, false);
		k::text(out, r.cx(), r.cy() + 1.0, FontRole::Condensed, 24.0, col::TEXT, Align::Center, 0.0, 0.0, g);
	}
	if let Some(c) = f.cell(f.sel.0, f.sel.1).filter(|c| c.owned) {
		let mw = 2.0 * (R2 - SLOT2 * 0.66) - 6.0;
		k::text(out, RING_C.0, RING_C.1 - 4.0, FontRole::Condensed, 20.0, col::GOLD, Align::Center, mw, 0.0, &c.name);
		if let Some((n, max)) = c.ammo {
			k::text(out, RING_C.0, RING_C.1 + 18.0, FontRole::SemiBold, 13.0, col::LABEL, Align::Center, 0.0, 0.0, &format!("{n} / {max}"));
		}
	}
	(slots, prev, next)
}

pub(super) fn build(f: &Facts, lang: usize, lead: Option<(&dyn rac_engine::ui::kit::TextMeasure, &crate::modern_pages::Look)>) -> Built {
	let mut out = Vec::new();
	let area = grid::GRID_AREA;
	let title = f.tabs.get(2).cloned().unwrap_or_default();
	k::section(&mut out, area.x, grid::SECTION_Y, area.w, &title, "");
	let mut cells = Vec::new();
	let mut hex = Vec::new();
	let rows = f.weapons.len().div_ceil(WEAPON_COLS).max(1);
	if rac_engine::ui::skin::cards() {
		let (cw, top) = (area.w / WEAPON_COLS as f32, grid::SECTION_Y + 26.0);
		let ch = CELL_H.min((area.bottom() - top) / rows as f32);
		for (i, c) in f.weapons.iter().enumerate().filter(|(_, c)| c.item != 0) {
			let r = Rect::new(area.x + (i % WEAPON_COLS) as f32 * cw, top + (i / WEAPON_COLS) as f32 * ch, cw, ch).inset(3.0);
			cell(&mut out, f, c, r, f.sel == (0, i), (ch - 38.0).clamp(18.0, 34.0));
			if c.owned {
				cells.push(((0, i), r));
			}
		}
	} else {
		let rects = honeycomb(rows, f.weapons.len());
		let mut chosen = None;
		for ((i, c), r) in f.weapons.iter().enumerate().zip(rects).filter(|((_, c), _)| c.item != 0) {
			if f.sel == (0, i) {
				chosen = Some((c, r));
			} else {
				hex_cell(&mut out, f, c, r, false);
			}
			if c.owned {
				cells.push(((0, i), r));
				hex.push((0, i));
			}
		}
		if let Some((c, r)) = chosen {
			hex_cell(&mut out, f, c, r, true); // last: the gold ring lies over its neighbours
		}
	}
	let (slots, prev, next) = ring(&mut out, f);
	let hin = SIDE.inset(40.0);
	k::text(&mut out, hin.x, HAND_Y2 - 12.0, FontRole::Condensed, 14.0, col::LABEL, Align::Left, 0.0, 0.1, &f.hand_label.to_uppercase());
	let hw = hin.w / HAND_COLS as f32;
	for (i, c) in f.hand.iter().enumerate().filter(|(_, c)| c.item != 0) {
		let r = Rect::new(hin.x + (i % HAND_COLS) as f32 * hw, HAND_Y2 + (i / HAND_COLS) as f32 * HAND_H2, hw, HAND_H2).inset(3.0);
		cell(&mut out, f, c, r, f.sel == (1, i), 22.0);
		if c.owned {
			cells.push(((1, i), r));
		}
	}
	let button = f.cell(f.sel.0, f.sel.1).is_some_and(|c| c.owned).then(|| {
		let word = equip_word(f, lang);
		match lead {
			Some((m, look)) => crate::modern_grid_page::grid2::lead::button(&mut out, m, BUTTON2, true, look.device, look.glyphs, rac_engine::ui::prim::Symbol::Cross, &word),
			None => crate::modern_grid_page::grid2::lead::button(&mut out, &k::EST, BUTTON2, true, rac_engine::ui::input::Device::Keyboard, rac_engine::ui::input::GlyphSet::PlayStation, rac_engine::ui::prim::Symbol::Cross, &word),
		}
		BUTTON2
	});
	Built { prims: out, cells, slots, prev, next, button, hex }
}
