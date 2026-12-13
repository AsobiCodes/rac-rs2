//! [b103 P2, ledger R49] R&C2's planet panel (after Cross on the Galactic Map) in Modern 2.0: a pure builder. `Facts` (the panel as
//! one field sees it) -> a draw list in the 1280x720 design space, the hole in which the retail spinning planet shows through (the
//! host crops it from the overlay, `host/screens_planet.rs`) and the hit rects of the three buttons (Exit = Triangle, Play Movie =
//! Circle, Blast Off = Cross: a click is one press of that button for the game). Reader: `modern_planet.rs`.
use crate::modern2_area_map::{Hole, BOTTOM, HEADER, TOP};
use crate::modern_grid_page::contain;
use crate::modern_planet::{Planet, CIRCLE_B, CROSS_B, TRIANGLE_B};
use rac_engine::ui::input::{Device, GlyphSet};
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::kit::text::upper;
use rac_engine::ui::kit::TextMeasure;
use rac_engine::ui::prim::{Align, Border, FontRole, Prim, Rect, Rgba, Symbol};

/// Crop of the retail spinning planet (fractions of the overlay quad's uv) [I: measured on the user's 2560x1440 screenshot of the
/// classic panel (globe x 345..890, y 368..690 + a small margin), assuming the overlay quad fills the window; not seen in a run].
pub const PLANET_SRC: [f32; 4] = [0.125, 0.240, 0.233, 0.256];
pub const SIDE: Rect = Rect::new(48.0, TOP, 360.0, BOTTOM - TOP);
pub const CARD: Rect = Rect::new(428.0, TOP, 804.0, BOTTOM - TOP);
const BTN_H: f32 = 44.0;
const BTN_GAP: f32 = 10.0;
const PLAT_H: f32 = 118.0;
const ROW_PITCH: f32 = 52.0;
const ROW_GAP: f32 = 8.0;

pub struct Facts<'a> {
	pub planet: &'a Planet,
	pub device: Device,
	pub glyphs: GlyphSet,
	/// On-screen width / height of the largest retail overlay quad (None: 16 / 9).
	pub aspect: Option<f32>,
}

#[derive(Default)]
pub struct Built {
	pub prims: Vec<Prim>,
	pub holes: Vec<Hole>,
	/// The buttons: rect (design space) and the game button a click presses.
	pub hits: Vec<(Rect, u16)>,
}

impl Built {
	/// The game button under the design point (None: no button).
	pub fn hit(&self, x: f32, y: f32) -> Option<u16> {
		self.hits.iter().find(|(r, _)| x >= r.x && x < r.right() && y >= r.y && y < r.bottom()).map(|h| h.1)
	}
}

/// The three buttons in retail's order (Exit, Play Movie, Blast Off): rects in `side`, symbol, word, game button.
pub fn buttons(side: Rect) -> [(Rect, Symbol, u16); 3] {
	let y0 = side.bottom() - 24.0 - 3.0 * BTN_H - 2.0 * BTN_GAP;
	let r = |i: f32| Rect::new(side.x + 24.0, y0 + i * (BTN_H + BTN_GAP), side.w - 48.0, BTN_H);
	[(r(0.0), Symbol::Triangle, TRIANGLE_B), (r(1.0), Symbol::Circle, CIRCLE_B), (r(2.0), Symbol::Cross, CROSS_B)]
}

/// Row height and pitch for `n` missions in `h` design units (rows shrink when many).
pub fn row_pitch(n: usize, h: f32) -> f32 {
	if n == 0 { ROW_PITCH } else { ROW_PITCH.min(h / n as f32) }
}

fn transparent() -> Rgba {
	Rgba::rgba(0, 0, 0, 0.0)
}

pub fn build(f: &Facts, m: &dyn TextMeasure) -> Built {
	let p = f.planet;
	let mut b = Built::default();
	let ra = f.aspect.filter(|a| *a > 0.1).unwrap_or(16.0 / 9.0);
	let slot = Rect::new(SIDE.x + 30.0, SIDE.y + 24.0, SIDE.w - 60.0, 200.0);
	let globe = Hole { rect: contain(slot, PLANET_SRC[2] * ra, PLANET_SRC[3]), src: PLANET_SRC };
	b.holes.push(globe);
	let rects = [globe.rect];
	let out = &mut b.prims;
	crate::modern2_area_map::around_all(out, k::PLANE, &rects, k::scrim);
	k::frame_window(out);
	// Header: the title left (as retail's left box), the area right.
	k::header(out, HEADER);
	k::text(out, HEADER.x + 40.0, HEADER.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, 640.0, 0.04, &upper(&p.title));
	if !p.loc.is_empty() {
		k::text(out, HEADER.right() - 40.0, HEADER.cy(), FontRole::Medium, 18.0, col::LABEL, Align::Right, 420.0, 0.0, &p.loc);
	}
	side(out, m, f, globe.rect, &mut b.hits);
	card(out, m, p);
	b
}

