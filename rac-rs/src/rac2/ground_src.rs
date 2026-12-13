//! [PC] Snow & sand sources of R&C2 (build 88 D3b): the game-neutral core lives in `rac_engine::ground_src`; this file maps R&C2's
//! blasts and mobys to it (`blast_kind`). [b103] R50: the Lava Gun stream melts the snow where it lands (`note` reads the stream's
//! end on the game thread, `game_field` hands it to the core as fires); R51: the Shield Charger / Tesla Barrier bubble ploughs a trench
//! as wide as itself (`note` reads the bubble, `game_field` sets `ground_feed::set_hero_r`).
pub use rac_engine::ground_src::*;
use std::collections::VecDeque;
use std::sync::Mutex;

/// [b103] R50 [C]: the Lava Gun stream moby (class 0x5c9, update 0x41ef38; rac2/notes_weapon_powers.md). Its pvars = `lw s2,
/// 0x68(moby)` (0x41ef88); the hit test is a sphere query of radius 0.5 around pvars+0x00 (0x41f2a8..0x41f2c0: a0 = s2 = the stream's
/// end), the stream length pvars+0x50 springs toward 10.0 while firing and toward 0 on release. PAL and USA share the class id.
pub const LAVA_STREAM: u16 = 0x5c9;
/// Below this stream length (m) the gun is not firing (the spring back to 0 after a release).
const LAVA_MIN_LEN: f32 = 0.5;
/// The stream's end must lie within this of the moby (m; the stream reaches 10.0): a farther or broken read is dropped.
const LAVA_REACH: f32 = 15.0;
/// Melt radius at the stream's end (m; the hit sphere is 0.5).
const LAVA_R: f32 = 0.6;
/// Points along the stream between the gun and its end (the low ones melt too where the stream skims the snow).
const LAVA_STEPS: usize = 4;

/// [b103] R51: the bubble classes. [C data] item record +0x14 (boot 0x239ba0 + id * 0xe0; the hit's attacker class,
/// rac2/notes_weapon_levels.md FUN_002ae4e0; it reads 0x5c9 for the Lava Gun 29 = the stream above): Shield Charger 45 = 0xa5c,
/// Tesla Barrier 77 / Mega 107 / Ultra 108 = 0x1192. [C b135 W3] that this class is NOT the drawn bubble: the only 0xa5c record is the held glove (r 0.35, update 0x3bc230 on
/// level 7: sound voice + crackle sprites, no dome), so `bubbles` reads nothing and the hero's normal trench stays; the dome (seen in the
/// b134 pictures round Ratchet for 120+ fields) is code-drawn from a state not found in 3 PAL tries [?] (notes_wfx_w3.md "W3").
pub const SHIELD: [u16; 2] = [0xa5c, 0x1192];
/// A bubble's sphere radius (m) outside this range is not a bubble read.
const SHIELD_R: [f32; 2] = [0.5, 3.0];
/// The bubble's centre must lie within this of the hero (m, horizontal).
const SHIELD_NEAR: f32 = 1.5;

/// One field's stream ends (gun position, end) and bubbles (centre, sphere radius).
#[derive(Default)]
struct Noted {
	streams: Vec<([f32; 3], [f32; 3])>,
	bubbles: Vec<([f32; 3], f32)>,
}
type Streams = Vec<([f32; 3], [f32; 3])>;
static FIELDS: Mutex<VecDeque<(u64, Noted)>> = Mutex::new(VecDeque::new());
const KEEP: usize = 8;

fn rd_u32(ram: &[u8], a: u32) -> Option<u32> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn rd_f32(ram: &[u8], a: u32) -> Option<f32> {
	rd_u32(ram, a).map(f32::from_bits).filter(|v| v.is_finite())
}

/// The firing Lava Gun streams among `mobies` (record, class, position): (gun position, stream end).
pub fn lava_streams(ram: &[u8], mobies: impl Iterator<Item = (u32, u16, [f32; 3])>) -> Streams {
	let mut out = Vec::new();
	for (addr, class, pos) in mobies {
		if class != LAVA_STREAM {
			continue;
		}
		let Some(pv) = rd_u32(ram, addr.wrapping_add(0x68)).filter(|&p| p != 0) else { continue };
		let (Some(x), Some(y), Some(z), Some(len)) = (rd_f32(ram, pv), rd_f32(ram, pv + 4), rd_f32(ram, pv + 8), rd_f32(ram, pv + 0x50)) else { continue };
		let d2 = (x - pos[0]).powi(2) + (y - pos[1]).powi(2) + (z - pos[2]).powi(2);
		if len >= LAVA_MIN_LEN && d2 <= LAVA_REACH * LAVA_REACH {
			out.push((pos, [x, y, z]));
		}
	}
	out
}

