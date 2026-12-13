//! [PC] Build 86 E: the sun R&C2's painted terrain was lit from, per level (world shadows; rac2/looks.rs). Only levels whose
//! painting passes the fit's rule are here (sun_fit.rs, ignored test `painted_sun_fit`, output b86/e/sun_fit.txt): at an
//! elevation >= 35 deg (the engine casts from >= 35 deg, sunshadow.rs MIN_RISE) the shadow-asymmetry curve peaks at Welch t >= 6
//! (about twice the peaks of levels without a painted sun: museum 2.7, orbits 1.5-2.4, Smolg 3.1), the shadow and Lambert curves
//! are each one clean direction (first harmonic >= 0.7 of their power), agree within 30 deg, the Lambert swing is >= 0.06, and
//! the ground the direction blocks is painted >= 10 % darker than the open ground (else the casters lay one slab over ground the
//! level paints lit: the wave-2A failure). Space and sunless levels draw no cascades at all (`Looks::sunless`); night skies keep
//! mobys only. Every other level: mobys only (`sun_mobys_only`), reasons per level in b86/handoff_E.md "Part 2"; since b103 W
//! (`Rule::Objects`, the default) the small objects (ties and mobys up to `SMALL`) cast there too; since b103 W2 (R&C2 report R60,
//! "in rac rs 1 we had huge buildings cast shadows. i want it this was in rac rs 2") every tie and moby casts there (`SMALL` = no
//! cap; `worldshadowsize` caps it again) from a light at least `RISE_DEG` high (`sun_min_rise`): build 86's slabs (Oozla 0014,
//! Notak 0270, b103/w2 RAC_SUN_LOG_AT) were the tall ties (Notak's 29 m arches, Oozla's 10..18 m trees and cliffs) under the
//! key light raised only to 35 deg, whose shadows reached 40..70 m over the squares; no terrain piece lay on those rays.

use rac_engine::looks::SmallCasters;

/// (level, elevation deg, azimuth deg from +x towards +y) of the painted sun.
/// - 14 Aranos 2 [C: sun_fit.txt, paint only]: el 35 shadow curve az 356 (t +19.0, amp 13.8, share 0.93), Lambert az 14 (amp
///   0.141, share 0.98), 18 deg apart; blocked ground luma 0.300 vs open 0.613; passes at el 35..65; the key light (el 45 az
///   180) is opposite (t -12.7). Azimuth = the mean of the two curves.
const PAINTED: [(usize, f32, f32); 1] = [(14, 35.0, 5.0)];

/// pc_options key of the world-shadow rule (b86 coordinator, b103 W). `objects` (default, also any other value): the PAINTED levels
/// cast with the whole world; every other level with a sky casts its ties and mobys too (`SMALL`, engine sunshadow/small.rs):
/// the R&C2 user report R47 ("i still dont see evnironmental shadows", Grelbin: no shadows from the crates on a lit platform).
/// `painted`: build 86's default (only the PAINTED levels; elsewhere retail's moby casters alone). `all`: build 86's test switch,
/// the whole world casts on every level with a sky (from the painted sun where known, else the key light: big dark areas over
/// ground the PS2 paints lit, Oozla 0014 / Notak 0270 in the build 86 tour; since b103 W2 from the `RISE_DEG` light like `objects`).
/// [b103 W6] `off` (also `0` / `none` / `false` / `no`; review B2 n3: they gave `objects`, the most shadows): no world shadow on
/// any level, retail's moby casters alone (also on the painted levels), from the engine's own light.
pub const KEY: &str = "worldshadows";

/// The rule `worldshadows` picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
	Off,
	Painted,
	Objects,
	All,
}

impl Rule {
	pub fn parse(v: Option<&str>) -> Rule {
		match v.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
			Some("all") => Rule::All,
			Some("painted") => Rule::Painted,
			Some("off" | "0" | "none" | "false" | "no") => Rule::Off,
			_ => Rule::Objects,
		}
	}
}

fn rule() -> Rule {
	Rule::parse(crate::options::get().extra_get(KEY))
}

