//! [PC] "Modern 2.0" skin of R&C2's vendor page (build 100, package R2c): the same `Facts` -> `Built` contract and the same hit rects
//! as `modern_vendor_page.rs` (Modern 1.0 stays untouched; `build` branches once on `skin::v2()`), drawn with the Arsenal Mastery
//! 2016 kit (`rac_engine::ui::kit::skin2`): navy scrim + steel frame, header bar with the bolts, chamfer rows (gold selection),
//! a 9-slice side panel for the item card, keycap buttons, a hints footer. Module of `modern_vendor_page` (`#[path]`).
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use crate::modern_grid_page::grid2::lead as ld;

const CARD_X: f32 = 36.0;
const MODEL2: Rect = Rect::new(DETAIL.x + CARD_X, DETAIL.y + 112.0, DETAIL.w - 2.0 * CARD_X, 290.0);
const CLEAR: Rgba = Rgba::rgba(0, 0, 0, 0.0);

/// `f` drawn in `outer` minus `hole` (four clipped strips), or plain when there is no hole: the model crop lies under the UI.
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

fn header2(out: &mut Vec<Prim>, f: &Facts, m: &dyn TextMeasure) {
	let bar = Rect::new(48.0, 24.0, 1184.0, 68.0);
	k::header(out, bar);
	k::text(out, bar.x + 40.0, bar.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, 700.0, 0.04, &upper(word(&TITLE, f.lang)));
	let n = commas(f.shop.bolts);
	k::text(out, bar.right() - 84.0, bar.cy(), FontRole::Condensed, 26.0, col::TEXT, Align::Right, 160.0, 0.0, &n);
	let nw = m.width(FontRole::Condensed, 26.0, &n).min(160.0);
	k::bolt_icon(out, bar.right() - 84.0 - nw - 20.0, bar.cy(), 26.0);
}

fn chip2(f: &Facts, r: &Row) -> (&'static str, Rgba) {
	let bolts = f.shop.bolts;
	if r.ammo {
		if r.full() {
			(word(&FULL, f.lang), col::LABEL)
		} else if !r.can_buy(bolts) {
			(word(&NEED_BOLTS, f.lang), RED)
		} else {
			(word(&OWNED, f.lang), col::CYAN)
		}
	} else if r.can_buy(bolts) {
		(word(&NEW, f.lang), col::GOLD)
	} else {
		(word(&NEED_BOLTS, f.lang), RED)
	}
}

/// One list row's box: gold when selected, cyan edge when owned, dimmed when not affordable.
fn row_look(out: &mut Vec<Prim>, rect: Rect, sel: bool, owned: bool, dim: bool) {
	if sel || dim || !owned {
		return k::row_box(out, rect, k::CUT_ROW, sel, dim);
	}
	k::chamfer(out, rect, k::CUT_ROW, col::ROW_TOP, col::ROW_BOTTOM, Some((k::LINE, col::CYAN.tint(0.55))), None);
}

fn all_row2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) -> f32 {
	let s = f.shop;
	if !crate::modern_vendor_buyall::enabled() {
		return LIST.y + 12.0; // [b127 P3] "Refill all ammo" Off: no row, the stock starts at the top (retail's list)
	}
	let out = &mut b.prims;
	let rect = Rect::new(LIST.x + 12.0, LIST.y + 12.0, LIST.w - 24.0, ROW_H);
	let fill_up = crate::modern_vendor_buyall::refill(s);
	let ready = !s.prompt() && !fill_up.rows.is_empty();
	row_look(out, rect, b.buyall, ready, !ready && !b.buyall);
	let (name_c, _) = k::row_colours(b.buyall, !ready && !b.buyall);
	let ink = if ready { col::CYAN } else { col::LABEL };
	let c = Rect::new(rect.x + 18.0, rect.cy() - 20.0, 40.0, 40.0);
	out.push(Prim::RRect { rect: Rect::new(c.cx() - 9.0, c.cy() - 1.5, 18.0, 3.0), radius: 1.5, fill: ink, border: None });
	out.push(Prim::RRect { rect: Rect::new(c.cx() - 1.5, c.cy() - 9.0, 3.0, 18.0), radius: 1.5, fill: ink, border: None });
	let hungry = s.rows.iter().any(|r| r.ammo && !r.full());
	let sub = match (hungry, fill_up.rounds) {
		(false, _) => word(&AMMO_FULL, f.lang).to_string(),
		(true, 0) => word(&NOT_ENOUGH, f.lang).to_string(),
		_ => buyall_sub(f.lang, fill_up.rounds, fill_up.cost),
	};
	let lw = if ready { lead2(out, f, Symbol::Square, rect.right() - 16.0 - 24.0, rect.cy(), m) } else { 0.0 };
	let max_w = rect.right() - 16.0 - lw - 12.0 - (rect.x + 70.0);
	k::text(out, rect.x + 70.0, rect.y + 20.0, FontRole::SemiBold, 18.0, name_c, Align::Left, max_w, 0.0, word(&BUY_ALL, f.lang));
	k::text(out, rect.x + 70.0, rect.y + 41.0, FontRole::Regular, 14.0, if b.buyall { col::GOLD_DIM } else { col::BODY }, Align::Left, max_w, 0.0, &sub);
	let line = rect.bottom() + 6.0;
	k::fade_line(out, rect.x + 8.0, rect.right() - 8.0, line);
	b.all_row = (!s.prompt() && !s.buying).then_some(rect);
	line + 7.0
}

