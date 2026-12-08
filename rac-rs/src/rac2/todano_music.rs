//! [PC] b86 T3 (user 2026-11-30: "the 'Megacorp Armory Interior' track that's supposed to be played on Planet Todano whenever
//! entering the weapons facility"): a fix of a RETAIL bug. Nothing in level 12 (Todano) ever requests track 4 `rc2_l12_interior`
//! [C: b86\handoff_T.md Part 2: the music request function `music_request(track, cue)` (PAL 0x334a48, USA 0x333b70) has 10 call
//! sites, all of them warp pads, the Electrolyzer and the Infiltrator; the writers of the request word 0x1a6464 are init, that
//! function, stop-all and the update], on both discs (the USA v2.00 level has the same ten sites and the same audio tables).
//!
//! What this does, once per field after the game's field (host/game.rs): while the hero is inside the facility (two boxes, below)
//! and the exterior track plays and nothing is pending, it writes the request word = 4 and the cue word = 0xffff; retail's own
//! music update (cue -1 = fade the current track out, then start the request's intro entries 4 / 5, loop 6 / 7) does the rest. Back
//! outside (current 4) it requests 0 the same way. It never acts while a request is pending, nor while track 10 (Electrolyzer bed)
//! or 29 (Infiltrator hacking bed) plays; the Infiltrator saves "request, else current" and restores it afterwards, so the interior
//! track comes back by itself. Outside level 12, and with `todano_music=retail` (or `off`, `0`) in pc_options, nothing is written.
//!
//! The facility volume is [I]: two boxes drawn from the fg1 states' hero positions (8 inside, 12 outside, handoff Part 2). The
//! gameplay header's 0x51 volume records (b86 Part 3 check) hold no one box around the facility, so they are not used.
use crate::disc_usa;

/// The pc_options key (default on).
pub const KEY: &str = "todano_music";
/// Todano's level word.
const LEVEL_TODANO: i32 = 12;
/// Music track numbers: the exterior, the interior, the Electrolyzer bed, the Infiltrator hacking bed.
const EXTERIOR: u16 = 0;
const INTERIOR: u16 = 4;
const ELECTROLYZER: u16 = 10;
const INFILTRATOR: u16 = 29;
/// A request word / cue word with nothing pending.
const NONE: u16 = 0xffff;

/// PAL addresses of the words used (boot data; USA through `disc_usa::va`).
const LEVEL: u32 = 0x1a7a78;
const HERO: u32 = 0x189f20;
const REQUEST: u32 = 0x1a6464;
const CUE: u32 = 0x1a6466;
const CURRENT: u32 = 0x1a6470;

/// The facility: the lower floor and the upper exit corridor (x, y, z ranges), [I] from the hero positions of fg1 0559..0576
/// (inside) against 0547..0558 and 0577 (outside); a single box does not separate them (0557 is outside between inside points).
const BOXES: [([f32; 2], [f32; 2], [f32; 2]); 2] = [
	([130.0, 215.0], [160.0, 270.0], [138.0, 153.0]),
	([228.0, 250.0], [180.0, 212.0], [160.0, 175.0]),
];

/// Whether `p` lies in the facility.
pub fn in_volume(p: [f32; 3]) -> bool {
	let within = |v: f32, r: [f32; 2]| v >= r[0] && v <= r[1];
	BOXES.iter().any(|(x, y, z)| within(p[0], *x) && within(p[1], *y) && within(p[2], *z))
}

/// The request to make: Some(track) when the music should change now.
pub fn want(inside: bool, current: u16, request: u16) -> Option<u16> {
	if request != NONE || current == ELECTROLYZER || current == INFILTRATOR {
		return None;
	}
	match (inside, current) {
		(true, EXTERIOR) => Some(INTERIOR),
		(false, INTERIOR) => Some(EXTERIOR),
		_ => None,
	}
}

/// `todano_music=retail|off|0|false` in pc_options switches the fix off.
pub fn enabled(o: &rac_engine::pcopts::PcOptions) -> bool {
	!o.extra_get(KEY).is_some_and(|v| ["retail", "off", "0", "false", "no"].iter().any(|k| v.trim().eq_ignore_ascii_case(k)))
}

/// The addresses of this disc.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Words {
	level: u32,
	hero: u32,
	request: u32,
	cue: u32,
	current: u32,
}

impl Words {
	#[cfg(test)]
	fn pal() -> Words {
		Words { level: LEVEL, hero: HERO, request: REQUEST, cue: CUE, current: CURRENT }
	}
	fn here() -> Words {
		Words {
			level: disc_usa::va(LEVEL),
			hero: disc_usa::va(HERO),
			request: disc_usa::va(REQUEST),
			cue: disc_usa::va(CUE),
			current: disc_usa::va(CURRENT),
		}
	}
}