/// [b103 W2] The biggest world-sphere radius (m) of a tie / a moby that casts where the world does not: no cap (R60: the big
/// buildings cast as on R&C1). Build 103 W's first rule was 4 m / 5 m (crates, posts, railings; tie sizes per level: sun_fit.rs
/// `tie_sizes`, b103/w/tie_sizes.txt: under 4 m are 25..45 % of a planet's ties, about 5 % of their summed r^2).
/// [b103 W6] With `ROOF_M`: a tie hanging overhead casts nothing (`SmallCasters::roof`).
pub const SMALL: SmallCasters = SmallCasters { tie: f32::INFINITY, moby: f32::INFINITY, roof: ROOF_M, terrain: false };
/// The moby limit's margin over the tie limit when `worldshadowsize` caps (the enemies stand 1..3 m).
const MOBY_MARGIN: f32 = 1.0;

/// pc_options key (launcher knob): the tie radius limit in m (0 or missing = no cap; else 0.5..500, the moby limit 1 m more;
/// 4 = build 103 W's small objects only; [b103 W6] 500 and more = no cap, review B2 n2).
pub const SIZE_KEY: &str = "worldshadowsize";

/// [b103 W6] A tie whose box bottom lies more than this many m above the eased camera height casts nothing (engine
/// sunshadow/small.rs `tie_over`). W5 [C] (Aranos field 1500, `RAC_SUN_LOG_AT` on the glass corridor): the only casters on the
/// corridor's rays to the raised light were the Flying Lab's floating ties, box bottoms 57.3..85 over a floor at ~50 with the
/// camera at 53.3; they laid the corridor dark (mean luma 73.7, painted 112.9, PS2 98.6). The camera stands ~3 m above the hero's
/// feet, so the cut lies ~5.5 m above the floor the hero stands on: anything standing on the ground keeps its shadow (crates,
/// pillars, arches, buildings: their bottom is below the camera), an awning or canopy low over the ground too. What it loses:
/// a bridge, walkway or roof more than ~5.5 m above the hero casts nothing while the hero is below it (its shadow under the
/// raised light falls almost straight down, on the ground the hero walks); once the hero stands on it (or higher) it casts again;
/// the upper ties of a building stacked from several pieces stop casting while the hero is below them (the lowest piece's shadow
/// stays at the foot).
pub const ROOF_M: f32 = 2.5;
/// pc_options key (launcher knob): `ROOF_M` in m (0..200); `off` / `none` = no overhead rule (W2..W5's casters).
pub const ROOF_KEY: &str = "worldshadowroof";

fn roof_of(v: Option<&str>) -> f32 {
	let v = v.map(|v| v.trim().to_ascii_lowercase());
	match v.as_deref() {
		Some("off" | "none" | "no" | "false") => f32::INFINITY,
		Some(t) => t.parse::<f32>().ok().filter(|r| r.is_finite()).map_or(ROOF_M, |r| r.clamp(0.0, 200.0)),
		None => ROOF_M,
	}
}

fn small_of(v: Option<&str>, roof: f32) -> SmallCasters {
	match v.and_then(|v| v.trim().parse::<f32>().ok()).filter(|r| r.is_finite() && *r > 0.0 && *r < 500.0) {
		Some(r) => {
			let r = r.max(0.5);
			SmallCasters { tie: r, moby: r + MOBY_MARGIN, roof, terrain: false }
		}
		None => SmallCasters { roof, ..SMALL },
	}
}

/// [b103 W2] The lowest elevation (deg) of the light the ties and mobys cast from on a level without a painted sun. R&C2's key
/// light stands low (Oozla 0014 and Notak 0270 under 35 deg, raised to 35 by the engine), and its baked colours follow no one
/// sun (sun_fit.rs), so a building's shadow must stay near its foot: at 75 deg a 26 m arch throws 7 m instead of 37 m. [b103 W3] 60 deg
/// still laid Notak 0270's plaza in the arches' shadow (mean luma 35.5, painted 53.7, PS2 55.0); 75 deg: 50.8, no tour scene darker.
pub const RISE_DEG: f32 = 75.0;
/// pc_options key (launcher knob): `RISE_DEG` in degrees (35..85; 35 = the engine's own floor, build 103 W's light).
pub const RISE_KEY: &str = "worldshadowrise";

fn rise_of(v: Option<&str>) -> f32 {
	let deg = v.and_then(|v| v.trim().parse::<f32>().ok()).filter(|d| d.is_finite()).map_or(RISE_DEG, |d| d.clamp(35.0, 85.0));
	deg.to_radians().sin()
}

