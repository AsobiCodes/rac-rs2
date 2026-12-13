//! R&C2's PC looks (`rac_engine::looks::Looks`): the engine's retail defaults (`looks::NONE`) except where R&C2's data says
//! otherwise.
//!
//! [b86 E] World shadows: on the levels whose painted terrain follows one sun (`planet_sun.rs`, fit `sun_fit.rs`) the world casts
//! too, from that sun (`sky_sun` + `sky_key`; the shading and the approved water keep the key light: `sky_key_lit` /
//! `sky_key_water` stay off). The wave-2A reason below still holds on every other level.
//! [b103 W] On every other level with a sky the objects cast as well (`sun_small_casters`: ties and mobys up to
//! `planet_sun::SMALL`; terrain, shrubs and the world batch stay out), pc_options `worldshadows=painted` = build 86. W's first
//! rule took only the small ones; [b103 W2] since R60 every tie and moby there, from a light at least `planet_sun::RISE_DEG`
//! (75 deg since W3) high (`sun_min_rise`); [b103 W6] except the ties hanging overhead (`planet_sun::ROOF_M`).
//!
//! Dynamic shadows (parity wave 2A, 2026-11-07): only the mobys cast (`sun_mobys_only`). R&C2's key light (gameplay light 0, the
//! light the engine's sun takes) is the mobys' light, not a sun the world's painted colours follow [C: sun_ray_check.rs
//! `painted_sun_per_level`, runs/w2a/painted_sun.txt: on levels 1, 4, 7, 8, 11-14, 16, 17 the terrain the level's own ties /
//! shrubs / terrain block from the key light is no darker than what any overhead cover paints (straight-up contrast), on 8 and
//! 17 it is lighter]. With the world casting, the trees and roofs between the ground and that light laid one dark slab over
//! ground the level paints lit [C: Oozla st21/0014 (level 1), `what_stands_between_the_ground_and_the_sun`: 172 of 238 ground
//! points in view blocked, by 20+ tree ties 1-44 m up the light; no sky shell, no huge caster; wave 1 mont_sh.png]. The world's
//! shadows are already in its baked colours (2002/2004's painted shadows); the mobys' shadows from their own key light lie on
//! top (`sunshadow.rs` receivers take only painted-lit ground). Only the mobys on retail's own shadow caster list cast (the
//! slots `Stage::field` hands `set_volumes_retail`; a big structure moby such as the 0453 station ring self-shadowed dark).

use rac_engine::looks::{Looks, NONE};

/// [b86 E] The painted sun per level (world shadows).
#[path = "planet_sun.rs"]
mod planet_sun;

/// Volumetric fog (wave 3 row 1): no air over a space sky (rac2/planet_fog.rs); every sky stays clear of the volume (wave 4.1:
/// retail never fogs the sky, and R&C2's fog colours do not match its skies: Dobbo orbit's sky went olive, par-w3b) and the air
/// starts at the retail fog's near distance (Endako's city washed pale from 0 m: runs/w4 mont_foga_0.png).
pub static LOOKS: Looks = Looks { sun_mobys_only: |l| !planet_sun::world_casts(l), sun_small_casters: planet_sun::sun_small_casters, sun_min_rise: planet_sun::sun_min_rise, sun_face_test: planet_sun::sun_face_test, sky_sun: planet_sun::shadow_sun, sky_key: |l| planet_sun::shadow_sun(l).is_some(), rays_from_key: |_| true, rays_sun: planet_sun::rays_sun, air: crate::planet_fog::air, retail_fog_shape: |_| true, ice_keys: crate::planet_ice::ice_keys, twinkle: crate::planet_sky::twinkle, clouds: crate::planet_sky::clouds, rain, sunless: |l| l == 15 || crate::planet_fog::SPACE_SKY.contains(&l), known_tide, split_water_quads: |_| true, water_quad_retail: |_, c| lava_grid(c), water_quad_lava: |_, c| lava_grid(c),water_before_mobies: |_| true, lava_style, ..NONE };

