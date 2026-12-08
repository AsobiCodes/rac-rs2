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
pub const SMALL: SmallCasters = SmallCasters { tie: f32::INFINITY, moby: f32::INFINITY, roof: ROOF_M };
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
			SmallCasters { tie: r, moby: r + MOBY_MARGIN, roof }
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
	small_casters(level, Rule::parse(o.extra_get(KEY))).map(|_| small_of(o.extra_get(SIZE_KEY), roof_of(o.extra_get(ROOF_KEY))))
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
		assert_eq!(super::small_of(Some(" 2.5"), r), super::SmallCasters { tie: 2.5, moby: 3.5, roof: r });
		assert_eq!(super::small_of(Some("4"), f32::INFINITY), super::SmallCasters { tie: 4.0, moby: 5.0, roof: f32::INFINITY }, "build 103 W's rule");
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
