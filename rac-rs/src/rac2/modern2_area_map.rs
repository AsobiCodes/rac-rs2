//! R&C2 in-level Map page, Modern 2.0 [b102 M3/M4, ledger R36]: a pure builder. `Facts` (the page as one field sees it) -> a draw list
//! in the 1280x720 design space + the holes in which the retail pictures (the globe / ship and the level map) show through; the host
//! (`host/screens_area.rs`) crops those pictures into the holes. Display only: no hit rects, every key goes to the game.
//! Also the shared helpers of the Missions page (`modern2_missions.rs`): key caps, hints footer, header, `minus`, `around_all`.
use crate::modern_area::{Area, Kind};
use crate::modern_grid_page::contain;
use rac_engine::ui::input::{Device, GlyphSet};
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::kit::text::{run_width, upper};
use rac_engine::ui::kit::TextMeasure;
use rac_engine::ui::prim::{Align, FontRole, Prim, Rect, Rgba, Symbol};

/// Crop of the retail map picture (fractions of the overlay quad's uv) and of the globe / ship picture [C: handoff_M2].
pub const MAP_SRC: [f32; 4] = [0.405, 0.194, 0.497, 0.594];
pub const GLOBE_SRC: [f32; 4] = [0.0625, 0.178, 0.289, 0.294];
pub const HEADER: Rect = Rect::new(48.0, 24.0, 1184.0, 68.0);
pub const TOP: f32 = 112.0;
pub const BOTTOM: f32 = k::grid::HINT_Y - 26.0;

/// The cap texts of the game's buttons (a keyboard player sees the rebound keys the classic page spells).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
	pub cross: String,
	pub circle: String,
	pub triangle: String,
	pub l1: String,
	pub r1: String,
	pub lstick: String,
	pub rstick: String,
}

impl Keys {
	/// The default bindings (tests).
	pub fn sample() -> Keys {
		let s = |t: &str| t.to_string();
		Keys { cross: s("Space"), circle: s("LMB"), triangle: s("T"), l1: s("C"), r1: s("Ctrl"), lstick: s("WASD"), rstick: s("Mouse") }
	}
}

pub struct Facts<'a> {
	pub area: &'a Area,
	pub device: Device,
	pub glyphs: GlyphSet,
	pub keys: &'a Keys,
	/// On-screen width / height of the largest retail overlay quad (None: 16 / 9).
	pub aspect: Option<f32>,
}

/// A hole: where a crop of the retail picture shows (`src` = [fx, fy, fw, fh] of the quad's uv).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
	pub rect: Rect,
	pub src: [f32; 4],
}

#[derive(Default)]
pub struct Built {
	pub prims: Vec<Prim>,
	pub holes: Vec<Hole>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Btn {
	Face(Symbol),
	L1,
	R1,
	Sticks,
}

impl Facts<'_> {
	fn ra(&self) -> f32 {
		self.aspect.filter(|a| *a > 0.1).unwrap_or(16.0 / 9.0)
	}

	/// The hole of the crop `src` in `slot` (keeps the picture's own aspect).
	pub fn hole_in(&self, slot: Rect, src: [f32; 4]) -> Hole {
		Hole { rect: contain(slot, src[2] * self.ra(), src[3]), src }
	}

	fn caps(&self, b: Btn) -> Vec<String> {
		let kb = self.device == Device::Keyboard;
		let (l1, r1) = self.glyphs.shoulders();
		let (ls, rs) = self.glyphs.sticks();
		let k = self.keys;
		match b {
			Btn::L1 => vec![if kb { k.l1.clone() } else { l1.to_string() }],
			Btn::R1 => vec![if kb { k.r1.clone() } else { r1.to_string() }],
			Btn::Sticks => {
				if kb {
					vec![k.lstick.clone(), k.rstick.clone()]
				} else {
					vec![ls.to_string(), rs.to_string()]
				}
			}
			Btn::Face(Symbol::Cross) => vec![k.cross.clone()],
			Btn::Face(Symbol::Circle) => vec![k.circle.clone()],
			Btn::Face(Symbol::Triangle) => vec![k.triangle.clone()],
			Btn::Face(_) => vec![String::new()],
		}
	}

