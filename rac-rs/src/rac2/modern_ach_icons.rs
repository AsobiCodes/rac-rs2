//! [PC] [b56 Q1] The achievement icons on the modern Achievements page's cards (the pop-up and the engine's HUD list get theirs from
//! the pack, `ach_icons.rs`). The page draws `Prim::Image` from the engine's UI picture atlas (`rac_engine::ui::images`), which
//! `modern_grid_icons.rs` packs and registers per level: `extra_pics()` hands that file the 41 icons under `BASE + entry index`
//! (a one-line `owned.extend(...)` there, written in the handoff). No icon files in the build = no pictures = cards without icon.
use std::sync::OnceLock;

/// First picture id of the achievement icons in the UI atlas (R&C2's grid icons use 0x3000..; nothing else is near).
pub const BASE: u32 = 0x6000;

/// The picture id of list row `i`.
pub fn id(i: usize) -> u32 {
	BASE + i as u32
}

/// (id, w, h, straight RGBA) of every icon, decoded once; empty when the build has no icons.
pub fn extra_pics() -> &'static [(u32, u32, u32, Vec<u8>)] {
	static PICS: OnceLock<Vec<(u32, u32, u32, Vec<u8>)>> = OnceLock::new();
	PICS.get_or_init(|| {
		let Some(set) = crate::ach::PACK.icons else { return Vec::new() };
		set.png
			.iter()
			.enumerate()
			.filter_map(|(i, png)| {
				let px = rac_engine::achievements::icons::decode(png, set.size).ok()?;
				Some((id(i), set.size, set.size, px.into_iter().flatten().collect()))
			})
			.collect()
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ids_are_apart_from_the_grid_icons_and_the_pics_are_whole() {
		assert!(id(0) > crate::modern_grid_icons::BASE + 0x1000);
		if let Some(set) = crate::ach::PACK.icons {
			assert_eq!(set.png.len(), crate::ach::DEFS.len(), "one icon per entry, in DEFS order (ach_icons.rs is generated from IDS.txt)");
		}
		for (_, w, h, rgba) in extra_pics() {
			assert_eq!(rgba.len(), (w * h * 4) as usize);
		}
	}
}