fn class_of(ram: &[u8], addr: u32) -> u16 {
	let a = (addr & 0x01ff_ffff) as usize + 0xaa;
	ram.get(a..a + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

/// The shield bubbles among `mobies` (record, class, position): (centre, sphere radius = word +0xc / 1024, as scene.rs `movers`).
pub fn bubbles(ram: &[u8], mobies: impl Iterator<Item = (u32, u16, [f32; 3])>) -> Vec<([f32; 3], f32)> {
	let mut out = Vec::new();
	for (addr, class, pos) in mobies {
		if !SHIELD.contains(&class) {
			continue;
		}
		if let Some(r) = rd_f32(ram, addr.wrapping_add(0xc)).map(|w| w / 1024.0).filter(|r| (SHIELD_R[0]..=SHIELD_R[1]).contains(r)) {
			out.push((pos, r));
		}
	}
	out
}

/// The bubble's radius at the hero's feet (m; 0 = no bubble around the hero): the sphere's horizontal radius at the hero's height.
pub fn bubble_r(hero: [f32; 3], bubbles: &[([f32; 3], f32)]) -> f32 {
	let mut best = 0.0f32;
	for &(c, r) in bubbles {
		let d2 = (c[0] - hero[0]).powi(2) + (c[1] - hero[1]).powi(2);
		let dz = c[2] - hero[2];
		if d2 <= SHIELD_NEAR * SHIELD_NEAR && dz.abs() < r {
			best = best.max((r * r - dz * dz).sqrt());
		}
	}
	best
}

/// After a field (host/game.rs, game thread, with the scene's mobies): keeps this field's Lava Gun streams and shield bubbles while
/// Snow & sand is on.
pub fn note(field: u64, ram: &[u8], mobies: &[crate::scene::Moby]) {
	let lvl = rac_engine::snow_option::level();
	let mut n = Noted::default();
	if lvl > 0 {
		let it = || mobies.iter().map(|m| (m.addr, class_of(ram, m.addr), m.pos));
		if rac_engine::ground_tune::get().snow_melt {
			n.streams = lava_streams(ram, it());
		}
		n.bubbles = bubbles(ram, it());
	}
	let mut q = FIELDS.lock().unwrap_or_else(|e| e.into_inner());
	q.retain(|e| e.0 < field);
	if !(n.streams.is_empty() && n.bubbles.is_empty()) {
		q.push_back((field, n));
	}
	while q.len() > KEEP {
		q.pop_front();
	}
}

/// The fires of `field`'s streams and the bubble radius around `hero` (only that field's: a stream released or a bubble gone ends at
/// once).
fn of_field(field: u64, hero: Option<[f32; 3]>) -> (Vec<Fire>, f32) {
	let q = FIELDS.lock().unwrap_or_else(|e| e.into_inner());
	let Some((_, n)) = q.iter().find(|e| e.0 == field) else { return (Vec::new(), 0.0) };
	(stream_fires(&n.streams), hero.map_or(0.0, |h| bubble_r(h, &n.bubbles)))
}

/// Melt points of the streams: the end at `LAVA_R`, and `LAVA_STEPS` points from the gun to the end (the core melts only the ones
/// within its fire reach over listed snow).
pub fn stream_fires(s: &[([f32; 3], [f32; 3])]) -> Vec<Fire> {
	let mut v = Vec::new();
	for &(a, b) in s {
		for k in 1..LAVA_STEPS {
			let t = k as f32 / LAVA_STEPS as f32;
			v.push(Fire { at: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t], r: LAVA_R * 0.6 });
		}
		v.push(Fire { at: b, r: LAVA_R });
	}
	v
}

/// One field of R&C2: the mobys the game drew and the hero go to the core with the listed ground of the engine's scene.
pub fn game_field(g: &rac_engine::viewer::Gpu, scene: &crate::scene::Scene) {
	let hero = scene.hero_group.first().map(|h| [h[0], h[1], h[2]]);
	let (fires, mut hero_r) = of_field(scene.field, hero);
	if let (0.0, Some(h), Some(b)) = (hero_r, hero, crate::wfx_shield::bubble()) {
		hero_r = bubble_r(h, &[b]); // [b137 S] R51: the bubble as the game draws it (wfx_shield.rs: its water-program batches)
	}
	crate::wfx_shield::publish(scene.field, &scene.movers, hero); // [b137 S] R66: the Enhanced shield's frame
	rac_engine::ground_feed::set_hero_r(hero_r);
	let inp = Inputs { hero, movers: &scene.movers, fires: &fires, no_ground: !g.has_ground(), ..Inputs::default() };
	field_open(scene.level as u32, scene.field, &inp, &|p| g.ground_under(p), &|p| g.ground_under_open(p));
}

#[cfg(test)]
mod tests {
	use super::*;

	fn put(ram: &mut [u8], a: u32, w: u32) {
		ram[a as usize..a as usize + 4].copy_from_slice(&w.to_le_bytes());
	}

	#[test]
	fn the_lava_stream_end_is_read_from_its_pvars() {
		let mut ram = vec![0u8; 0x10000];
		let (moby, pv) = (0x1000u32, 0x2000u32);
		put(&mut ram, moby + 0x68, pv);
		for (i, v) in [3.0f32, 4.0, 1.0].iter().enumerate() {
			put(&mut ram, pv + 4 * i as u32, v.to_bits());
		}
		put(&mut ram, pv + 0x50, 10.0f32.to_bits());
		let gun = [0.0, 0.0, 1.5];
		assert_eq!(lava_streams(&ram, [(moby, LAVA_STREAM, gun)].into_iter()), vec![(gun, [3.0, 4.0, 1.0])]);
		assert!(lava_streams(&ram, [(moby, 0x5da, gun)].into_iter()).is_empty(), "another class");
		assert!(lava_streams(&ram, [(moby, LAVA_STREAM, [40.0, 0.0, 0.0])].into_iter()).is_empty(), "end too far from the gun");
		put(&mut ram, pv + 0x50, 0.2f32.to_bits());
		assert!(lava_streams(&ram, [(moby, LAVA_STREAM, gun)].into_iter()).is_empty(), "released: not firing");
		put(&mut ram, pv + 0x50, 10.0f32.to_bits());
		put(&mut ram, pv, f32::NAN.to_bits());
		assert!(lava_streams(&ram, [(moby, LAVA_STREAM, gun)].into_iter()).is_empty(), "a broken read");
		put(&mut ram, moby + 0x68, 0);
		assert!(lava_streams(&ram, [(moby, LAVA_STREAM, gun)].into_iter()).is_empty(), "no pvars");
	}

	#[test]
	fn a_shield_bubble_around_the_hero_gives_its_width_at_the_feet() {
		let mut ram = vec![0u8; 0x4000];
		put(&mut ram, 0x1000 + 0xc, (1.25f32 * 1024.0).to_bits());
		put(&mut ram, 0x2000 + 0xc, (40.0f32 * 1024.0).to_bits());
		let b = bubbles(&ram, [(0x1000, SHIELD[0], [0.0, 0.0, 0.75]), (0x2000, SHIELD[1], [0.0; 3]), (0x1000, 0x5c9, [0.0; 3])].into_iter());
		assert_eq!(b, vec![([0.0, 0.0, 0.75], 1.25)], "a bubble class with a bubble-sized sphere only");
		assert!((bubble_r([0.2, 0.0, 0.0], &b) - 1.0).abs() < 1e-5, "1.25 m sphere 0.75 m above the feet = 1.0 m at the ground");
		assert_eq!(bubble_r([5.0, 0.0, 0.0], &b), 0.0, "someone else's bubble");
		assert_eq!(bubble_r([0.0, 0.0, 3.0], &b), 0.0, "the hero above it");
	}

	#[test]
	fn a_stream_melts_at_its_end_and_along_it() {
		let f = stream_fires(&[([0.0, 0.0, 2.0], [4.0, 0.0, 0.0])]);
		assert_eq!(f.len(), LAVA_STEPS);
		assert_eq!(f.last(), Some(&Fire { at: [4.0, 0.0, 0.0], r: LAVA_R }));
		assert_eq!(f[1].at, [2.0, 0.0, 1.0]);
	}
}
