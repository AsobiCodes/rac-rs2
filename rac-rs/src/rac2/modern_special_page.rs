//! Native lists for Special. The long lists follow the cursor and use absolute
//! row indices for hit tests, so scrolling never confirms a different item.
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::{col, grid};

pub(super) fn build(f: &Facts, m: &dyn TextMeasure, aspect: f32) -> Built {
	let v2 = rac_engine::ui::skin::v2();
	let mut out = Vec::new();
	use crate::modern_help::Kind as Guide;
	let ship = f.kind == Guide::Ship && f.ship.is_some();
	let gallery = ship || matches!(f.kind, Guide::Gallery | Guide::Monsterpedia) || f.kind.album();
	let detail_art = f.preview.is_some() && !gallery;
	let (list, detail, start, pitch) = if v2 {
		k::section_m(&mut out, m, grid::GRID_AREA.x, grid::SECTION_Y, grid::GRID_AREA.w, &f.caption.to_uppercase(), "");
		if !detail_art { k::side_panel(&mut out, grid::SIDE_PANEL); }
		(grid::GRID_AREA, grid::SIDE_PANEL, grid::SECTION_Y + 18.0, 44.0)
	} else {
		for panel in [GRID_PANEL, DETAIL_PANEL] {
			if (ship || f.preview.is_some()) && (panel == GRID_PANEL) == gallery { continue; }
			fill(&mut out, panel, 16.0, PANEL, Some((1.0, HAIRLINE)));
		}
		let list = GRID_PANEL.inset(PAD);
		text(&mut out, list.x, list.y + 10.0, FontRole::Condensed, 18.0, TEXT_SECTION, Align::Left, list.w, &f.caption);
		(list, DETAIL_PANEL, list.y + 34.0, (list.h - 34.0) / 9.0)
	};
	let mut result = Built::default();
	let mut rows = Vec::new();
	let inside = detail.inset(30.0);
	if ship || f.preview.is_some() {
		let area = if gallery {
			Rect::new(list.x, start, list.w, list.bottom() - start - 60.0)
		} else {
			Rect::new(inside.x, inside.y, inside.w, 132.0)
		};
		if let Some(src) = f.preview.filter(|_| !ship) {
			let src = src.map(|v| v as f32);
			result.hole = contain(area.inset(6.0), src[2] * aspect, src[3] * 512.0 / crate::modern_grid_page::ov_rows());
			result.uv = uv_of(src);
		} else {
			result.hole = area.inset(6.0);
		}
		result.gallery = gallery;
		if v2 {
			if detail_art { help2::around(&mut out, detail, result.hole, |o| k::side_panel(o, detail)); }
			k::boxed(&mut out, result.hole.inset(-4.0), k::Look::Empty);
		} else {
			let panel = if gallery { GRID_PANEL } else { DETAIL_PANEL };
			out.splice(0..0, holed_panel(panel, result.hole, 16.0, PANEL, Border { width: 1.0, colour: HAIRLINE }));
		}
	}
	if gallery {
		rows.resize(f.rows.len(), Rect::default());
		let neighbors = if f.kind.album() && rows.len() > 2 {
			[Some((f.cur + rows.len() - 1) % rows.len()), Some((f.cur + 1) % rows.len())]
		} else { [f.cur.checked_sub(1), Some(f.cur + 1)] };
		for (j, label) in f.nav.iter().enumerate() {
			let Some(i) = neighbors[j].filter(|&i| i < rows.len()) else { continue };
			let w = (list.w - 14.0) * 0.5;
			let r = Rect::new(list.x + j as f32 * (w + 14.0), list.bottom() - 46.0, w, 44.0);
			if v2 { k::row_box(&mut out, r, k::CUT_ROW, false, false); }
			else { fill(&mut out, r, 12.0, PANEL, Some((1.0, HAIRLINE))); }
			text(&mut out, r.cx(), r.cy(), FontRole::Medium, 17.0, WHITE, Align::Center, r.w - 16.0, label);
			rows[i] = r;
		}
	}
	let first = if gallery { 0 } else { f.cur.saturating_sub(4).min(f.rows.len().saturating_sub(9)) };
	for (j, label) in f.rows.iter().skip(first).take(if gallery { 0 } else { 9 }).enumerate() {
		let i = first + j;
		let r = Rect::new(list.x, start + j as f32 * pitch, list.w, pitch - 4.0);
		let sel = i == f.cur;
		let earned = f.earned.get(i) == Some(&true);
		let colour = if v2 {
			k::row_box(&mut out, r, k::CUT_ROW, sel, false);
			if earned && !sel { col::GOLD } else { k::row_colours(sel, false).0 }
		} else if sel {
			fill(&mut out, r, 12.0, ACCENT.tint(0.13), Some((1.5, ACCENT.tint(0.6))));
			WHITE
		} else if earned { ACCENT } else { TEXT_BODY };
		text(&mut out, r.x + 22.0, r.cy(), FontRole::Medium, 17.0, colour, Align::Left, r.w - 44.0, label);
		rows.push(r);
	}
	let inside = if detail_art { Rect::new(inside.x, inside.y + 144.0, inside.w, inside.h - 144.0) } else { inside };
	let title = f.rows.get(f.cur).map_or("", String::as_str);
	let ink = if v2 { col::GOLD } else { ACCENT };
	let body = if v2 { col::BODY } else { TEXT_BODY };
	let position = format!("{:02} / {:02}", f.cur + 1, f.rows.len());
	if !detail_art { text(&mut out, inside.x, inside.y + 12.0, FontRole::Medium, 16.0, body, Align::Left, inside.w, &position); }
	let mut y = inside.y + if detail_art { 10.0 } else { 51.0 };
	for line in rac_engine::ui::kit::text::wrap(m, FontRole::Condensed, 29.0, title, inside.w).iter().take(3) {
		text(&mut out, inside.x, y, FontRole::Condensed, 29.0, ink, Align::Left, inside.w, line);
		y += 34.0;
	}
	if v2 { k::fade_line(&mut out, inside.x, inside.right(), y); }
	y += 16.0;
	if let Some(desc) = f.descs.get(f.cur) {
		let bottom = inside.bottom() - if f.summary.is_empty() { 8.0 } else { 40.0 };
		for px in [17.0, 16.0, 15.0, 14.0, 13.0] {
			let lines: Vec<_> = desc.lines().flat_map(|s| rac_engine::ui::kit::text::wrap(m, FontRole::Regular, px, s, inside.w)).collect();
			if px > 13.0 && y + lines.len().saturating_sub(1) as f32 * (px + 4.0) > bottom { continue }
			for line in lines {
				if y > bottom { break }
				text(&mut out, inside.x, y, FontRole::Regular, px, body, Align::Left, inside.w, &line);
				y += px + 4.0;
			}
			break;
		}
	}
	if !f.summary.is_empty() {
		text(&mut out, inside.x, inside.bottom() - 12.0, FontRole::Medium, 17.0, ink, Align::Left, inside.w, &f.summary);
	}
	Built { prims: out, rows, first, ..result }
}