/// The lowest light elevation (sine) on `level` under `rule` (pure): 0 (the engine's floor) on a painted-sun level and under
/// `painted` (build 86's light), else `rise`.
pub fn min_rise(level: usize, rule: Rule, rise: f32) -> f32 {
	if matches!(rule, Rule::Painted | Rule::Off) || sky_sun(level).is_some() {
		0.0
	} else {
		rise
	}
}

/// `min_rise` with the player's options (`Looks::sun_min_rise`).
pub fn sun_min_rise(level: usize) -> f32 {
	let o = crate::options::get();
	min_rise(level, Rule::parse(o.extra_get(KEY)), rise_of(o.extra_get(RISE_KEY)))
}

/// [b103 W4] pc_options key (launcher knob): `0` / `off` = a wall facing away from the raised light takes the cast shadow again
/// (build 103 W3's picture); anything else = the face test (`face_test`).
pub const FACE_KEY: &str = "worldshadowface";

/// Whether a world surface facing away from the cascades' light skips the cast shadow on `level` (pure; `Looks::sun_face_test`):
/// exactly where the light is raised (`min_rise` > 0): there the light is not the one the level was painted from, so a wall facing
/// away from it is painted in its own shade already, yet stood in its own cast shadow (W3 [C]: Endako 0145's white cylinder mean
/// luma 40.0, painted 58.4, PS2 50.6; Barlow 0188's pillar face 75 vs 114). Painted-sun levels and `painted` keep their picture.
pub fn face_test(level: usize, rule: Rule, on: bool) -> bool {
	on && min_rise(level, rule, 1.0) > 0.0
}

/// `face_test` with the player's options.
pub fn sun_face_test(level: usize) -> bool {
	let o = crate::options::get();
	face_test(level, Rule::parse(o.extra_get(KEY)), face_on(o.extra_get(FACE_KEY)))
}

/// `worldshadowface`: off for `0` / `off` / `false` / `no` ([b103 W6] review B2 n4: `false` / `no` kept it on), else on.
fn face_on(v: Option<&str>) -> bool {
	!matches!(v.map(|v| v.trim().to_ascii_lowercase()).as_deref(), Some("0" | "off" | "false" | "no"))
}

/// Levels with a sky whose small objects do not cast: 21 the museum (indoor; its key light lies below the horizon anyway).
const NO_OBJECTS: [usize; 1] = [21];

/// Whether the world casts on `level` under `rule` (pure).
pub fn casts(level: usize, rule: Rule) -> bool {
	rule == Rule::All || (rule != Rule::Off && sky_sun(level).is_some())
}

/// `casts` with the player's option.
pub fn world_casts(level: usize) -> bool {
	casts(level, rule())
}

/// The small casters of `level` under `rule` (pure): None where the whole world casts or the rule is `painted`; the space and
/// sunless levels draw no cascades at all (`Looks::sunless`), so the answer does not matter there.
pub fn small_casters(level: usize, rule: Rule) -> Option<SmallCasters> {
	(rule == Rule::Objects && !casts(level, rule) && !NO_OBJECTS.contains(&level)).then_some(SMALL)
}

/// `small_casters` with the player's option (`Looks::sun_small_casters`).
pub fn sun_small_casters(level: usize) -> Option<SmallCasters> {
	let o = crate::options::get();
	small_casters(level, Rule::parse(o.extra_get(KEY))).map(|_| {
		let mut s = small_of(o.extra_get(SIZE_KEY), roof_of(o.extra_get(ROOF_KEY)));
		if level_cap_applies(o.extra_get(SIZE_KEY)) {
			if let Some(r) = level_cap(level) {
				s = SmallCasters { tie: r, moby: r + MOBY_MARGIN, ..s };
			}
		}
		s.terrain = terrain_on(level, o.extra_get(TERRAIN_KEY));
		s
	})
}