	fn glyph_of(&self, b: Btn) -> Option<Symbol> {
		match b {
			Btn::Face(s) if self.device == Device::Pad => Some(s),
			_ => None,
		}
	}
}

const GLYPH_W: f32 = 22.0;

/// Width of a button's lead (glyph or caps).
pub fn lead_w(m: &dyn TextMeasure, f: &Facts, b: Btn) -> f32 {
	if f.glyph_of(b).is_some() {
		return GLYPH_W;
	}
	let caps = f.caps(b);
	caps.iter().map(|c| k::cap_w(m, c, k::KEYCAP_H)).sum::<f32>() + 4.0 * caps.len().saturating_sub(1) as f32
}

/// Draws a button's lead at `x`, centred on `cy`; returns its width.
pub fn lead(out: &mut Vec<Prim>, m: &dyn TextMeasure, f: &Facts, b: Btn, x: f32, cy: f32) -> f32 {
	if let Some(sym) = f.glyph_of(b) {
		out.push(Prim::Glyph { rect: Rect::new(x, cy - GLYPH_W * 0.5, GLYPH_W, GLYPH_W), kind: f.glyphs.glyph(sym), colour: rac_engine::ui::theme::symbol_colour(sym) });
		return GLYPH_W;
	}
	let mut cx = x;
	for c in f.caps(b) {
		let w = k::cap_w(m, &c, k::KEYCAP_H);
		k::cap_rect(out, Rect::new(cx, cy - k::KEYCAP_H * 0.5, w, k::KEYCAP_H), &c, false);
		cx += w + 4.0;
	}
	cx - 4.0 - x
}

/// The hints footer, centred at 640 on the kit's hint row.
pub fn hints(out: &mut Vec<Prim>, m: &dyn TextMeasure, f: &Facts, items: &[(Btn, &str)]) {
	let widths: Vec<f32> = items.iter().map(|(b, s)| lead_w(m, f, *b) + 8.0 + run_width(m, FontRole::Medium, k::HINT_PX, s, 0.0)).collect();
	let total = widths.iter().sum::<f32>() + k::HINT_GAP * items.len().saturating_sub(1) as f32;
	let mut x = 640.0 - total * 0.5;
	let cy = k::grid::HINT_Y;
	for ((b, s), w) in items.iter().zip(&widths) {
		let l = lead(out, m, f, *b, x, cy);
		k::text(out, x + l + 8.0, cy, FontRole::Medium, k::HINT_PX, col::LABEL, Align::Left, 0.0, 0.0, s);
		x += w + k::HINT_GAP;
	}
}

/// `outer` minus the `holes`, as disjoint rectangles (y-band sweep).
pub fn minus(outer: Rect, holes: &[Rect]) -> Vec<Rect> {
	let mut ys = vec![outer.y, outer.bottom()];
	for h in holes {
		for y in [h.y, h.bottom()] {
			if y > outer.y && y < outer.bottom() {
				ys.push(y);
			}
		}
	}
	ys.sort_by(|a, b| a.total_cmp(b));
	ys.dedup();
	let mut out = Vec::new();
	for w in ys.windows(2) {
		let (y0, y1) = (w[0], w[1]);
		let mut spans: Vec<(f32, f32)> = holes
			.iter()
			.filter(|h| h.y < y1 && h.bottom() > y0)
			.map(|h| (h.x.max(outer.x), h.right().min(outer.right())))
			.filter(|(a, b)| b > a)
			.collect();
		spans.sort_by(|a, b| a.0.total_cmp(&b.0));
		let mut x = outer.x;
		for (a, b) in spans {
			if a > x {
				out.push(Rect::new(x, y0, a - x, y1 - y0));
			}
			x = x.max(b);
		}
		if outer.right() > x {
			out.push(Rect::new(x, y0, outer.right() - x, y1 - y0));
		}
	}
	out
}

/// `f` drawn in `outer` minus the holes (each piece clipped), or plain when there is no hole.
pub fn around_all(out: &mut Vec<Prim>, outer: Rect, holes: &[Rect], f: impl Fn(&mut Vec<Prim>)) {
	if holes.is_empty() {
		return f(out);
	}
	for s in minus(outer, holes).into_iter().filter(|r| r.w > 0.0 && r.h > 0.0) {
		out.push(Prim::ClipPush { rect: s, radius: 0.0 });
		f(out);
		out.push(Prim::ClipPop);
	}
}