fn list2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	k::section_m(&mut b.prims, m, LIST.x, LIST.y - 4.0, LIST.w, word(&HEADER, f.lang), &format!("{}", f.shop.rows.len()));
	let top = all_row2(b, f, m);
	let n = f.shop.rows.len();
	b.first = if b.buyall { 0 } else { first_row(f.scroll, b.sel, n) };
	let out = &mut b.prims;
	for (kk, i) in (b.first..n.min(b.first + VISIBLE)).enumerate() {
		let r = &f.shop.rows[i];
		let rect = Rect::new(LIST.x + 12.0, top + kk as f32 * (ROW_H + ROW_GAP), LIST.w - 24.0, ROW_H);
		let on = !b.buyall && i == b.sel;
		let can = r.can_buy(f.shop.bolts);
		let owned = r.ammo && r.owned > 0;
		let dim = !on && !can && !r.full();
		row_look(out, rect, on, owned, dim);
		let (name_c, _) = k::row_colours(on, dim);
		let look = if on { k::Look::Selected } else if dim { k::Look::Dim } else if owned { k::Look::Owned } else { k::Look::Empty };
		k::plate(out, rect.x + 38.0, rect.cy(), 36.0, look);
		let (word, colour) = chip2(f, r);
		let cw = run_width(m, FontRole::SemiBold, 12.0, word, 0.0);
		k::text(out, rect.right() - 16.0, rect.cy(), FontRole::SemiBold, 12.0, colour, Align::Right, cw + 4.0, 0.1, word);
		let max_w = rect.right() - 16.0 - cw - 14.0 - (rect.x + 70.0);
		k::text(out, rect.x + 70.0, rect.y + 20.0, FontRole::SemiBold, 18.0, name_c, Align::Left, max_w, 0.0, &r.name);
		k::text(out, rect.x + 70.0, rect.y + 41.0, FontRole::Regular, 14.0, if on { col::GOLD_DIM } else { col::BODY }, Align::Left, max_w, 0.0, &sub_of(f, r));
		b.rows.push((i, rect));
	}
}

fn price_line2(out: &mut Vec<Prim>, btn: Rect, label: &str, price: &str, red: bool) {
	let y = btn.y - 12.0 - 18.0;
	k::text(out, btn.x, y, FontRole::Regular, 14.0, col::LABEL, Align::Left, 170.0, 0.0, label);
	k::text(out, btn.right(), y, FontRole::Condensed, 28.0, if red { RED } else { col::WHITE }, Align::Right, 130.0, 0.0, price);
}

fn button2(b: &mut Built, f: &Facts, m: &dyn TextMeasure, btn: Rect, say: &str, can: bool) {
	if can {
		ld::button(&mut b.prims, m, btn, true, f.device, f.glyphs, Symbol::Cross, say);
		b.buy = Some(btn);
	} else {
		k::button(&mut b.prims, btn, false, "", say);
	}
}

