//! [PC] "Modern 2.0" part of R&C2's Save / Load page (build 100, package R2d). The cards, the title buttons and the pause shell come
//! from the engine's kit page (`page2`, already 2.0); this file only dresses what the pack adds under the cards: the picture of the
//! selected save (shown through a hole in the navy scrim, a cyan chamfer edge round it, gold planet name, body-coloured site name)
//! and the rule that finds the 2.0 scrim to cut the hole in. Module of `modern_load_page` (`#[path]`).
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;

/// The prims around the picture's hole `h` for the save `s`.
pub(super) fn around_picture(out: &mut Vec<Prim>, h: Rect, planet: &str, site: &str) {
	k::chamfer(out, h.inset(-2.0), k::CUT_ROW, Rgba::rgba(0, 0, 0, 0.0), Rgba::rgba(0, 0, 0, 0.0), Some((k::LINE, col::CYAN.tint(0.5))), None);
	let x = h.right() + 24.0;
	k::text(out, x, h.y + h.h * 0.5 - 14.0, FontRole::Condensed, 26.0, col::GOLD, Align::Left, 0.0, 0.04, &rac_engine::ui::kit::text::upper(planet));
	k::text(out, x, h.y + h.h * 0.5 + 14.0, FontRole::Regular, 16.0, col::BODY, Align::Left, 0.0, 0.0, site);
}

/// The kit's 2.0 scrim: navy, a plane taller than 9000 units.
pub(super) fn is_scrim(rect: &Rect, fill: &Rgba) -> bool {
	let n = col::NAVY_SCRIM;
	rect.h >= 9000.0 && (fill.r, fill.g, fill.b) == (n.r, n.g, n.b)
}
