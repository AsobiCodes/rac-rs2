//! [PC] [b101 R2a] The Modern 2.0 button lead shared by the grid Equip button, the Quick Select Equip button and the Ship Shack
//! buttons (REVIEW_E item 6): the keycap of the REBOUND key on a keyboard (`modern_hint_keys::cap`, as 1.0), the pad glyph of the
//! player's set on a pad. One helper, so the three pages cannot drift apart.
use rac_engine::ui::input::{Device, GlyphSet};
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::text::upper;
use rac_engine::ui::kit::TextMeasure;
use rac_engine::ui::prim::{Align, FontRole, Prim, Rect, Symbol};
use rac_engine::ui::theme::symbol_colour;

/// A pad lead's side.
pub(crate) const PAD_LEAD: f32 = 22.0;

/// The keyboard cap text of `sym` (the live rebound key).
pub(crate) fn cap(sym: Symbol) -> String {
	crate::modern_hint_keys::cap(sym)
}

/// The width of the lead of `sym` at height `h` (keycap measured with `m`, pad glyph `PAD_LEAD`).
pub(crate) fn width(m: &dyn TextMeasure, device: Device, sym: Symbol, h: f32) -> f32 {
	if device == Device::Keyboard { k::cap_w(m, &cap(sym), h) } else { PAD_LEAD }
}

/// The lead of `sym` with its left edge at `x`, centred on `cy`; its width.
pub(crate) fn draw(out: &mut Vec<Prim>, m: &dyn TextMeasure, device: Device, glyphs: GlyphSet, sym: Symbol, x: f32, cy: f32, h: f32, ink: bool) -> f32 {
	let w = width(m, device, sym, h);
	if device == Device::Keyboard {
		k::cap_rect(out, Rect::new(x, cy - h * 0.5, w, h), &cap(sym), ink);
	} else {
		out.push(Prim::Glyph { rect: Rect::new(x, cy - PAD_LEAD * 0.5, PAD_LEAD, PAD_LEAD), kind: glyphs.glyph(sym), colour: symbol_colour(sym) });
	}
	w
}

/// `k::button` with the lead of `sym` at the left (cap measured with `m`); a Cross pad lead shows the disc's confirm button
/// (`confirm_shown`: Circle on the Japanese disc).
#[allow(clippy::too_many_arguments)]
pub(crate) fn button(out: &mut Vec<Prim>, m: &dyn TextMeasure, rect: Rect, primary: bool, device: Device, glyphs: GlyphSet, sym: Symbol, word: &str) {
	let shown = if device == Device::Keyboard { sym } else { rac_engine::ui::input::confirm_shown(sym) };
	button_exact(out, m, rect, primary, device, glyphs, shown, word);
}

/// `button` with `sym` shown as given (a page whose three buttons are retail's own: the Galactic Map planet page).
#[allow(clippy::too_many_arguments)]
pub(crate) fn button_exact(out: &mut Vec<Prim>, m: &dyn TextMeasure, rect: Rect, primary: bool, device: Device, glyphs: GlyphSet, sym: Symbol, word: &str) {
	let ink = k::button_bg(out, rect, primary);
	let px = (rect.h * 0.4).min(17.0);
	let h = (rect.h * 0.47).min(k::KEYCAP_H + 2.0);
	let mut left = rect.x + 12.0;
	left += draw(out, m, device, glyphs, sym, left, rect.cy(), h, primary) + 8.0;
	k::text(out, (left + rect.right() - 12.0) * 0.5, rect.cy(), FontRole::Condensed, px, ink, Align::Center, rect.right() - 12.0 - left, 0.03, &upper(word));
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::ui::font::FontMeasure;

	#[test]
	fn keyboard_draws_the_rebound_cap_and_a_pad_the_glyph() {
		let r = Rect::new(0.0, 0.0, 200.0, 40.0);
		let (mut a, mut b) = (Vec::new(), Vec::new());
		button(&mut a, &FontMeasure, r, true, Device::Keyboard, GlyphSet::PlayStation, Symbol::Cross, "Equip");
		button(&mut b, &FontMeasure, r, true, Device::Pad, GlyphSet::PlayStation, Symbol::Cross, "Equip");
		let cap_text = cap(Symbol::Cross);
		assert!(a.iter().any(|p| matches!(p, Prim::Text(t) if t.text == cap_text)));
		assert!(a.iter().all(|p| !matches!(p, Prim::Glyph { .. })));
		assert!(b.iter().any(|p| matches!(p, Prim::Glyph { .. })));
		assert!(b.iter().all(|p| !matches!(p, Prim::Text(t) if t.text == cap_text)));
	}
}