fn detail2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let hole = if b.buyall { None } else { f.model.filter(|a| *a > 0.0 && f.shop.rows.get(b.sel).is_some()).map(|a| crate::modern_grid_page::contain(MODEL2, MODEL_SRC[2] * a, MODEL_SRC[3] * 512.0 / crate::modern_grid_page::ov_rows())) };
	if let Some(h) = hole {
		b.hole = Some(h);
		b.uv = crate::modern_grid_page::uv_of(MODEL_SRC);
	}
	around(&mut b.prims, DETAIL, hole, |o| k::side_panel(o, DETAIL));
	if let Some(h) = hole {
		k::chamfer(&mut b.prims, h.inset(-2.0), k::CUT_ROW, CLEAR, CLEAR, Some((k::LINE, col::CYAN.tint(0.5))), None);
	}
	let (x, w) = (DETAIL.x + CARD_X, DETAIL.w - 2.0 * CARD_X);
	let btn = Rect::new(x, DETAIL.bottom() - 40.0 - 46.0, w, 46.0);
	if b.buyall {
		return all_detail2(b, f, m, x, w, btn);
	}
	let Some(r) = f.shop.rows.get(b.sel) else { return };
	let out = &mut b.prims;
	k::text(out, x, DETAIL.y + 46.0, FontRole::Condensed, 30.0, col::GOLD, Align::Left, w, 0.0, &upper(&r.name));
	k::text(out, x, DETAIL.y + 70.0, FontRole::Regular, 14.0, col::GOLD_DIM, Align::Left, w, 0.0, &sub_of(f, r));
	if r.ammo {
		let y = DETAIL.y + 96.0;
		k::text(out, x, y, FontRole::Regular, 13.0, col::LABEL, Align::Left, 56.0, 0.0, word(&AMMO, f.lang));
		let frac = if r.max == 0 { 0.0 } else { (r.owned as f32 / r.max as f32).clamp(0.0, 1.0) };
		k::bar(out, Rect::new(x + 60.0, y - 4.0, w - 60.0 - 72.0, 8.0), frac, false);
		k::text(out, x + w, y, FontRole::SemiBold, 15.0, col::TEXT, Align::Right, 68.0, 0.0, &format!("{} / {}", r.owned, r.max));
	}
	let can = r.can_buy(f.shop.bolts);
	let (label, price, red) = if r.ammo {
		let missing = r.max.saturating_sub(r.owned);
		if r.full() { (word(&AMMO_FULL, f.lang).to_string(), "\u{2014}".to_string(), false) } else { (fill(&FILL_UP, f.lang, &missing.to_string()), commas(missing * r.price), !can) }
	} else {
		(word(&PRICE, f.lang).to_string(), commas(r.price), !can)
	};
	price_line2(&mut b.prims, btn, &label, &price, red);
	let say = match (r.ammo, can, r.full()) {
		(true, _, true) => word(&AMMO_FULL, f.lang),
		(_, false, _) => word(&NOT_ENOUGH, f.lang),
		(true, _, _) => word(&BUY_AMMO, f.lang),
		_ => word(&BUY_WEAPON, f.lang),
	};
	button2(b, f, m, btn, say, can);
}

fn all_detail2(b: &mut Built, f: &Facts, m: &dyn TextMeasure, x: f32, w: f32, btn: Rect) {
	let s = f.shop;
	let title = word(&BUY_ALL, f.lang);
	let mut px = 30.0;
	while px > 22.0 && run_width(m, FontRole::Condensed, px, &upper(title), 0.0) > w {
		px -= 2.0;
	}
	k::text(&mut b.prims, x, DETAIL.y + 46.0, FontRole::Condensed, px, col::GOLD, Align::Left, w, 0.0, &upper(title));
	let fill_up = crate::modern_vendor_buyall::refill(s);
	let hungry = s.rows.iter().any(|r| r.ammo && !r.full());
	let lines: Vec<(String, Rgba)> = if !hungry {
		vec![(word(&AMMO_FULL, f.lang).to_string(), col::LABEL)]
	} else if fill_up.rows.is_empty() {
		vec![(word(&NOT_ENOUGH, f.lang).to_string(), RED)]
	} else {
		let names: Vec<&str> = fill_up.rows.iter().map(|&i| s.rows[i].name.as_str()).collect();
		all::refill_lines(m, f.lang, &names, w).into_iter().map(|t| (t, col::BODY)).collect()
	};
	for (kk, (t, colour)) in lines.iter().enumerate() {
		k::text(&mut b.prims, x, DETAIL.y + 80.0 + 22.0 * kk as f32, FontRole::Regular, 14.0, *colour, Align::Left, w, 0.0, t);
	}
	let (label, price) = if fill_up.rounds > 0 { (rounds_label(f.lang, fill_up.rounds), commas(fill_up.cost)) } else { (word(&TOTAL, f.lang).to_string(), "\u{2014}".to_string()) };
	price_line2(&mut b.prims, btn, &label, &price, false);
	let ready = !fill_up.rows.is_empty() && !s.buying;
	let say = if !fill_up.rows.is_empty() { &BUY_ALL } else if hungry { &NOT_ENOUGH } else { &AMMO_FULL };
	button2(b, f, m, btn, word(say, f.lang), ready);
}