/// The header bar: the page's word left, the planet title and the location right.
pub fn header2(out: &mut Vec<Prim>, m: &dyn TextMeasure, a: &Area, word: &str) {
	k::header(out, HEADER);
	k::text(out, HEADER.x + 40.0, HEADER.cy(), FontRole::Condensed, 30.0, col::GOLD, Align::Left, 500.0, 0.04, &upper(word));
	let right = HEADER.right() - 40.0;
	let lw = if a.loc.is_empty() { 0.0 } else { run_width(m, FontRole::Medium, 16.0, &a.loc, 0.0) };
	if lw > 0.0 {
		k::text(out, right, HEADER.cy(), FontRole::Medium, 16.0, col::LABEL, Align::Right, 320.0, 0.0, &a.loc);
	}
	let title = if a.slim() { a.planet.clone() } else { format!("{} {}", a.words.planet, a.planet) };
	let tx = if lw > 0.0 { right - lw - 24.0 } else { right };
	k::text(out, tx, HEADER.cy(), FontRole::Condensed, 26.0, col::TEXT, Align::Right, 420.0, 0.0, &upper(&title));
}

fn outline(out: &mut Vec<Prim>, r: Rect) {
	k::chamfer(out, r.inset(-2.0), 0.0, Rgba::rgba(0, 0, 0, 0.0), Rgba::rgba(0, 0, 0, 0.0), Some((1.0, col::CYAN.tint(0.5))), None);
}

/// The Map page.
pub fn build(f: &Facts, m: &dyn TextMeasure) -> Built {
	let a = f.area;
	let mut b = Built::default();
	debug_assert!(a.kind == Kind::Map);
	let side = Rect::new(48.0, TOP, 360.0, BOTTOM - TOP);
	let bx = Rect::new(428.0, TOP, 804.0, BOTTOM - TOP);
	let globe = f.hole_in(Rect::new(78.0, 146.0, 300.0, 200.0), GLOBE_SRC);
	b.holes.push(globe);
	let map = (!a.slim()).then(|| f.hole_in(bx.inset(18.0), MAP_SRC));
	b.holes.extend(map);
	let rects: Vec<Rect> = b.holes.iter().map(|h| h.rect).collect();
	let out = &mut b.prims;
	around_all(out, k::PLANE, &rects, k::scrim);
	k::frame_window(out);
	header2(out, m, a, &a.words.map);
	around_all(out, side, &rects, |o| k::side_panel(o, side));
	around_all(out, bx, &rects, |o| k::chamfer(o, bx, k::CUT_ROW, col::CARD_TOP, col::CARD_BOTTOM, Some((1.0, col::CYAN.tint(0.4))), None));
	for r in &rects {
		outline(out, *r);
	}
	let (x, w) = (side.x + 30.0, side.w - 60.0);
	let ny = globe.rect.bottom() + 40.0;
	k::text(out, x, ny, FontRole::Condensed, 28.0, col::GOLD, Align::Left, w, 0.0, &upper(&a.planet));
	if !a.loc.is_empty() {
		k::text(out, x, ny + 28.0, FontRole::Medium, 16.0, col::LABEL, Align::Left, w, 0.0, &a.loc);
	}
	k::fade_line(out, x, x + w, ny + 50.0);
	if a.slim() {
		k::text(out, bx.cx(), bx.cy(), FontRole::Condensed, 30.0, col::LABEL, Align::Center, bx.w - 60.0, 0.04, &upper(&a.words.no_map));
	}
	let wd = &a.words;
	let items = [
		(Btn::Face(Symbol::Cross), wd.view_missions.as_str()),
		(Btn::Face(Symbol::Circle), wd.play_movie.as_str()),
		(Btn::L1, wd.prev_map.as_str()),
		(Btn::R1, wd.next_map.as_str()),
		(Btn::Sticks, wd.track_zoom.as_str()),
		(Btn::Face(Symbol::Triangle), wd.exit.as_str()),
	];
	hints(out, m, f, &items);
	b
}

#[cfg(test)]
#[path = "modern2_area_map_tests.rs"]
mod tests;