/// The measured tide (lowest, highest sea plane) per level, which seeds the shore map's tide-free height (engine waterfx/shore_ref.rs)
/// [C: the engine's own sea plane (RAC_WATER_CLASS "sea true", printed every 100th frame) over 1500 fields with Lighting Enhanced and
/// Water High (a fresh player's Lighting Classic runs no water pass: nothing is printed), b131 PFB `b131\PLANET\PFB\runs\w*`,
/// census `b131\PLANET\census_PFB.md`]. Every R&C2 sea measured is one program-10 grid that swings +-0.1 round its mid plane (a span
/// of 0.200 on every level; lane gfxc's Oozla and Dobbo values reproduced exactly). Levels: Oozla 1 (fg1 0014), Notak 6 (0270, 0286,
/// 0304), Tabora 8 (0342), Dobbo 9 (0370), Joba 11 (0477), Boldan 13, Snivelak 16, Damosel 18, Yeedil 20 (PFS arrival states,
/// `b131\PLANET\STATES.md`). No sea was seen on the other levels (their program-10 surfaces are lab floors, arena floors and pads:
/// class "other", which the shore map never reads); a sea found there later settles after its first tide cycle as before.
fn known_tide(level: usize) -> Option<(f32, f32)> {
	match level {
		1 => Some((108.400, 108.600)),
		6 => Some((47.016, 47.216)),
		8 => Some((117.816, 118.016)),
		9 => Some((408.169, 408.369)),
		11 => Some((60.016, 60.216)),
		13 => Some((89.016, 89.216)),
		16 => Some((68.674, 68.874)),
		18 => Some((90.016, 90.216)),
		20 => Some((74.472, 74.672)),
		_ => None,
	}
}

/// [b134 LV4] The Enhanced lava's style per level (engine `Looks::lava_style`, viewer/lavafx; None = `LavaStyle::DEFAULT`, 9 m tile,
/// 5 tiles per 512 s). The user on build 133 (2026-12-09): the plates "nearly static", so the R&C2 lava flows faster (8 tiles per
/// period = 0.14 m/s at 9 m); Snivelak's sea (16) and Tabora's grid (8) are seen from cliffs 60..150 m away: bigger plates there.
fn lava_style(level: usize) -> Option<rac_engine::looks::LavaStyle> {
	let d = rac_engine::looks::LavaStyle::DEFAULT;
	match level {
		11 | 14 => Some(rac_engine::looks::LavaStyle { flow: 8, ..d }),
		8 | 16 => Some(rac_engine::looks::LavaStyle { tile: 14.0, flow: 6, reach: 6.0, ..d }),
		_ => None,
	}
}

/// [b132 V] A program-10 grid whose vertex colour is a hot red-orange (GS bytes / 128) is lava, not water: drawn as retail blends it,
/// out of the Enhanced water pass (engine `Looks::water_quad_retail`). [C: RAC2_WATERLOG first vertices, b131 PFB runs + b132 V
/// `b132\V\runs\hi`] Snivelak (16) lava sea: every layer (80, 32, 0) (also 79, 32 / 79, 31); Tabora (8) sea grid the same colours
/// [I: lava too, not seen in a picture]. Every water grid measured is blue / green / grey / black (Oozla 96, 96, 16 and 48, 48, 16;
/// Notak 32, 32, 80 and 0, 0, 0; Boldan 40, 48, 32; Damosel 96, 128, 128; Yeedil 52, 100, 127 and 2, 5, 9) and the non-sea
/// program-10 surfaces too (64, 64, 128; 128, 64, 128; 64, 128, 255; 191, 191, 191; 47, 127, 143): none passes. Hot = red at least
/// 48 / 128, at least twice the green, at least four times the blue (the black base of Notak's sea fails the red floor).
fn lava_grid(c: [f32; 3]) -> bool {
	c[0] >= 48.0 / 128.0 && c[0] >= 2.0 * c[1] && c[0] >= 4.0 * c[2]
}

