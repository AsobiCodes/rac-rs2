//! [b78 P] A per-slot level badge a script mod can set, shown on the modern pause Weapons page. General (no mod-specific code): the mod writes
//! two byte arrays through the binding window `omni_dyn::BADGE` and the page draws what it finds. Layout of the window (reference
//! `BADGE + k`): byte `slot` (0..0x37) = the badge ("V<n>"; 0 = none, the page looks as without a mod), byte `0x40 + slot` = the progress
//! inside that level, 0..255 (only read while the badge is non-zero; the cell's bar and the detail panel's bar then show it instead of
//! retail's XP bar, which stays in charge when no mod set a badge).
//!
//! The arrays sit in game RAM so a quick save keeps them: 0x9F000..0x9F080, inside 0x96000..0x100000 which is zero in every one of 30 RAM
//! dumps (cold boot, title, 26 levels; see pc_prompts.rs, whose pool starts at 0xA0000). The host only READS the area; with no mod it stays
//! zero and the game's RAM is untouched. The address is the same on both discs (below the ELF image).
use crate::modern_grid_extra::{Bar, Extra};

/// RAM address of the badge array (progress array at `+ PROGRESS`).
pub const RAM: u32 = 0x9_F000;
pub const PROGRESS: u32 = 0x40;
/// Window length (badge + progress arrays).
pub const LEN: u32 = 0x80;
/// Weapon slots 0..0x37.
pub const SLOTS: u32 = 0x38;
/// A badge above this is not drawn (garbage guard; a mod has 8 tiers).
pub const MAX_BADGE: u8 = 99;

/// The window mapper's part: reference offset `k` of the BADGE window, `len` bytes behind it, to a RAM address.
pub fn map(k: u32, len: u32) -> Option<u32> {
	(k.checked_add(len.max(1))? <= LEN).then_some(RAM + k)
}

/// (badge, progress) of `slot` when a mod set a badge, None otherwise.
pub fn read(ram: &[u8], slot: u32) -> Option<(u8, u8)> {
	if slot >= SLOTS {
		return None;
	}
	let at = |a: u32| ram.get(a as usize).copied();
	let badge = at(RAM + slot)?;
	(1..=MAX_BADGE).contains(&badge).then(|| (badge, at(RAM + PROGRESS + slot).unwrap_or(0)))
}

/// The text of the badge: "V4".
pub fn label(badge: u8) -> String {
	format!("V{badge}")
}

/// A mod's progress byte as a bar (1/1000), the colour pair of retail's tiered bars (gold to red); the mod's progress replaces retail's bar.
pub fn bar(progress: u8) -> Bar {
	Bar { permille: progress as u32 * 1000 / 255, magenta: false }
}

/// Put the mod's badge and progress into `extra` of weapon `slot` (no change when no mod set one, or when no script mod runs now:
/// [b78 review m2] a quick save made with a mod keeps the bytes).
pub fn apply(ram: &[u8], slot: u32, extra: &mut Extra) {
	if crate::mods_omni::mods_running() {
		apply_set(ram, slot, extra);
	}
}

fn apply_set(ram: &[u8], slot: u32, extra: &mut Extra) {
	if let Some((badge, progress)) = read(ram, slot) {
		extra.badge = badge;
		extra.bar = Some(bar(progress));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn ram() -> Vec<u8> {
		vec![0u8; 0x10_0000]
	}

	#[test]
	fn the_window_maps_to_the_fixed_arrays_and_nothing_else() {
		assert_eq!(map(0, 1), Some(RAM));
		assert_eq!(map(PROGRESS + 5, 1), Some(RAM + PROGRESS + 5));
		assert_eq!(map(LEN - 4, 4), Some(RAM + LEN - 4));
		assert_eq!(map(LEN - 3, 4), None, "a span past the arrays");
		assert_eq!(map(u32::MAX, 2), None);
	}

	#[test]
	fn the_binding_window_reaches_the_arrays() {
		let r = ram();
		assert_eq!(crate::omni_dyn::map(&r, crate::omni_dyn::BADGE + 3, 1), Some(RAM + 3));
		assert_eq!(crate::omni_dyn::map(&r, crate::omni_dyn::BADGE + LEN, 1), None);
	}

	#[test]
	fn no_mod_means_no_badge_and_the_extra_stays_as_retail_made_it() {
		let r = ram();
		assert_eq!(read(&r, 6), None);
		let retail = Extra { bar: Some(Bar { permille: 400, magenta: false }), ..Default::default() };
		let mut e = retail.clone();
		apply(&r, 6, &mut e);
		assert_eq!(e, retail);
	}

	#[test]
	fn a_badge_shows_v_n_and_its_progress_replaces_the_bar() {
		let mut r = ram();
		r[(RAM + 6) as usize] = 4;
		r[(RAM + PROGRESS + 6) as usize] = 255;
		let mut e = Extra { bar: Some(Bar { permille: 400, magenta: true }), ..Default::default() };
		apply_set(&r, 6, &mut e);
		assert_eq!((e.badge, label(e.badge)), (4, "V4".to_string()));
		assert_eq!(e.bar, Some(Bar { permille: 1000, magenta: false }));
		// a weapon with no retail bar gets the mod's; progress 0 is a valid empty bar
		r[(RAM + 7) as usize] = 2;
		let mut e = Extra::default();
		apply_set(&r, 7, &mut e);
		assert_eq!(e.bar, Some(Bar { permille: 0, magenta: false }));
		assert_eq!(bar(128).permille, 501);
	}

	/// [b78 review m2] Badge bytes left in RAM by a quick save made with a mod: no script mod runs (unit tests start none) = retail look.
	#[test]
	fn badge_bytes_without_a_running_mod_are_not_shown() {
		let mut r = ram();
		r[(RAM + 6) as usize] = 5;
		assert!(!crate::mods_omni::mods_running());
		let retail = Extra { bar: Some(Bar { permille: 400, magenta: false }), ..Default::default() };
		let mut e = retail.clone();
		apply(&r, 6, &mut e);
		assert_eq!(e, retail);
	}

	#[test]
	fn garbage_badges_and_out_of_range_slots_are_ignored() {
		let mut r = ram();
		r[(RAM + 3) as usize] = 200;
		assert_eq!(read(&r, 3), None);
		assert_eq!(read(&r, SLOTS), None);
		assert_eq!(read(&[0u8; 16], 3), None, "a short RAM");
	}
}
