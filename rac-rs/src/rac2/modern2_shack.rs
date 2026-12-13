//! [PC] "Modern 2.0" skin of R&C2's Ship Shack page (build 100, package R2d): the same `Facts` -> `Built` contract and the same hit rects
//! as `modern_shack_page.rs` (Modern 1.0 stays untouched; `build` branches once on `skin::v2()`). Drawn with the Arsenal Mastery 2016
//! kit (`rac_engine::ui::kit::skin2`): navy scrim with the ship window cut out (the retail ship picture shows through it), steel frame,
//! header bar with the Raritanium count, chamfer rows (gold selection), a 9-slice side panel for the part's card, keycap buttons and
//! the hints footer. Module of `modern_shack_page` (`#[path]`).
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use crate::modern_grid_page::grid2::lead as ld;

const CARD_X: f32 = 36.0;
const CLEAR: Rgba = Rgba::rgba(0, 0, 0, 0.0);

/// `f` drawn in `outer` minus `hole` (four clipped strips), or plain when there is no hole.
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

/// [b101 R2a] The lead of `sym` (the shared 2.0 helper: the rebound key's cap on a keyboard, the pad glyph on a pad), measured.
fn lead2(out: &mut Vec<Prim>, f: &Facts, sym: Symbol, x: f32, cy: f32, m: &dyn TextMeasure) -> f32 {
	let sym = if f.device == Device::Keyboard { sym } else { rac_engine::ui::input::confirm_shown(sym) }; // Japan: Circle confirms
	ld::draw(out, m, f.device, f.glyphs, sym, x, cy, k::KEYCAP_H, false)
}

fn header2(out: &mut Vec<Prim>, f: &Facts, m: &dyn TextMeasure) {
	let bar = Rect::new(48.0, 24.0, 1184.0, 68.0);
	k::header(out, bar);
	k::text(out, bar.x + 40.0, bar.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, 700.0, 0.04, &upper(word(&HEADER, f.lang)));
	let n = commas(f.shop.rar);
	k::text(out, bar.right() - 40.0, bar.cy(), FontRole::Condensed, 26.0, col::TEXT, Align::Right, 160.0, 0.0, &n);
	let nw = run_width(m, FontRole::Condensed, 26.0, &n, 0.0).min(160.0); // [b101 R2a] F4: the measured figure
	k::bolt_icon(out, bar.right() - 40.0 - nw - 20.0, bar.cy(), 26.0);
}

fn chip2(f: &Facts, e: &Entry) -> (&'static str, Rgba) {
	if !e.can_buy(f.shop.rar) {
		(word(&NEED, f.lang), RED)
	} else if e.wing() {
		(word(&SWAP, f.lang), col::CYAN)
	} else {
		(word(&NEW, f.lang), col::GOLD)
	}
}

/// [jp F4] Clear space between a row's name and its status word (was 8: a full-width Japanese name touched "Need Raritanium").
const NAME_CHIP_GAP: f32 = 16.0;
/// [jp F4] A one-line name may shrink to this before it goes over two lines (the renderer squeezes to 0.8, then cuts with "...").
const NAME_SQUEEZE: f32 = 0.9;
const NAME_PX: f32 = 18.0;
const NAME2_PX: f32 = 15.0;

/// [jp F4] A row's name: its lines (one or two), their size, their centres under the row's top, and the cost line's.
#[derive(Debug, PartialEq)]
pub(super) struct NameLay {
	pub(super) lines: Vec<String>,
	pub(super) px: f32,
	pub(super) ys: [f32; 2],
	pub(super) cost_dy: f32,
}

/// [jp F4] One 18-unit line while the name fits `room` squeezed to at most `NAME_SQUEEZE` (the old row exactly); else two 15-unit
/// lines (`two_lines_with`: spaces; Japanese between characters, a katakana word whole, the middle dot U+30FB kept at the line's
/// end) and the cost line 6 lower. A name that does not break stays one squeezed line.
pub(super) fn name_lay(name: &str, room: f32, m: &dyn TextMeasure) -> NameLay {
	let one = NameLay { lines: vec![name.to_string()], px: NAME_PX, ys: [20.0, 20.0], cost_dy: 41.0 };
	if run_width(m, FontRole::SemiBold, NAME_PX, name, 0.0) * NAME_SQUEEZE <= room {
		return one;
	}
	let lines = rac_engine::ui::kit::text::two_lines_with(name, room, |s| run_width(m, FontRole::SemiBold, NAME2_PX, s, 0.0));
	if lines.len() < 2 {
		return one;
	}
	NameLay { lines, px: NAME2_PX, ys: [12.0, 29.0], cost_dy: 47.0 }
}

