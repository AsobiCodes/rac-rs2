//! [PC] R&C2's sky looks (parity rows 19 clouds and 20 stars; R&C1: rac1/planet_looks.rs `twinkle`, rac1/planet_looks/clouds.rs).
//!
//! Stars: the engine's starfield (engine/viewer/starfield.rs, Lighting Enhanced) finds R&C2's star textures by itself [C: the
//! detector run over every R&C2 sky texture (scratch_rc2_gfxc runs/star_detect.py = a port of `detect` over par runs/w3/sky): sky
//! texture 0x40000 (0x40003 on level 2) is a star texture on levels 0, 2, 3, 5, 6, 7, 9-14, 16, 17, 19, 22-26 (352 to 429 stars);
//! the game log prints `starfield: texture 0x40000 slot N: 352 stars` on Siberius]. Only the twinkle is R&C2's: as R&C1's space
//! levels, the space skies (`planet_fog::SPACE_SKY`) dip softly (no air up there), the planets fully.
//!
//! Clouds: no default. The volumetric cloud sky (engine/viewer/volclouds) starts only with the file's `clouds=` key or a preset
//! (rac2/options.rs `verdict`). The look of each planet is in planet_clouds.rs (b88: one per planet after its painted sky; space and
//! the Gorn ship none); every retail sky shell is kept (`sky_mask` 0: the clouds go over the painted sky), no own sun disc.

use rac_engine::looks::CloudLook;
use std::sync::atomic::{AtomicBool, Ordering};

/// The twinkle dip depth: the space skies softly (R&C1's 0.2 for its space levels), the planets fully (0.35, the engine default).
pub fn twinkle(level: usize) -> f32 {
	if crate::planet_fog::SPACE_SKY.contains(&level) {
		0.2
	} else {
		0.35
	}
}

#[path = "planet_clouds.rs"]
mod planet_clouds;

/// The cloud look of a level (only drawn when the file asks for clouds): per planet, `planet_clouds::look`.
pub fn clouds(level: usize) -> Option<CloudLook> {
	if FAIR_ONLY.load(Ordering::Relaxed) {
		return DAY_CLOUDS.contains(&level).then_some(planet_clouds::FAIR);
	}
	planet_clouds::look(level)
}

/// pc_options key: `cloudlook=fair` keeps the old single fair-weather look on the 11 day planets; anything else = per planet.
pub const KEY_LOOK: &str = "cloudlook";
static FAIR_ONLY: AtomicBool = AtomicBool::new(false);
/// The daylight planets of the pre-b88 look (Aranos, Endako, Barlow, Siberius, Tabora, Todano, Aranos 2, Smolg, Damosel, the museum, Dobbo orbit).
const DAY_CLOUDS: [usize; 11] = [0, 3, 4, 7, 8, 12, 14, 17, 18, 21, 22];

/// Called by `options::verdict` with the file's `cloudlook=` value.
pub fn set_cloud_mode(v: Option<&str>) {
	FAIR_ONLY.store(v.is_some_and(|v| v.trim().eq_ignore_ascii_case("fair")), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn space_skies_twinkle_softly_and_day_planets_take_clouds() {
		for lv in [2, 5, 10, 23, 24, 25, 26] {
			assert_eq!(twinkle(lv), 0.2, "level {lv}");
			assert!(clouds(lv).is_none(), "space level {lv} keeps its sky");
		}
		for lv in [0, 1, 7, 15, 19] {
			assert_eq!(twinkle(lv), 0.35, "level {lv}");
		}
		assert!(clouds(15).is_none(), "the Gorn ship keeps its sky");
		assert!(clouds(21).is_none(), "the museum hall has no open sky");
		for lv in [0, 1, 3, 4, 6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19, 20, 22] {
			let k = clouds(lv).unwrap_or_else(|| panic!("level {lv}"));
			assert!(k.top > k.base && k.mid > k.top && k.high > k.mid && [k.cu, k.sc, k.ac, k.ci, k.cc, k.tower].iter().all(|c| (0.0..=1.0).contains(c)), "level {lv}");
		}
		let k = clouds(7).expect("Siberius");
		assert!(k.top > k.base && k.mid > k.top && k.high > k.mid);
		let l = &crate::looks::LOOKS;
		assert_eq!(((l.twinkle)(26), (l.sky_mask)(7), (l.sun_disc)(7), (l.star)(7)), (0.2, 0, false, None), "LOOKS takes them; every shell kept");
	}
}
