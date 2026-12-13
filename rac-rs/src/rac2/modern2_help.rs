//! [PC] "Modern 2.0" skin of R&C2's Help page (build 100, package R2b): the same `Built` (rows, hole, uv) as `modern_help_page::build`
//! (Modern 1.0 untouched), drawn with the kit: a section line over chamfer rows (gold selection), the detail as a 9-slice side panel
//! with the picture hole kept clear (the panel is drawn in four clipped strips round it), name in gold, description in body colour.
//! Child module of `modern_help_page`.
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::{col, grid};

/// `f` drawn in `outer` minus `hole` (four clipped strips).
pub(super) fn around(out: &mut Vec<Prim>, outer: Rect, hole: Rect, f: impl Fn(&mut Vec<Prim>)) {
	let strips = [
		Rect::new(outer.x, outer.y, outer.w, hole.y - outer.y),
		Rect::new(outer.x, hole.bottom(), outer.w, outer.bottom() - hole.bottom()),
		Rect::new(outer.x, hole.y, hole.x - outer.x, hole.h),
		Rect::new(hole.right(), hole.y, outer.right() - hole.right(), hole.h),
	];
	for s in strips.into_iter().filter(|r| r.w > 0.0 && r.h > 0.0) {
		out.push(Prim::ClipPush { rect: s, radius: 0.0 });
		f(out);
		out.push(Prim::ClipPop);
	}
}

/// [b102 H4] The 2.0 body lies under the header bar like every other 2.0 page: the list in the kit's grid area, the detail in its
/// side panel (build 101 used the 1.0 panels at y 116, which cover the tab bar on a wide window).
const LIST: Rect = grid::GRID_AREA;
const DETAIL: Rect = grid::SIDE_PANEL;
const VIEW2: Rect = Rect::new(DETAIL.x + 40.0, DETAIL.y + 34.0, 100.0, 100.0);
const ROW2_H: f32 = 44.0;

pub(super) fn build(f: &Facts, m: &dyn TextMeasure, aspect: f32) -> Built {
	let mut out = Vec::new();
	let title = f.tabs.get(4).cloned().unwrap_or_default().to_uppercase();
	k::section_m(&mut out, m, LIST.x, grid::SECTION_Y, LIST.w, &title, "");
	let mut rows = Vec::new();
	for (i, label) in f.rows.iter().enumerate() {
		let r = Rect::new(LIST.x, grid::SECTION_Y + 18.0 + i as f32 * (ROW2_H + 4.0), LIST.w, ROW2_H);
		let sel = i == f.cur;
		k::row_box(&mut out, r, k::CUT_ROW, sel, false);
		let (lc, _) = k::row_colours(sel, false);
		k::text(&mut out, r.x + 24.0, r.cy(), FontRole::Medium, 17.0, lc, Align::Left, r.w - 48.0, 0.0, label);
		rows.push(r);
	}
	let src = icon_src(f.cur);
	let hole = contain(VIEW2, src[2] * aspect, src[3] * 512.0 / crate::modern_grid_page::ov_rows());
	around(&mut out, DETAIL, hole, |o| k::side_panel(o, DETAIL));
	k::boxed(&mut out, hole.inset(-4.0), k::Look::Empty);
	let x = VIEW2.right() + 20.0;
	let w = DETAIL.right() - 40.0 - x;
	k::text(&mut out, x, VIEW2.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, w, 0.0, f.rows.get(f.cur).map_or("", |s| s));
	if let Some(desc) = f.descs.get(f.cur).filter(|d| !d.is_empty()) {
		let dw = DETAIL.w - 80.0;
		k::fade_line(&mut out, VIEW2.x, VIEW2.x + dw, VIEW2.bottom() + 14.0);
		for (i, line) in rac_engine::ui::kit::text::wrap(m, FontRole::Regular, 15.0, desc, dw).iter().take(DESC_LINES).enumerate() {
			k::text(&mut out, VIEW2.x, VIEW2.bottom() + 36.0 + i as f32 * 22.0, FontRole::Regular, 15.0, col::BODY, Align::Left, dw, 0.0, line);
		}
	}
	Built { prims: out, rows, first: 0, gallery: false, hole, uv: uv_of(src) }
}