/// [b138 SH] Per-level tie radius cap (m) where the default "no cap" lays a hard dark block over ground the PS2 paints lit: 7 Siberius
/// [C: RAC_SUN_LOG_AT on states 0314 / 0315, b138\SH\runs]: the metal platforms stand beside the big ice pines (tie 196, sphere r 19.3, box
/// z 184..216 over a floor at 200; ties of r 28..32 also) whose shadow fell on them. A cap of 15 m lifts the block (mean luma 0314
/// 55.4 -> 70.9, 0315 95.0 -> 107.5; PS2 67.8 / 110.1; `worldshadows=off` 71.9 / 115.7) and keeps the hero's, mobys' and smaller ties' shadows.
/// `worldshadowsize` (the player's key) wins: [b139 SB, RV138 A-m1] any written value other than `auto` (the launcher writes `0` for
/// "No cap", a number for a cap); no line or `auto` (the launcher's "Default") keeps this cap.
const LEVEL_CAPS: [(usize, f32); 1] = [(7, 15.0)];

/// Whether the per-level cap applies under the player's `worldshadowsize` line (pure).
fn level_cap_applies(v: Option<&str>) -> bool {
	v.is_none_or(|v| v.trim().eq_ignore_ascii_case("auto"))
}

fn level_cap(level: usize) -> Option<f32> {
	LEVEL_CAPS.iter().find(|c| c.0 == level).map(|c| c.1)
}

/// Levels whose towers are world-batch geometry that must cast (b137 E): 3 Endako. Elsewhere the wall faces darkened what the PS2
/// paints lit (Todano 0550: the bridge under the cliff walls, mean luma 73.9 -> 63.8, PS2 80.8); `worldshadowterrain=all` tries them.
const TERRAIN_LEVELS: [usize; 1] = [3];

/// `worldshadowterrain`: `0` / `off` / `false` / `no` none, `all` every objects level, else `TERRAIN_LEVELS` (pure).
fn terrain_on(level: usize, v: Option<&str>) -> bool {
	match v.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
		Some("0" | "off" | "false" | "no") => false,
		Some("all") => true,
		_ => TERRAIN_LEVELS.contains(&level),
	}
}

/// [b137 E] pc_options key (launcher knob): the world batch's WALL faces cast on the objects levels (R74: Endako's towers are world
/// batch geometry and cast nothing); default only the `TERRAIN_LEVELS`, `all` every objects level, `0` / `off` = b103 W6's picture.
pub const TERRAIN_KEY: &str = "worldshadowterrain";

/// [b131 PFA] (level, elevation deg, azimuth deg from +x towards +y) of the sun disc the level's SKY paints, for Sun rays
/// (`Looks::rays_sun`). Fit `sky_sun_fit.rs` (output b131/PLANET/PFA/sky_sun_fit.txt, panoramas `sky_sheet_*.png`): the
/// sky shells rendered from the disc as they draw over each other, the disc = the highest local contrast (2.5 deg box over
/// the 12.5 deg box) and its luma-weighted centroid; every entry is a clear white disc in the panorama (peak luma >= 0.87,
/// contrast >= 0.24, <= 42 deg^2) and is seen in the emulated PS2 picture of the level. [b131 PFA2] Proof per row, two runs on the
/// b130 exe (b131/PLANET/PFA2, sheet `proof_sky.jpg`): (a) first person (pad L1) + a field-locked mouse pan, the native picture
/// next to the emulated PS2 picture (RAC2_PICTURE=gs) of the same feed: the disc at the same pixels in both (runs `cL`); (b) the
/// native free camera (pc_freecam.rs `c`) posed at the hero's head looking exactly at (az, el): the disc at the screen centre
/// (runs `fcL`), so the fit's direction is the disc the PS2 draws.
/// Before: the rays came from the key light (`rays_from_key`), on Aranos 2 from the painted-terrain sun at az 5 (`PAINTED`,
/// 162 deg from the disc: rays streamed from empty sky, review B86 m3). The sky shells keep a fixed orientation on R&C2
/// (`Looks::shell_angle` NONE) and the engine draws them in world axes, so a disc direction holds for the whole level.
/// [b132 D, corrected: was "the fog glow and cloud sun keep their light"] Sun rays, the fog glow (`volfog` phase) and the cloud /
/// sky-model sun all follow this disc (`post.rs disc_sun`); only the cast shadows and the shading keep `sky_sun` / the key light.
/// Proven: 0, 3, 4, 8, 12, 18 by (a) + (b). 14: (b) + its sky shells paint the same disc as level 12's (panoramas equal round the
/// disc, mean |diff| 0.4 / 255) and the arrival is indoor (no (a)). [b132 PFD] 7 Siberius: the fit's disc is behind the canyon walls
/// from fg1 0315 / 0317 (b131) and from the upper road (0319..0321); open at the lower base (0322, 0323): (b) free camera disc at the
/// screen centre from both, (a) fg1 0323 first person, disc centroid native az 140.4 el 29.7 / PS2 az 140.2 el 29.6 (b132/PLANET/PFD,
/// sheet `sib_proof.jpg`).
pub(crate) const SKY: [(usize, f32, f32); 8] = [(0, 36.4, 198.5), (3, 35.1, 289.2), (4, 53.6, 320.3), (7, 29.9, 140.5), (8, 46.4, 38.2), (12, 36.4, 198.1), (14, 36.4, 198.1), (18, 55.9, 133.9)];