fn hints2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let items = [(Symbol::Cross, word(&BUY, f.lang)), (Symbol::Triangle, word(if b.prompt { &CANCEL } else { &LEAVE }, f.lang))];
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

fn prompt2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let Some(r) = f.shop.rows.get(b.sel) else { return };
	let out = &mut b.prims;
	out.push(Prim::Backdrop { blur_px: BLUR_PEEK, scrim: col::DIALOG_SCRIM });
	let d = Rect::new(400.0, 200.0, 480.0, if r.ammo { 272.0 } else { 220.0 });
	k::side_panel(out, d);
	let (x, w) = (d.x + 40.0, d.w - 80.0);
	k::text(out, x, d.y + 54.0, FontRole::Condensed, 28.0, col::GOLD, Align::Left, w, 0.0, &upper(&fill(if r.ammo { &ASK_AMMO } else { &ASK_WEAPON }, f.lang, &r.name)));
	let mut y = d.y + 84.0;
	let qty = f.shop.qty.max(1);
	if r.ammo {
		k::text(out, x, y + 18.0, FontRole::Regular, 15.0, col::LABEL, Align::Left, 200.0, 0.0, word(&HOW_MANY, f.lang));
		let more = Rect::new(x + w - 36.0, y, 36.0, 36.0);
		let less = Rect::new(more.x - 110.0, y, 36.0, 36.0);
		for (rect, right) in [(less, false), (more, true)] {
			k::chamfer(out, rect, k::CUT_ROW, col::ROW_TOP, col::ROW_BOTTOM, Some((k::LINE, col::CYAN.tint(0.6))), None);
			out.push(Prim::Chevron { rect: Rect::new(rect.cx() - 7.0, rect.cy() - 7.0, 14.0, 14.0), right, colour: col::CYAN });
		}
		k::text(out, less.right() + 37.0, y + 18.0, FontRole::Condensed, 28.0, col::WHITE, Align::Center, 54.0, 0.0, &qty.to_string());
		(b.less, b.more) = (Some(less), Some(more));
		y += 52.0;
	}
	k::fade_line(out, x, x + w, y);
	let total = if r.ammo { qty.saturating_mul(r.price) } else { r.price };
	k::text(out, x, y + 24.0, FontRole::Regular, 15.0, col::LABEL, Align::Left, 120.0, 0.0, word(&TOTAL, f.lang));
	k::text(out, x + w, y + 24.0, FontRole::Condensed, 28.0, col::WHITE, Align::Right, w - 130.0, 0.0, &cost_line(f.lang, total));
	let by = d.bottom() - 40.0 - 44.0;
	let half = (w - 12.0) * 0.5;
	let (ok, no) = (Rect::new(x, by, half, 44.0), Rect::new(x + half + 12.0, by, half, 44.0));
	ld::button(out, m, ok, true, f.device, f.glyphs, Symbol::Cross, word(&BUY, f.lang));
	ld::button(out, m, no, false, f.device, f.glyphs, Symbol::Triangle, word(&CANCEL, f.lang));
	(b.confirm, b.cancel) = (Some(ok), Some(no));
}

/// The 2.0 page; same contract as `build` (the caller checked the list is not empty).
pub(super) fn build(f: &Facts, m: &dyn TextMeasure, sel: usize) -> Built {
	let s = f.shop;
	let mut b = Built { prompt: s.prompt(), sel, count: s.rows.len(), buyall: s.all_focus && !s.prompt() && crate::modern_vendor_buyall::enabled(), ..Built::default() };
	let hole = if b.buyall { None } else { f.model.filter(|a| *a > 0.0 && s.rows.get(sel).is_some()).map(|a| crate::modern_grid_page::contain(MODEL2, MODEL_SRC[2] * a, MODEL_SRC[3] * 512.0 / crate::modern_grid_page::ov_rows())) };
	around(&mut b.prims, k::PLANE, hole, k::scrim);
	k::frame_window(&mut b.prims);
	header2(&mut b.prims, f, m);
	list2(&mut b, f, m);
	detail2(&mut b, f, m);
	hints2(&mut b, f, m);
	if b.prompt {
		prompt2(&mut b, f, m);
	}
	b
}