fn list2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let n = f.shop.entries.len();
	k::section_m(&mut b.prims, m, LIST.x, LIST.y - 4.0, LIST.w, word(&TITLE, f.lang), &n.to_string());
	b.first = crate::modern_vendor_page::first_row(f.scroll, b.sel, n);
	let out = &mut b.prims;
	for (kk, i) in (b.first..n.min(b.first + VISIBLE)).enumerate() {
		let e = &f.shop.entries[i];
		let rect = Rect::new(LIST.x + 12.0, LIST.y + 20.0 + kk as f32 * (ROW_H + ROW_GAP), LIST.w - 24.0, ROW_H);
		let on = i == b.sel;
		let dim = !on && !e.can_buy(f.shop.rar);
		k::row_box(out, rect, k::CUT_ROW, on, dim);
		let (name_c, _) = k::row_colours(on, dim);
		let look = if on { k::Look::Selected } else if dim { k::Look::Dim } else { k::Look::Empty };
		k::plate(out, rect.x + 38.0, rect.cy(), 36.0, look);
		let (say, colour) = chip2(f, e);
		let cw = run_width(m, FontRole::SemiBold, 12.0, say, 0.1); // [b101 R2a] F5: with the drawn track
		k::text(out, rect.right() - 16.0, rect.y + 21.0, FontRole::SemiBold, 12.0, colour, Align::Right, cw + 4.0, 0.1, say);
		let room = rect.right() - 16.0 - (rect.x + 70.0) - cw - NAME_CHIP_GAP;
		let lay = name_lay(&e.name, room, m);
		for (l, dy) in lay.lines.iter().zip(lay.ys) {
			k::text(out, rect.x + 70.0, rect.y + dy, FontRole::SemiBold, lay.px, name_c, Align::Left, room, 0.0, l);
		}
		k::bolt_icon(out, rect.x + 70.0, rect.y + lay.cost_dy, 14.0);
		k::text(out, rect.x + 90.0, rect.y + lay.cost_dy, FontRole::Regular, 14.0, if on { col::GOLD_DIM } else { col::BODY }, Align::Left, 120.0, 0.0, &format!("{} {}", commas(e.cost), word_rar(f)));
		b.rows.push((i, rect));
	}
}

fn detail2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	k::side_panel(&mut b.prims, DETAIL);
	let Some(e) = f.shop.entries.get(b.sel) else { return };
	let (x, w) = (DETAIL.x + CARD_X, DETAIL.w - 2.0 * CARD_X);
	let btn = Rect::new(x, DETAIL.bottom() - 40.0 - 46.0, w, 46.0);
	let out = &mut b.prims;
	k::text(out, x, DETAIL.y + 54.0, FontRole::Condensed, 28.0, col::GOLD, Align::Left, w, 0.0, &upper(&e.name));
	k::text(out, x, DETAIL.y + 80.0, FontRole::Regular, 14.0, col::GOLD_DIM, Align::Left, w, 0.0, word(if e.wing() { &WING } else { &PART }, f.lang));
	k::fade_line(out, x, x + w, DETAIL.y + 98.0);
	let lines = wrap(&e.desc, w, |s| run_width(m, FontRole::Regular, 15.0, s, 0.0));
	let top = DETAIL.y + 124.0;
	let room = (((btn.y - 36.0 - 22.0) - top) / 22.0).max(0.0) as usize;
	for (i, l) in lines.iter().take(room).enumerate() {
		k::text(out, x, top + 22.0 * i as f32, FontRole::Regular, 15.0, col::BODY, Align::Left, w, 0.0, l);
	}
	let can = e.can_buy(f.shop.rar);
	let y = btn.y - 22.0;
	k::text(out, btn.x, y, FontRole::Regular, 14.0, col::LABEL, Align::Left, 120.0, 0.0, word(&PRICE, f.lang));
	k::text(out, btn.right(), y, FontRole::Condensed, 26.0, if can { col::WHITE } else { RED }, Align::Right, w - 120.0, 0.0, &format!("{} {}", commas(e.cost), word_rar(f)));
	if can {
		ld::button(out, m, btn, true, f.device, f.glyphs, Symbol::Cross, word(&BUY, f.lang));
		b.buy = Some(btn);
	} else {
		k::button(out, btn, false, "", word(&NOT_ENOUGH, f.lang));
	}
}