/// The direction towards the sun disc level `level`'s sky paints (unit, Z up), None where the sky paints none (or no proof yet).
pub fn rays_sun(level: usize) -> Option<[f32; 3]> {
	SKY.iter().find(|p| p.0 == level).map(|&(_, el, az)| {
		let (e, a) = (el.to_radians(), az.to_radians());
		[e.cos() * a.cos(), e.cos() * a.sin(), e.sin()]
	})
}

/// [b131 PFA2] pc_options TEST key (no menu row, default off): `sundir=disc` turns the Enhanced sun (shadow direction, engine
/// `Looks::sky_sun` + `sky_key`) towards the sky disc on the levels whose key light stands far from it (`DISC_APART`; key light
/// vs disc: 7 Siberius 100 deg (in since b132 PFD, its disc proven), 8 Tabora 78 deg, 18 Damosel 84). The height follows today's rule (engine lighting.rs `sky_key`: the
/// higher of disc and key light, then `sun_min_rise`), the world-cast rule, shading and the approved water keep their light. For
/// the user's eye only: picture pair today vs `sundir=disc` (b131/PLANET/PFA2/tools/shadow_pair.ps1, 8 and 18); R&C1 turned its Enhanced
/// sun to the painted sun where they differ > 20 deg (`SKY_KEY`), R&C2 waits for the user's pick.
pub const SUNDIR_KEY: &str = "sundir";
pub(crate) const DISC_APART: [usize; 3] = [7, 8, 18];

/// The Enhanced sun of `level` (`Looks::sky_sun`): the painted sun, else with `disc` the sky disc on a `DISC_APART` level.
pub fn shadow_sun_of(level: usize, disc: bool) -> Option<[f32; 3]> {
	sky_sun(level).or_else(|| (disc && DISC_APART.contains(&level)).then(|| rays_sun(level)).flatten())
}

/// `shadow_sun_of` with the player's options (`sundir`).
pub fn shadow_sun(level: usize) -> Option<[f32; 3]> {
	shadow_sun_of(level, crate::options::get().extra_get(SUNDIR_KEY).is_some_and(|v| v.trim().eq_ignore_ascii_case("disc")))
}

/// The direction towards level `level`'s painted sun (unit, Z up), None where the world keeps mobys-only shadows.
pub fn sky_sun(level: usize) -> Option<[f32; 3]> {
	PAINTED.iter().find(|p| p.0 == level).map(|&(_, el, az)| {
		let (e, a) = (el.to_radians(), az.to_radians());
		[e.cos() * a.cos(), e.cos() * a.sin(), e.sin()]
	})
}