/// Left: the planet in its hole, the name + area, the three buttons.
fn side(out: &mut Vec<Prim>, m: &dyn TextMeasure, f: &Facts, globe: Rect, hits: &mut Vec<(Rect, u16)>) {
	let p = f.planet;
	crate::modern2_area_map::around_all(out, SIDE, &[globe], |o| k::side_panel(o, SIDE));
	k::chamfer(out, globe.inset(-2.0), 0.0, transparent(), transparent(), Some((1.0, col::CYAN.tint(0.5))), None);
	let (x, w) = (SIDE.x + 30.0, SIDE.w - 60.0);
	let ny = SIDE.y + 24.0 + 200.0 + 34.0;
	k::text(out, x, ny, FontRole::Condensed, 28.0, col::GOLD, Align::Left, w, 0.0, &upper(&p.name));
	if !p.loc.is_empty() {
		k::text(out, x, ny + 28.0, FontRole::Medium, 16.0, col::LABEL, Align::Left, w, 0.0, &p.loc);
	}
	k::fade_line(out, x, x + w, ny + 48.0);
	let wd = &p.words;
	let words = [wd.exit.as_str(), wd.play_movie.as_str(), wd.blast_off.as_str()];
	for ((r, sym, bit), word) in buttons(SIDE).into_iter().zip(words) {
		crate::modern_grid_page::grid2::lead::button_exact(out, m, r, sym == Symbol::Cross, f.device, f.glyphs, sym, word);
		hits.push((r, bit));
	}
}

/// Right: the missions of the shown planet and the Platinum Bolt panel.
fn card(out: &mut Vec<Prim>, m: &dyn TextMeasure, p: &Planet) {
	k::chamfer(out, CARD, k::CUT_ROW, col::CARD_TOP, col::CARD_BOTTOM, Some((1.0, col::CYAN.tint(0.4))), None);
	let (x, w) = (CARD.x + 28.0, CARD.w - 56.0);
	let done = p.rows.iter().filter(|r| r.done).count();
	let right = if p.rows.is_empty() { String::new() } else { format!("{done}/{}", p.rows.len()) };
	k::section_m(out, m, x, CARD.y + 34.0, w, &p.words.missions, &right);
	let plat = Rect::new(CARD.x + 24.0, CARD.bottom() - 24.0 - PLAT_H, CARD.w - 48.0, PLAT_H);
	let (top, avail) = (CARD.y + 56.0, plat.y - 16.0 - (CARD.y + 56.0));
	let pitch = row_pitch(p.rows.len(), avail);
	// [I] Retail draws the first open mission yellow (the user's screenshot: "Find Angela" yellow, the next open one blue).
	let first_open = p.rows.iter().position(|r| !r.done);
	for (i, row) in p.rows.iter().enumerate() {
		let r = Rect::new(x - 4.0, top + i as f32 * pitch, w + 8.0, pitch - ROW_GAP);
		k::row_box(out, r, k::CUT_ROW, false, false);
		let bx = Rect::new(r.x + 16.0, r.cy() - 9.0, 18.0, 18.0);
		let fill = if row.done { col::GOLD } else { transparent() };
		out.push(Prim::RRect { rect: bx, radius: 3.0, fill, border: Some(Border { width: 1.5, colour: col::GOLD }) });
		let colour = if row.done { col::LABEL } else if first_open == Some(i) { col::GOLD } else { col::TEXT };
		let px = (r.h * 0.4).clamp(13.0, 17.0);
		k::text(out, bx.right() + 14.0, r.cy(), FontRole::SemiBold, px, colour, Align::Left, r.w - 70.0, 0.0, &row.name);
	}
	plat_panel(out, m, plat, p);
}

fn plat_panel(out: &mut Vec<Prim>, m: &dyn TextMeasure, r: Rect, p: &Planet) {
	k::chamfer(out, r, k::CUT_ROW, col::ROW_TOP, col::ROW_BOTTOM, Some((1.0, col::CYAN.tint(0.4))), None);
	k::bolt_icon(out, r.x + 44.0, r.cy(), 48.0);
	let x = r.x + 92.0;
	let w = r.right() - 24.0 - x;
	k::section_m(out, m, x, r.y + 24.0, w, &p.words.plat, "");
	let wd = &p.words;
	let (found, used, remain) = p.plat;
	let cols = [(wd.found.as_str(), found), (wd.used.as_str(), used), (wd.remain.as_str(), remain)];
	let cw = w / 3.0;
	for (i, (label, v)) in cols.into_iter().enumerate() {
		let cx = x + cw * (i as f32 + 0.5);
		k::text(out, cx, r.y + 56.0, FontRole::Medium, 14.0, col::LABEL, Align::Center, cw - 8.0, 0.0, label);
		let colour = if i == 2 { col::GOLD } else { col::TEXT };
		k::text(out, cx, r.y + 88.0, FontRole::Condensed, 30.0, colour, Align::Center, cw - 8.0, 0.0, &v.to_string());
	}
}

#[cfg(test)]
#[path = "modern2_planet_tests.rs"]
mod tests;
