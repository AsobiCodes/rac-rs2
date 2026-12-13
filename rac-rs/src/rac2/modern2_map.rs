//! [PC] "Modern 2.0" skin of R&C2's Galactic Map page (build 100, package R2d): the same `Facts` -> `Built` contract as
//! `modern_map_page.rs` (Modern 1.0 stays untouched; `build` branches once on `skin::v2()`), drawn with the Arsenal Mastery 2016 kit:
//! steel frame, header bar, chamfer rows with gold selection, the star chart in a navy box with cyan rings, the planet's card in a
//! 9-slice side panel with the retail planet picture shown through its hole, a primary Travel button, the hints footer.
//! Module of `modern_map_page` (`#[path]`).
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use crate::modern_grid_page::grid2::lead as ld;

const CARD_X: f32 = 36.0;
const CLEAR: Rgba = Rgba::rgba(0, 0, 0, 0.0);
/// Where the planet picture may show in the card (between the planet text and the Travel button).
const PIC2: Rect = Rect::new(DETAIL.x + CARD_X, DETAIL.y + 306.0, DETAIL.w - 2.0 * CARD_X, 112.0);

fn around(out: &mut Vec<Prim>, outer: Rect, hole: Option<Rect>, f: impl Fn(&mut Vec<Prim>)) {
	let Some(h) = hole else { return f(out) };
	let strips = [
		Rect::new(outer.x, outer.y, outer.w, h.y - outer.y),
		Rect::new(outer.x, h.bottom(), outer.w, outer.bottom() - h.bottom()),
		Rect::new(outer.x, h.y, h.x - outer.x, h.h),
		Rect::new(h.right(), h.y, outer.right() - h.right(), h.h),
	];
	for s in strips.into_iter().filter(|r| r.w > 0.0 && r.h > 0.0) {
		out.push(Prim::ClipPush { rect: s, radius: 0.0 });
		f(out);
		out.push(Prim::ClipPop);
	}
}

fn lead2(out: &mut Vec<Prim>, f: &Facts, sym: Symbol, x: f32, cy: f32, m: &dyn TextMeasure) -> f32 {
	if f.device == Device::Keyboard {
		let w = k::cap_w(m, &key_name(sym), k::KEYCAP_H);
		k::keycap(out, x, cy, &key_name(sym));
		w
	} else {
		out.push(Prim::Glyph { rect: Rect::new(x, cy - 11.0, 22.0, 22.0), kind: f.glyphs.glyph(rac_engine::ui::input::confirm_shown(sym)), colour: symbol_colour(rac_engine::ui::input::confirm_shown(sym)) });
		22.0
	}
}

fn header2(out: &mut Vec<Prim>, f: &Facts) {
	let bar = Rect::new(48.0, 24.0, 1184.0, 68.0);
	k::header(out, bar);
	k::text(out, bar.x + 40.0, bar.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, 500.0, 0.04, &upper(word(&HEADER, f.lang)));
	k::text(out, bar.right() - 40.0, bar.cy(), FontRole::Medium, 16.0, col::LABEL, Align::Right, 500.0, 0.06, &upper(word(&TITLE, f.lang)));
}