#[cfg(test)]
mod tests {
	#[test]
	fn painted_suns_are_unit_and_above_the_horizon() {
		for &(lv, el, az) in &super::PAINTED {
			let d = super::sky_sun(lv).unwrap();
			assert!(((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - 1.0).abs() < 1e-5, "level {lv}");
			assert!((d[2].asin().to_degrees() - el).abs() < 0.01 && (d[1].atan2(d[0]).to_degrees().rem_euclid(360.0) - az).abs() < 0.01, "level {lv}");
			assert!(el >= 35.0, "level {lv}: the engine casts from >= 35 deg");
			assert!(!(lv == 15 || crate::planet_fog::SPACE_SKY.contains(&lv)), "level {lv}: space / sunless levels cast no cascades");
		}
		assert!(super::sky_sun(1).is_none() && super::sky_sun(20).is_none(), "Oozla (unclear) and Yeedil (night) keep mobys only");
	}

	#[test]
	fn sky_discs_are_unit_and_high_and_never_in_space() {
		for &(lv, el, az) in &super::SKY {
			let d = super::rays_sun(lv).unwrap();
			assert!(((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - 1.0).abs() < 1e-5, "level {lv}");
			assert!((d[2].asin().to_degrees() - el).abs() < 0.01 && (d[1].atan2(d[0]).to_degrees().rem_euclid(360.0) - az).abs() < 0.01, "level {lv}");
			assert!(el > 5.0, "level {lv}: the rays need the sun above the horizon (post.rs sun_on_screen)");
			assert!(!(lv == 15 || crate::planet_fog::SPACE_SKY.contains(&lv)), "level {lv}: no sun disc in a space sky");
		}
		assert!(super::rays_sun(1).is_none() && super::rays_sun(20).is_none(), "storm and night skies paint no disc");
		assert!(super::SKY.windows(2).all(|w| w[0].0 < w[1].0), "one row per level, sorted");
	}

	#[test]
	fn the_disc_test_key_turns_only_the_far_levels() {
		use super::{shadow_sun_of, sky_sun, rays_sun, DISC_APART};
		for l in 0..32 {
			assert_eq!(shadow_sun_of(l, false), sky_sun(l), "level {l}: default = today's Enhanced sun");
		}
		assert_eq!(shadow_sun_of(14, true), sky_sun(14), "the painted sun wins");
		for &l in &DISC_APART {
			assert_eq!(shadow_sun_of(l, true), rays_sun(l), "level {l}: sundir=disc = the sky disc");
		}
		assert!(DISC_APART.iter().all(|&l| rays_sun(l).is_some()), "a level turned to the disc has a proven disc");
		assert_eq!(shadow_sun_of(3, true), None, "Endako: key light 21 deg from the disc, untouched");
		assert_eq!(shadow_sun_of(7, true), rays_sun(7), "Siberius: the disc proven in b132 (PFD), 100 deg from the key light");
		assert!(shadow_sun_of(7, false).is_none(), "Siberius default: today's key light");
	}

	#[test]
	fn the_rules_pick_the_casters() {
		use super::{casts, small_casters, Rule, SMALL};
		assert_eq!(Rule::parse(None), Rule::Objects);
		assert_eq!(Rule::parse(Some(" ALL ")), Rule::All);
		assert_eq!(Rule::parse(Some("painted")), Rule::Painted);
		assert_eq!(Rule::parse(Some("objects")), Rule::Objects);
		assert_eq!(Rule::parse(Some("junk")), Rule::Objects);
		for r in [Rule::Painted, Rule::Objects] {
			assert!(casts(14, r) && !casts(1, r) && !casts(19, r), "painted levels only cast the whole world");
		}
		assert!(casts(1, Rule::All) && casts(20, Rule::All) && casts(14, Rule::All), "worldshadows=all: every level");
		assert_eq!(small_casters(19, Rule::Objects), Some(SMALL), "Grelbin: the crates cast");
		assert_eq!(small_casters(1, Rule::Objects), Some(SMALL));
		assert_eq!(small_casters(14, Rule::Objects), None, "the whole world casts on Aranos 2");
		assert_eq!(small_casters(21, Rule::Objects), None, "the museum is indoor");
		assert!((0..32).all(|l| small_casters(l, Rule::Painted).is_none() && small_casters(l, Rule::All).is_none()), "build 86's rules unchanged");
		assert!(SMALL.tie > 0.0 && SMALL.moby > 0.0);
		let r = super::ROOF_M;
		assert_eq!(super::small_of(None, r), SMALL);
		assert_eq!(super::small_of(Some("x"), r), SMALL);
		assert_eq!(super::small_of(Some("0"), r), SMALL, "0 = no cap");
		assert_eq!(super::small_of(Some("-1"), r), SMALL);
		assert!(SMALL.tie == f32::INFINITY && SMALL.moby == f32::INFINITY, "R60: every tie and moby casts by default");
		assert_eq!(super::small_of(Some(" 2.5"), r), super::SmallCasters { tie: 2.5, moby: 3.5, roof: r, terrain: false });
		assert_eq!(super::small_of(Some("4"), f32::INFINITY), super::SmallCasters { tie: 4.0, moby: 5.0, roof: f32::INFINITY, terrain: false }, "build 103 W's rule");
		assert_eq!(super::small_of(Some("9999"), r), SMALL, "W6 (review n2): the top of the range = no cap, mobys of unknown size too");
		assert_eq!(super::small_of(Some("500"), r), SMALL);
		assert_eq!(super::small_of(Some("499"), r).moby, 500.0);
		assert_eq!(super::small_of(Some("0.1"), r).tie, 0.5);
		assert_eq!(Rule::parse(Some("off")), Rule::Off);
		for v in ["0", " NONE ", "false", "no"] {
			assert_eq!(Rule::parse(Some(v)), Rule::Off, "{v}: world shadows off (review B2 n3)");
		}
		assert!((0..32).all(|l| !casts(l, Rule::Off) && small_casters(l, Rule::Off).is_none()), "off: retail's mobys alone, the painted levels too");
		assert_eq!(super::min_rise(1, Rule::Off, 0.9), 0.0);
		assert!(!super::face_test(1, Rule::Off, true));
	}

	#[test]
	fn terrain_walls_cast_on_endako_only_by_default() {
		use super::terrain_on;
		assert!(terrain_on(3, None) && !terrain_on(1, None) && !terrain_on(16, Some("x")));
		assert!(terrain_on(1, Some(" ALL ")) && !terrain_on(3, Some("off")) && !terrain_on(3, Some("0")));
	}

	#[test]
	fn siberius_caps_the_tie_size_by_default() {
		use super::level_cap;
		assert_eq!(level_cap(7), Some(15.0));
		assert!(level_cap(3).is_none() && level_cap(1).is_none());
		use super::level_cap_applies as ap;
		assert!(ap(None) && ap(Some("auto")) && ap(Some(" AUTO ")), "no line / Default keeps the Siberius cap");
		assert!(!ap(Some("0")) && !ap(Some("16")) && !ap(Some("junk")), "a written No cap / number wins (RV138 A-m1)");
		assert_eq!(super::small_of(Some("auto"), 1.0).tie, f32::INFINITY);
	}

	#[test]
	fn the_light_rises_where_the_ties_cast() {
		use super::{min_rise, rise_of, Rule};
		let r = rise_of(None);
		assert!((r - 75f32.to_radians().sin()).abs() < 1e-6);
		assert!((rise_of(Some("10")) - 35f32.to_radians().sin()).abs() < 1e-6 && (rise_of(Some("90")) - 85f32.to_radians().sin()).abs() < 1e-6);
		assert_eq!(rise_of(Some("x")), r);
		assert_eq!(min_rise(1, Rule::Objects, r), r);
		assert_eq!(min_rise(1, Rule::All, r), r, "worldshadows=all: the same light");
		assert_eq!(min_rise(1, Rule::Painted, r), 0.0, "build 86's light");
		assert_eq!(min_rise(14, Rule::Objects, r), 0.0, "Aranos 2 keeps its painted sun");
		use super::face_test;
		assert!(face_test(1, Rule::Objects, true) && face_test(5, Rule::All, true), "the raised light: walls facing away keep their paint");
		assert!(!face_test(1, Rule::Objects, false), "worldshadowface=off: W3's picture");
		assert!(!face_test(14, Rule::Objects, true) && !face_test(1, Rule::Painted, true), "painted sun / build 86's light: unchanged");
		assert!(super::face_on(None) && super::face_on(Some("1")) && super::face_on(Some("on")));
		assert!(["0", "off", " OFF ", "false", "no"].iter().all(|v| !super::face_on(Some(v))), "review B2 n4");
	}

	#[test]
	fn the_overhead_rule_reads_its_knob() {
		use super::{roof_of, ROOF_M};
		assert_eq!(roof_of(None), ROOF_M);
		assert_eq!(roof_of(Some("x")), ROOF_M);
		assert_eq!(roof_of(Some(" 4 ")), 4.0);
		assert_eq!(roof_of(Some("-3")), 0.0);
		assert_eq!(roof_of(Some("1e9")), 200.0);
		assert!(["off", "none", "No", "false"].iter().all(|v| roof_of(Some(v)) == f32::INFINITY));
		assert!(super::SMALL.roof == ROOF_M && ROOF_M > 0.0 && ROOF_M < 5.0, "W5 [C]: Aranos' lowest overhead tie bottom 57.3 vs camera 53.3");
	}
}
