//! [b103 P2, ledger R49] The window side of R&C2's planet panel in Modern 2.0 (game side `modern_planet.rs`, builder
//! `modern2_planet.rs`): drawn over the game's own (Classic) panel, the retail overlay left out but for the spinning planet cropped
//! into its hole. A left click on a button is one press of that button for the game (Exit = Triangle, Play Movie = Circle, Blast Off
//! = Cross), a right click is Triangle; any click on the page is taken (the left button is the game's Circle). Keys and the pad reach
//! the game as always. Modern 1.0 / Classic: nothing here draws (`skin::v2`), the retail panel shows.
use crate::modern2_planet::{Built, Facts};
use crate::modern_planet::{self as pl, TRIANGLE_B};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::kit::Scale;
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use rac_engine::viewer::Gpu;
use std::sync::Mutex;
use winit::event::{ElementState, MouseButton, WindowEvent};

struct Shown {
	built: Built,
	win: (u32, u32),
	/// [b103 K2] (review m4) Buttons whose press this page swallowed (`button_bit`): only their releases are swallowed too, so a
	/// press that reached the game before the panel's first draw gets its release (the game's Circle is not left held).
	pressed: u8,
}

fn button_bit(b: MouseButton) -> u8 {
	match b {
		MouseButton::Left => 1,
		MouseButton::Right => 2,
		MouseButton::Middle => 4,
		MouseButton::Back => 8,
		MouseButton::Forward => 16,
		MouseButton::Other(_) => 32,
	}
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Shown>> {
	SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Not drawn this frame: forget the window state, so `event` swallows no clicks.
pub(super) fn clear() {
	*lock() = None;
}

/// On-screen width / height of the largest retail overlay quad (None: no quad this frame).
fn overlay_aspect(g: &Gpu) -> Option<f32> {
	g.hud.iter().filter(|q| q.tex == RETAIL_OV_TEX).max_by(|a, b| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3]))).filter(|q| q.rect[3] > 0.0).map(|q| q.rect[2] / q.rect[3])
}

/// Draws the panel when the game thread read one this field; false (nothing drawn) otherwise.
pub(super) fn draw(g: &mut Gpu) -> bool {
	let Some(p) = pl::planet() else {
		clear();
		return false;
	};
	if !rac_engine::ui::skin::v2() {
		clear();
		return false;
	}
	let look = super::screens::look();
	let f = Facts { planet: &p, device: look.device, glyphs: look.glyphs, aspect: overlay_aspect(g) };
	let built = crate::modern2_planet::build(&f, &FontMeasure);
	g.ui_gpu.set_scene(built.prims.clone()); // valid for the next draw only: every frame while the panel is up
	place(g, &built);
	let mut s = lock();
	let pressed = s.as_ref().map_or(0, |s| s.pressed);
	*s = Some(Shown { built, win: g.win_size(), pressed });
	true
}

/// The retail overlay is left out but for the hole: the planet's crop of the overlay quads over a dark backdrop (as screens_area.rs).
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

/// What a press of `button` at design point `at` asks of the game (None: nothing).
pub fn click(built: &Built, button: MouseButton, at: (f32, f32)) -> Option<u16> {
	match button {
		MouseButton::Left => built.hit(at.0, at.1),
		MouseButton::Right => Some(TRIANGLE_B),
		_ => None,
	}
}

/// The window event while the panel is up (`ui_pos` = the cursor). True = the panel took it.
pub(super) fn event(ui_pos: Option<(f32, f32)>, event: &WindowEvent) -> bool {
	let mut g = lock();
	let Some(s) = g.as_mut() else { return false };
	if pl::planet().is_none() {
		return false; // the game closed the panel since the last draw (a page drawn before this one skips its clear)
	}
	match event {
		WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
			s.pressed |= button_bit(*button);
			let Some((x, y)) = ui_pos else { return true };
			let at = Scale::fit(s.win.0, s.win.1).to_design(x, y);
			if let Some(bit) = click(&s.built, *button, at) {
				pl::ask(bit);
			}
			true // a click on the panel never reaches the game (the left button is the game's Circle)
		}
		WindowEvent::MouseInput { state: ElementState::Released, button, .. } => {
			let took = s.pressed & button_bit(*button) != 0;
			s.pressed &= !button_bit(*button);
			took
		}
		_ => false,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::modern_planet::{Planet, Words, CIRCLE_B, CROSS_B};
	use rac_engine::ui::input::{Device, GlyphSet};

	#[test]
	fn clicks_map_to_the_buttons() {
		let p = Planet { level: 19, title: "Planet Grelbin".into(), name: "Grelbin".into(), loc: String::new(), rows: Vec::new(), plat: (0, 0, 0), words: Words::default() };
		let b = crate::modern2_planet::build(&Facts { planet: &p, device: Device::Keyboard, glyphs: GlyphSet::PlayStation, aspect: None }, &FontMeasure);
		let c = |i: usize| (b.hits[i].0.cx(), b.hits[i].0.cy());
		assert_eq!(click(&b, MouseButton::Left, c(0)), Some(TRIANGLE_B));
		assert_eq!(click(&b, MouseButton::Left, c(1)), Some(CIRCLE_B));
		assert_eq!(click(&b, MouseButton::Left, c(2)), Some(CROSS_B));
		assert_eq!(click(&b, MouseButton::Left, (900.0, 300.0)), None);
		assert_eq!(click(&b, MouseButton::Right, (900.0, 300.0)), Some(TRIANGLE_B));
		assert_eq!(click(&b, MouseButton::Middle, c(2)), None);
	}
}