fn list2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let n = f.map.entries.len();
	k::section_m(&mut b.prims, m, LIST.x, LIST.y - 4.0, LIST.w, word(&TITLE, f.lang), &n.to_string());
	b.first = first_row(f.scroll, b.sel, n).min(n.saturating_sub(VISIBLE));
	let out = &mut b.prims;
	for (kk, i) in (b.first..n.min(b.first + VISIBLE)).enumerate() {
		let e = &f.map.entries[i];
		let rect = Rect::new(LIST.x + 12.0, LIST.y + 20.0 + kk as f32 * (ROW_H + ROW_GAP), LIST.w - 24.0, ROW_H);
		let on = i == b.sel;
		k::row_box(out, rect, k::CUT_ROW, on, false);
		let (name_c, _) = k::row_colours(on, false);
		let look = if on { k::Look::Selected } else if e.level == f.map.here { k::Look::Owned } else { k::Look::Empty };
		k::plate(out, rect.x + 38.0, rect.cy(), 36.0, look);
		let mut right = rect.right() - 16.0;
		if e.level == f.map.here {
			let say = upper(word(&HERE, f.lang));
			let w = run_width(m, FontRole::SemiBold, 12.0, &say, 0.1) + 4.0;
			k::text(out, right, rect.cy(), FontRole::SemiBold, 12.0, col::CYAN, Align::Right, w, 0.1, &say);
			right -= w + 12.0;
		}
		let max_w = right - (rect.x + 70.0);
		if e.loc.is_empty() {
			k::text(out, rect.x + 70.0, rect.cy(), FontRole::SemiBold, 18.0, name_c, Align::Left, max_w, 0.0, &e.planet);
		} else {
			k::text(out, rect.x + 70.0, rect.y + 20.0, FontRole::SemiBold, 18.0, name_c, Align::Left, max_w, 0.0, &e.planet);
			k::text(out, rect.x + 70.0, rect.y + 41.0, FontRole::Regular, 14.0, if on { col::GOLD_DIM } else { col::BODY }, Align::Left, max_w, 0.0, &e.loc);
		}
		b.rows.push((i, rect));
	}
}

fn chart2(b: &mut Built, f: &Facts) {
	let c = Rect::new(DETAIL.x + CARD_X, DETAIL.y + 34.0, DETAIL.w - 2.0 * CARD_X, 196.0);
	let out = &mut b.prims;
	k::chamfer(out, c, k::CUT_ROW, col::CARD_TOP, col::CARD_BOTTOM, Some((k::LINE, col::CYAN.tint(0.4))), None);
	for d in [264.0, 176.0, 84.0] {
		let d = d * c.h / 286.0;
		out.push(Prim::RRect { rect: Rect::new(c.cx() - d * 1.15, c.cy() - d * 0.5, d * 2.3, d), radius: d * 0.5, fill: CLEAR, border: Some(rac_engine::ui::prim::Border { width: 1.2, colour: col::CYAN.tint(0.22) }) });
	}
	let (sx, sy, _) = f.map.entries.get(b.sel).map_or((c.cx(), c.cy(), 0.0), |e| marker_pos(e.level, c));
	out.push(Prim::RRect { rect: Rect::new(c.x + 8.0, sy - 0.5, c.w - 16.0, 1.0), radius: 0.0, fill: col::GOLD.tint(0.30), border: None });
	out.push(Prim::RRect { rect: Rect::new(sx - 0.5, c.y + 8.0, 1.0, c.h - 16.0), radius: 0.0, fill: col::GOLD.tint(0.30), border: None });
	for (i, e) in f.map.entries.iter().enumerate() {
		let (px, py, size) = marker_pos(e.level, c);
		let r = (size * 0.42).clamp(5.0, 11.0);
		let (colour, on) = if i == b.sel { (col::GOLD, true) } else if e.level == f.map.here { (col::CYAN, false) } else { (col::BODY.tint(0.7), false) };
		if on {
			let kk = if f.art { 0.75 + 0.25 * crate::modern_map_art::pulse(f.t, 2.4, 0.0) } else { 1.0 };
			out.push(Prim::RRect { rect: Rect::new(px - r - 6.0, py - r - 6.0, 2.0 * r + 12.0, 2.0 * r + 12.0), radius: r + 6.0, fill: col::GOLD.tint(0.16 * kk), border: Some(rac_engine::ui::prim::Border { width: 1.5, colour: col::GOLD.tint(0.7 * kk) }) });
		}
		out.push(Prim::RRect { rect: Rect::new(px - r, py - r, 2.0 * r, 2.0 * r), radius: r, fill: colour, border: None });
		b.dots.push((i, Rect::new(px - r - 6.0, py - r - 6.0, 2.0 * r + 12.0, 2.0 * r + 12.0)));
	}
}

