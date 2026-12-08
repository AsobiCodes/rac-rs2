//! [b102 M3/M4] R&C2's in-level Map / Missions pages in Modern 2.0: drawn over the game's own (Classic) page, display only. The game
//! keeps every key and click (no event fn here); this file builds the modern frame (`modern2_area_map` / `modern2_missions`) and crops
//! the retail pictures (globe / ship, level map, mission video) from the overlay quads into the frame's holes. Reader:
//! `modern_area.rs`; facts `rac2/notes_area_map.md`.
use crate::modern2_area_map::{Built, Facts, Keys};
use crate::modern_area::{self as area, Kind};
use rac_engine::input::glyph_text as gt;
use rac_engine::ui::kit::Scale;
use rac_engine::ui::font::FontMeasure;
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use rac_engine::viewer::Gpu;

/// Nothing is kept between frames (the page has no window state), so there is nothing to forget.
pub(super) fn clear() {}

/// Whether the page is up this field (the game thread read a Map / Missions page and the 2.0 skin is on).
#[allow(dead_code)]
pub(super) fn showing() -> bool {
	area::area().is_some() && rac_engine::ui::skin::v2()
}

fn keys() -> Keys {
	let modern = crate::modcam_ui::modern();
	let name = |code: u8, d: &str| gt::key_name(code, modern).map_or_else(|| d.to_string(), |b| String::from_utf8_lossy(&b).into_owned());
	Keys {
		cross: name(gt::CROSS, "Space"),
		circle: name(gt::CIRCLE, "LMB"),
		triangle: name(gt::TRIANGLE, "T"),
		l1: name(gt::L1, "C"),
		r1: name(gt::R1, "Ctrl"),
		lstick: name(gt::LSTICK, "WASD"),
		rstick: name(gt::RSTICK, "Mouse"),
	}
}

/// On-screen width / height of the largest retail overlay quad (None: no quad this frame).
fn overlay_aspect(g: &Gpu) -> Option<f32> {
	g.hud.iter().filter(|q| q.tex == RETAIL_OV_TEX).max_by(|a, b| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3]))).filter(|q| q.rect[3] > 0.0).map(|q| q.rect[2] / q.rect[3])
}

/// Draws the page when the game thread read one this field; false (nothing drawn) otherwise.
pub(super) fn draw(g: &mut Gpu) -> bool {
	let Some(a) = area::area() else { return false };
	if !rac_engine::ui::skin::v2() {
		return false;
	}
	let look = super::screens::look();
	let keys = keys();
	let f = Facts { area: &a, device: look.device, glyphs: look.glyphs, keys: &keys, aspect: overlay_aspect(g) };
	let built: Built = match a.kind {
		Kind::Map => crate::modern2_area_map::build(&f, &FontMeasure),
		Kind::Missions => crate::modern2_missions::build(&f, &FontMeasure),
	};
	g.ui_gpu.set_scene(built.prims.clone()); // valid for the next draw only: every frame while the page is up
	place(g, &built);
	true
}

/// The retail overlay is left out but for the holes: each hole shows its crop of the overlay quads over a dark backdrop.
fn place(g: &mut Gpu, built: &Built) {
	let ov: Vec<_> = g.hud.iter().filter(|q| q.tex == RETAIL_OV_TEX || q.tex == RETAIL_HD_TEX).cloned().collect();
	g.hud.retain(|q| q.tex != RETAIL_OV_TEX && q.tex != RETAIL_HD_TEX);
	let hs = super::screens::hud_size(g);
	let scale = Scale::fit(hs.0, hs.1);
	let behind = super::screens_hold::picture_behind();
	for h in &built.holes {
		let w = scale.to_window(h.rect);
		rac_engine::overlay::rect(&mut g.hud, [w.x, w.y, w.w, w.h], [0.04, 0.06, 0.10, 1.0]);
		if behind {
			continue;
		}
		let [fx, fy, fw, fh] = h.src;
		for q in &ov {
			let [u0, v0, u1, v1] = q.uv;
			let uv = [u0 + (u1 - u0) * fx, v0 + (v1 - v0) * fy, u0 + (u1 - u0) * (fx + fw), v0 + (v1 - v0) * (fy + fh)];
			g.hud.push(rac_engine::overlay::Quad { rect: [w.x, w.y, w.w, w.h], uv, ..q.clone() });
		}
	}
}
