//! [PC] "Modern 2.0" skin of R&C2's Items page (build 100, package R2a): the same `Built` contract as `modern_items_page::build`
//! (Modern 1.0 untouched; `build` branches once on `skin::v2()`): a section line, the Head / Armor plates on top, the 4 x 2 item
//! plates, the 2 x 2 collectible cards, and the side panel with the art box (retail preview hole), the name in gold, the game's
//! description and the counter lines. Child module of `modern_items_page`; shares `modern_grid_page::grid2`'s helpers.
use super::*;
use crate::modern_grid_page::grid2::{self, base, pic, COL_W, COL_X};
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::{col, grid};
use rac_engine::ui::skin;

const KK: f32 = 0.78;

/// (group, cell, rect, is_plate) for every cell of the page.
fn plan(f: &Facts) -> Vec<((usize, usize), Rect, bool)> {
	let a = grid::GRID_AREA;
	let top = grid::SECTION_Y + 24.0;
	let p = if skin::cards() { grid::Pitch { w: 136.0, h: 56.0, step_x: 144.0, step_y: 63.0, odd: 0.0 } } else { grid::HEX_PITCH.scaled(KK) };
	let mut out = Vec::new();
	// Head, Armor (group 0) and the third top slot (group 1 cell 0): one row of three.
	let row0 = grid::cells_with(3, 1, (a.x + 20.0, top), p, 3);
	out.extend([((0, 0), row0[0], true), ((0, 1), row0[1], true), ((1, 0), row0[2], true)]);
	let n2 = f.groups.get(2).map_or(0, |g| g.len());
	let y2 = top + p.step_y + 14.0;
	for (k_, r) in grid::cells_with(4, 2, (a.x + 20.0, y2), p, n2).into_iter().enumerate() {
		out.push(((2, k_), r, true));
	}
	let y3 = y2 + 2.0 * p.step_y + 12.0;
	let (cw, ch) = ((a.w - 8.0) / 2.0, 52.0);
	for k_ in 0..4 {
		out.push(((3, k_), Rect::new(a.x + (k_ % 2) as f32 * (cw + 8.0), y3 + (k_ / 2) as f32 * (ch + 8.0), cw, ch), false));
	}
	out
}

fn plate_cell(out: &mut Vec<Prim>, r: Rect, c: &ICell, selected: bool) {
	base(out, r, c.owned, selected);
	if c.owned {
		let d = if skin::cards() { r.h * 0.6 } else { r.w * 0.46 };
		pic(out, c.icon, Rect::new(r.cx() - d / 2.0, r.cy() - d / 2.0, d, d), if selected { col::GOLD_LIGHT } else { col::CYAN });
	}
}

fn collect_cell(out: &mut Vec<Prim>, r: Rect, c: &ICell, selected: bool) {
	k::boxed(out, r, if selected { k::Look::Selected } else if c.owned { k::Look::Owned } else { k::Look::Empty });
	if !c.owned {
		return;
	}
	let ink = if selected { col::GOLD_LIGHT } else { col::CYAN };
	let bx = Rect::new(r.x + 10.0, r.cy() - 17.0, 34.0, 34.0);
	match crate::modern_grid_icons::collect_icon(c.item as usize) {
		Some(i) => out.push(Prim::Image { rect: bx, id: i.0, radius: 0.0, tint: ink }),
		None => fill(out, bx, 17.0, ink.tint(0.16), Some((1.5, ink.tint(0.55)))),
	}
	let tx = r.x + 54.0;
	k::text(out, tx, r.y + 17.0, FontRole::Medium, 13.0, if selected { col::GOLD } else { col::BODY }, Align::Left, r.w - 60.0, 0.0, &c.name);
	let line = c.lines.iter().map(|(l, v)| format!("{l} {v}")).collect::<Vec<_>>().join("   ");
	k::text(out, tx, r.y + 36.0, FontRole::Regular, 11.0, ink, Align::Left, r.w - 60.0, 0.0, &line);
}

fn detail(out: &mut Vec<Prim>, m: &dyn TextMeasure, c: &ICell) {
	let ny = grid2::ART.bottom() + 30.0;
	k::text(out, COL_X, ny, FontRole::Condensed, 28.0, if c.owned { col::GOLD } else { col::LABEL }, Align::Left, COL_W, 0.02, if c.owned { &c.name } else { "?" });
	if !c.owned {
		return;
	}
	let mut y = ny + 28.0;
	for line in wrap(m, FontRole::Regular, 14.0, &c.desc, COL_W).iter().take(6) {
		k::text(out, COL_X, y, FontRole::Regular, 14.0, col::BODY, Align::Left, COL_W, 0.0, line);
		y += 21.0;
	}
	let n = c.lines.len() as f32;
	let mut ly = (grid::SIDE_PANEL.bottom() - 60.0) - 22.0 * (n - 1.0).max(0.0);
	for (label, value) in &c.lines {
		k::text(out, COL_X, ly, FontRole::Regular, 14.0, col::LABEL, Align::Left, COL_W, 0.0, label);
		k::text(out, COL_X + COL_W, ly, FontRole::SemiBold, 15.0, col::GOLD, Align::Right, 0.0, 0.0, value);
		ly += 22.0;
	}
}

/// The page body, Modern 2.0.
pub(super) fn build(f: &Facts, m: &dyn TextMeasure, aspect: f32, _lang: usize) -> Built {
	let mut out = Vec::new();
	let title = f.tabs.get(TAB).cloned().unwrap_or_default().to_uppercase();
	let places = plan(f);
	let (mut owned, mut total) = (0usize, 0usize);
	for (at, _, _) in &places {
		if let Some(c) = f.cell(at.0, at.1) {
			total += 1;
			owned += c.owned as usize;
		}
	}
	k::section(&mut out, grid::GRID_AREA.x, grid::SECTION_Y, grid::GRID_AREA.w, &title, &format!("{owned} / {total}"));
	let (mut hits, mut hex, mut sel) = (Vec::new(), Vec::new(), None);
	for (at, r, plate) in &places {
		let Some(c) = f.cell(at.0, at.1) else { continue };
		if *at == f.sel {
			sel = Some((*at, *r, *plate, c));
		} else if *plate {
			plate_cell(&mut out, *r, c, false);
		} else {
			collect_cell(&mut out, *r, c, false);
		}
		if c.owned {
			hits.push((*at, *r));
			if *plate && !skin::cards() {
				hex.push(*at);
			}
		}
	}
	if let Some((_, r, plate, c)) = sel {
		if plate { plate_cell(&mut out, r, c, true) } else { collect_cell(&mut out, r, c, true) }
	}
	let hole = grid2::hole_in_art(HERO[2], HERO[3], aspect);
	grid2::panel(&mut out, hole);
	if let Some(c) = f.cell(f.sel.0, f.sel.1) {
		detail(&mut out, m, c);
	}
	Built { prims: out, cells: hits, button: None, hole, uv: uv_of(HERO), hex }
}