fn rd16(ram: &[u8], a: u32) -> Option<u16> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

fn wr16(ram: &mut [u8], a: u32, v: u16) {
	let a = (a & 0x01ff_ffff) as usize;
	if let Some(b) = ram.get_mut(a..a + 2) {
		b.copy_from_slice(&v.to_le_bytes());
	}
}

/// [b87 R2, review86 B m2] Fields the hero must stay outside the boxes before the exterior track is requested: box 1 has 6..8 m of
/// headroom over the floor, so a double jump or a lift would otherwise fade the interior track out for ~10 s.
const OUTSIDE_HOLD: u32 = 120;

/// One field's step on a RAM image with `w`'s addresses; the track written, None when nothing was. `out` counts the fields the hero has
/// been outside the boxes in a row (the caller keeps it between fields).
fn step(ram: &mut [u8], w: &Words, out: &mut u32) -> Option<u16> {
	if rd32(ram, w.level)? as i32 != LEVEL_TODANO {
		return None;
	}
	let pos = [0, 4, 8].map(|o| rd32(ram, w.hero + o).map_or(f32::NAN, f32::from_bits));
	if pos.iter().any(|v| !v.is_finite()) {
		return None;
	}
	let inside = in_volume(pos);
	*out = if inside { 0 } else { out.saturating_add(1) };
	let current = rd16(ram, w.current)?;
	// [b88, gate of build 87] The hold only delays LEAVING (the interior track plays): build 87 counted the first OUTSIDE_HOLD fields after
	// arriving on Todano (or a load) as inside, so the exterior track faded into the interior one and ~2 s later back (lv12 RAM hash).
	let track = want(inside || (current == INTERIOR && *out < OUTSIDE_HOLD), current, rd16(ram, w.request)?)?;
	wr16(ram, w.request, track);
	wr16(ram, w.cue, NONE);
	Some(track)
}