fn card2(b: &mut Built, f: &Facts, m: &dyn TextMeasure, e: &Entry) {
	let (x, w) = (DETAIL.x + CARD_X, DETAIL.w - 2.0 * CARD_X);
	let out = &mut b.prims;
	k::text(out, x, DETAIL.y + 258.0, FontRole::Condensed, 30.0, col::GOLD, Align::Left, w, 0.0, &upper(&e.planet));
	if !e.loc.is_empty() {
		k::text(out, x, DETAIL.y + 284.0, FontRole::Regular, 15.0, col::BODY, Align::Left, w, 0.0, &e.loc);
	}
	let btn = Rect::new(x, DETAIL.bottom() - 40.0 - 46.0, w, 46.0);
	let here = e.level == f.map.here;
	ld::button(out, m, btn, true, f.device, f.glyphs, Symbol::Cross, word(if here { &CLOSE_MAP } else { &TRAVEL }, f.lang));
	if here {
		k::text(out, x, btn.y - 14.0, FontRole::Regular, 14.0, col::CYAN, Align::Left, w, 0.0, word(&YOU_ARE_HERE, f.lang));
	}
	b.go = Some(btn);
}

fn hints2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let here = f.map.entries.get(b.sel).is_some_and(|e| e.level == f.map.here);
	let items = [(Symbol::Cross, word(if here { &CLOSE_MAP } else { &TRAVEL }, f.lang)), (Symbol::Triangle, word(&LEAVE, f.lang))];
	let lw = |sym| if f.device == Device::Keyboard { k::cap_w(m, &key_name(sym), k::KEYCAP_H) } else { 22.0 };
	let widths: Vec<f32> = items.iter().map(|(sym, s)| lw(*sym) + 8.0 + run_width(m, FontRole::Medium, k::HINT_PX, s, 0.0)).collect();
	let total = widths.iter().sum::<f32>() + k::HINT_GAP * (items.len() - 1) as f32;
	let mut x = 640.0 - total * 0.5;
	let cy = k::grid::HINT_Y_LOW; // [b102] under the 540-high side panel (656 sat on its bottom border)
	for ((sym, s), w) in items.iter().zip(&widths) {
		b.hints.push((*sym, Rect::new(x - 6.0, cy - 16.0, w + 12.0, 32.0)));
		let l = lead2(&mut b.prims, f, *sym, x, cy, m);
		k::text(&mut b.prims, x + l + 8.0, cy, FontRole::Medium, k::HINT_PX, col::LABEL, Align::Left, 0.0, 0.0, s);
		x += w + k::HINT_GAP;
	}
}

/// The 2.0 page; same contract as `build` (the caller checked the list is not empty).
pub(super) fn build(f: &Facts, m: &dyn TextMeasure, sel: usize) -> Built {
	let n = f.map.entries.len();
	let mut b = Built { sel, count: n, ..Built::default() };
	let hole = match f.pic {
		Some(a) if a > 0.0 => {
			let (w, h) = ((PIC_SRC[2] - PIC_SRC[0]) * 512.0, (PIC_SRC[3] - PIC_SRC[1]) * 448.0);
			Some(crate::modern_grid_page::contain(PIC2, w * a, h * 512.0 / 448.0))
		}
		_ => None,
	};
	if let Some(h) = hole {
		b.hole = Some(h);
		b.uv = PIC_SRC;
	}
	if !f.art {
		b.prims.push(Prim::Backdrop { blur_px: BLUR_PEEK, scrim: Rgba::rgba(0, 0, 0, 0.0) }); // the blur peek of 1.0; the navy scrim below tints it
		around(&mut b.prims, k::PLANE, hole, k::scrim); // with the painting under the page no scrim: it would grey the art
	}
	k::frame_window(&mut b.prims);
	header2(&mut b.prims, f);
	list2(&mut b, f, m);
	around(&mut b.prims, DETAIL, hole, |o| k::side_panel(o, DETAIL));
	if let Some(h) = hole {
		k::chamfer(&mut b.prims, h.inset(-2.0), k::CUT_ROW, CLEAR, CLEAR, Some((k::LINE, col::CYAN.tint(0.5))), None);
	}
	chart2(&mut b, f);
	card2(&mut b, f, m, &f.map.entries[sel]);
	hints2(&mut b, f, m);
	b
}