#[cfg(test)]
mod tests {
	#[test]
	fn the_world_casts_only_on_painted_sun_levels_and_everything_else_is_retail() {
		let l = &super::LOOKS;
		for lv in 0..32 {
			let sun = super::planet_sun::sky_sun(lv);
			assert_eq!((l.sun_mobys_only)(lv), sun.is_none(), "level {lv}: the world casts exactly where the painting has a sun");
			assert_eq!((l.sky_key)(lv), sun.is_some(), "level {lv}: the Enhanced sun follows the painted sun there");
			assert_eq!((l.sky_sun)(lv), sun, "level {lv}");
			assert!(!(l.sky_key_lit)(lv) && !(l.sky_key_water)(lv), "level {lv}: shading and the approved water keep the key light");
			assert_eq!((l.sunless)(lv), lv == 15 || crate::planet_fog::SPACE_SKY.contains(&lv), "level {lv}: sunless unchanged");
		}
		assert!(!(l.sun_mobys_only)(14) && (l.sun_mobys_only)(1) && (l.sun_mobys_only)(20), "Aranos 2 casts; Oozla, Yeedil mobys only");
		assert!(!(rac_engine::looks::NONE.sun_mobys_only)(1), "the engine default: the world casts (R&C1)");
		assert!((rac_engine::looks::NONE.sun_small_casters)(1).is_none(), "the engine default: no small-caster rule (R&C1)");
		assert!((0..32).all(|lv| (l.retail_fog_shape)(lv)), "the fog volume keeps the retail fog's shape (wave 4.1)");
		assert!(!(rac_engine::looks::NONE.retail_fog_shape)(1), "the engine default: the fog marches sky rays from the eye (R&C1)");
		assert_eq!((l.known_tide)(1), Some((108.400, 108.600)), "Oozla's measured tide");
		assert!((l.known_tide)(0).is_none());
	}

	/// b132 V: the lava grid's colours (Snivelak, Tabora) are kept as retail draws them; no measured water or program-10 floor is.
	#[test]
	fn only_the_hot_lava_grid_is_kept_out_of_the_water_look() {
		let l = &super::LOOKS;
		let c = |r: u8, g: u8, b: u8| [r as f32 / 128.0, g as f32 / 128.0, b as f32 / 128.0];
		for lv in [8, 16, 1] {
			for (r, g) in [(80, 32), (79, 32), (79, 31)] {
				assert!((l.water_quad_retail)(lv, c(r, g, 0)), "level {lv}: lava ({r}, {g}, 0)");
			}
		}
		let water = [(96, 96, 16), (48, 48, 16), (32, 32, 80), (0, 0, 0), (40, 48, 32), (96, 128, 128), (52, 100, 127), (2, 5, 9), (64, 64, 128), (128, 64, 128), (64, 128, 255), (191, 191, 191), (47, 127, 143), (128, 128, 128)];
		for (r, g, b) in water {
			for lv in [1, 6, 9, 16, 18, 20] {
				assert!(!(l.water_quad_retail)(lv, c(r, g, b)), "level {lv}: ({r}, {g}, {b}) is water / a floor");
			}
		}
		assert!(!(rac_engine::looks::NONE.water_quad_retail)(16, c(80, 32, 0)), "the engine default (R&C1): every fogged quad is water");
	}

	/// b131 PFB: every measured sea swings 0.200 (+-0.1 round its mid plane); the levels without a sea (no program-10 sea seen, space,
	/// the Ship Shack) have no entry.
	#[test]
	fn every_measured_tide_is_one_fifth_of_a_unit_and_only_on_sea_levels() {
		let l = &super::LOOKS;
		let seas = [1, 6, 8, 9, 11, 13, 16, 18, 20];
		for lv in 0..32 {
			match (l.known_tide)(lv) {
				Some((lo, hi)) => {
					assert!(seas.contains(&lv), "level {lv}: no sea measured");
					assert!(((hi - lo) - 0.2).abs() < 1e-3, "level {lv}: tide {lo}..{hi}");
				}
				None => assert!(!seas.contains(&lv), "level {lv}: its sea is measured"),
			}
		}
		assert_eq!((l.known_tide)(6), Some((47.016, 47.216)), "Notak");
		assert_eq!((l.known_tide)(20), Some((74.472, 74.672)), "Yeedil");
	}
}

/// [b137 R] (ledger R75) The rain of a level for the engine's Enhanced rain (viewer/rainfx). Oozla (1): its swamp rain [C: fg1 states
/// 0033 / 0038 / 0041 and the user's screenshot]; the streaks lean to the left on screen [C: the PS2 pictures], drawn as `slant` along
/// the camera's right. Retail's own rain is drawn by a path the GS layer capture does not hand over as lines (b137 R find-out runs:
/// no untextured effect lines on Oozla), so it stays under the new one (rac2/notes_rain.md).
fn rain(level: usize) -> Option<rac_engine::viewer::rainfx::RainLook> {
	(level == 1).then_some(rac_engine::viewer::rainfx::RainLook { amount: 0.85, slant: -0.16, rgba: [0.62, 0.7, 0.74, 0.55] })
}