fn hints2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let items = [(Symbol::Cross, word(&BUY, f.lang)), (Symbol::Triangle, word(if b.prompt { &CANCEL } else { &LEAVE }, f.lang))];
	let lw = |sym| ld::width(m, f.device, sym, k::KEYCAP_H);
	let widths: Vec<f32> = items.iter().map(|(sym, s)| lw(*sym) + 8.0 + run_width(m, FontRole::Medium, k::HINT_PX, s, 0.0)).collect();
	let total = widths.iter().sum::<f32>() + k::HINT_GAP * (items.len() - 1) as f32;
	let mut x = 640.0 - total * 0.5;
	let cy = k::grid::HINT_Y_LOW; // [b102] between the side panel (ends 656) and the frame bar (was 688: on the bar, ledger R40)
	for ((sym, s), w) in items.iter().zip(&widths) {
		b.hints.push((*sym, Rect::new(x - 6.0, cy - 16.0, w + 12.0, 32.0)));
		let l = lead2(&mut b.prims, f, *sym, x, cy, m);
		k::text(&mut b.prims, x + l + 8.0, cy, FontRole::Medium, k::HINT_PX, col::LABEL, Align::Left, 0.0, 0.0, s);
		x += w + k::HINT_GAP;
	}
}

fn prompt2(b: &mut Built, f: &Facts, m: &dyn TextMeasure) {
	let Some(e) = f.shop.entries.get(b.sel) else { return };
	let out = &mut b.prims;
	let h = hole();
	// The ship preview keeps showing under the prompt (b56 Q3): the dim covers everything but its window.
	around(out, k::PLANE, Some(h), |o| o.push(Prim::RRect { rect: k::PLANE, radius: 0.0, fill: col::DIALOG_SCRIM, border: None }));
	let d = Rect::new(400.0, h.bottom() + 14.0, 480.0, 206.0);
	k::side_panel(out, d);
	let (x, w) = (d.x + 40.0, d.w - 80.0);
	k::text(out, x, d.y + 52.0, FontRole::Condensed, 26.0, col::GOLD, Align::Left, w, 0.0, &upper(&word(&ASK, f.lang).replace("{}", &e.name)));
	let y = d.y + 70.0;
	k::fade_line(out, x, x + w, y);
	k::text(out, x, y + 20.0, FontRole::Regular, 15.0, col::LABEL, Align::Left, 120.0, 0.0, word(&TOTAL, f.lang));
	k::text(out, x + w, y + 20.0, FontRole::Condensed, 24.0, col::WHITE, Align::Right, w - 130.0, 0.0, &format!("{} {}", commas(e.cost), word_rar(f)));
	let by = d.bottom() - 38.0 - 40.0;
	let half = (w - 12.0) * 0.5;
	let (ok, no) = (Rect::new(x, by, half, 40.0), Rect::new(x + half + 12.0, by, half, 40.0));
	ld::button(out, m, ok, true, f.device, f.glyphs, Symbol::Cross, word(&BUY, f.lang));
	ld::button(out, m, no, false, f.device, f.glyphs, Symbol::Triangle, word(&CANCEL, f.lang));
	(b.confirm, b.cancel) = (Some(ok), Some(no));
}

/// The 2.0 page; same contract as `build` (the caller checked the strip is not empty).
pub(super) fn build(f: &Facts, m: &dyn TextMeasure, sel: usize) -> Built {
	let s = f.shop;
	let mut b = Built { prompt: s.prompt(), sel, count: s.entries.len(), ..Built::default() };
	let h = hole();
	around(&mut b.prims, k::PLANE, Some(h), k::scrim);
	k::frame_window(&mut b.prims);
	k::chamfer(&mut b.prims, h.inset(-2.0), k::CUT_ROW, CLEAR, CLEAR, Some((k::LINE, col::CYAN.tint(0.5))), None);
	header2(&mut b.prims, f, m);
	list2(&mut b, f, m);
	detail2(&mut b, f, m);
	hints2(&mut b, f, m);
	if b.prompt {
		prompt2(&mut b, f, m);
	}
	b
}