/// Fields outside the boxes in a row (game thread only).
static OUTSIDE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Game thread, once per field after the game's field (host/game.rs). Nothing outside level 12 and nothing with the option off.
pub fn after_field(ram: &mut [u8]) {
	use std::sync::atomic::Ordering::Relaxed;
	// [b87 R2, review86 B m1] Both discs: Todano's code must be the program in RAM. Retail writes the level word when a load BEGINS, and
	// the departed program runs the whole ship flight (or a card load of a Todano save runs in the front end); the hero position and the
	// current track then belong to another program (USA also: disc_usa.rs `rescope`).
	if crate::omni_bind::program_in_ram(ram) != Some(LEVEL_TODANO) {
		OUTSIDE.store(0, Relaxed);
		return;
	}
	if rd32(ram, disc_usa::va(LEVEL)).is_none_or(|l| l as i32 != LEVEL_TODANO) || !enabled(&crate::options::get()) {
		return;
	}
	let mut out = OUTSIDE.load(Relaxed);
	let t = step(ram, &Words::here(), &mut out);
	OUTSIDE.store(out, Relaxed);
	if let Some(t) = t {
		if std::env::var_os("RAC2_LOG").is_some() {
			eprintln!("rac2: todano music: request track {t} (hero {} the facility)", if t == INTERIOR { "in" } else { "left" });
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn ram_with(w: &Words, level: i32, pos: [f32; 3], current: u16, request: u16) -> Vec<u8> {
		let mut ram = vec![0u8; 0x20_0000];
		ram[w.level as usize..w.level as usize + 4].copy_from_slice(&level.to_le_bytes());
		for (i, v) in pos.iter().enumerate() {
			let a = w.hero as usize + 4 * i;
			ram[a..a + 4].copy_from_slice(&v.to_le_bytes());
		}
		wr16(&mut ram, w.current, current);
		wr16(&mut ram, w.request, request);
		wr16(&mut ram, w.cue, 7);
		ram
	}

	#[test]
	fn the_eight_inside_and_twelve_outside_positions() {
		let inside = [
			[140.5, 256.6, 145.0],
			[156.4, 220.5, 145.0],
			[147.8, 179.8, 147.8],
			[157.3, 188.6, 145.0],
			[178.3, 182.9, 145.5],
			[199.0, 170.5, 146.5],
			[237.8, 195.1, 165.9],
			[237.2, 197.8, 165.9],
		];
		let outside = [
			[419.8, 319.7, 102.7],
			[285.0, 200.0, 133.0],
			[352.0, 200.0, 138.0],
			[297.0, 225.6, 163.0],
			[264.9, 214.8, 162.7],
			[226.7, 225.9, 158.9],
			[191.4, 222.3, 158.6],
			[182.7, 253.7, 157.8],
			[342.7, 113.8, 137.0],
		];
		assert!(inside.iter().all(|p| in_volume(*p)), "every inside position is in");
		assert!(outside.iter().all(|p| !in_volume(*p)), "no outside position is in");
	}

	#[test]
	fn requests_only_while_idle_and_not_over_the_beds() {
		assert_eq!(want(true, 0, NONE), Some(4));
		assert_eq!(want(true, 4, NONE), None, "already the interior");
		assert_eq!(want(false, 4, NONE), Some(0));
		assert_eq!(want(false, 0, NONE), None);
		assert_eq!(want(true, 0, 8), None, "a request is pending");
		assert_eq!(want(true, 10, NONE), None, "Electrolyzer bed");
		assert_eq!(want(true, 29, NONE), None, "Infiltrator bed");
		assert_eq!(want(false, 29, NONE), None);
		assert_eq!(want(true, 8, NONE), None, "a cue track is none of ours");
		assert_eq!(want(true, NONE, NONE), None, "silence");
	}

	#[test]
	fn the_step_writes_request_and_cue_only_on_level_12() {
		let w = Words::pal();
		let mut ram = ram_with(&w, 12, [157.3, 188.6, 145.0], 0, NONE);
		assert_eq!(step(&mut ram, &w, &mut 0), Some(4));
		assert_eq!((rd16(&ram, w.request), rd16(&ram, w.cue)), (Some(4), Some(NONE)));
		assert_eq!(step(&mut ram, &w, &mut 0), None, "the request is pending now");
		let mut other = ram_with(&w, 11, [157.3, 188.6, 145.0], 0, NONE);
		assert_eq!(step(&mut other, &w, &mut 0), None);
		assert_eq!((rd16(&other, w.request), rd16(&other, w.cue)), (Some(NONE), Some(7)), "nothing written");
		let mut out = ram_with(&w, 12, [297.0, 225.6, 163.0], 4, NONE);
		assert_eq!(step(&mut out, &w, &mut OUTSIDE_HOLD), Some(0));
		let mut nan = ram_with(&w, 12, [f32::NAN, 0.0, 0.0], 0, NONE);
		assert_eq!(step(&mut nan, &w, &mut 0), None);
	}

	/// [b87 R2] A jump above box 1 (current 4, hero outside for a few fields) keeps the interior track; only a long stay outside leaves.
	#[test]
	fn a_short_trip_above_the_floor_keeps_the_interior_track() {
		let w = Words::pal();
		let mut ram = ram_with(&w, 12, [157.3, 188.6, 160.0], 4, NONE);
		let mut out = 0;
		for _ in 0..OUTSIDE_HOLD - 1 {
			assert_eq!(step(&mut ram, &w, &mut out), None);
		}
		assert_eq!(step(&mut ram, &w, &mut out), Some(0), "the {OUTSIDE_HOLD}th field outside leaves");
		let mut back = ram_with(&w, 12, [157.3, 188.6, 145.0], 4, NONE);
		out = 100;
		assert_eq!(step(&mut back, &w, &mut out), None);
		assert_eq!(out, 0, "inside again resets the count");
	}

	/// [b88, build 87 gate lv12] Arriving on Todano outside (exterior track, count 0) must not ask for the interior track: the hold
	/// only delays leaving it. Build 87 faded to the facility track at the landing pad and back about 2 s later.
	#[test]
	fn arriving_outside_keeps_the_exterior_track() {
		let w = Words::pal();
		let mut ram = ram_with(&w, 12, [419.8, 319.7, 102.7], 0, NONE);
		let mut out = 0;
		for _ in 0..OUTSIDE_HOLD + 5 {
			assert_eq!(step(&mut ram, &w, &mut out), None);
		}
		assert_eq!((rd16(&ram, w.request), rd16(&ram, w.cue)), (Some(NONE), Some(7)), "nothing written");
	}

	#[test]
	fn usa_words_are_shifted_and_the_same_logic_holds() {
		let w = Words { level: LEVEL - 0x80, hero: HERO - 0x80, request: REQUEST - 0x80, cue: CUE - 0x80, current: CURRENT - 0x80 };
		let mut ram = ram_with(&w, 12, [237.5, 196.0, 165.9], 0, NONE);
		assert_eq!(step(&mut ram, &w, &mut 0), Some(4));
		assert_eq!(rd16(&ram, w.request), Some(4));
		assert_eq!(rd16(&ram, REQUEST), Some(0), "the PAL word is untouched");
	}

	#[test]
	fn the_option_key_turns_it_off() {
		let mut o = rac_engine::pcopts::PcOptions::default();
		assert!(enabled(&o));
		for v in ["retail", "OFF", "0", "false"] {
			o.extra_set(KEY, Some(v.to_string()));
			assert!(!enabled(&o), "{v}");
		}
		o.extra_set(KEY, Some("on".to_string()));
		assert!(enabled(&o));
	}
}
