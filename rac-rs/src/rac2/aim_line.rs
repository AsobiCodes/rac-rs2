//! [b103 A] The reticle ring for EVERY weapon (ledger R46: "add the green rectile to every weapon"), and never a ring that lies.
//! What the ring means depends on the weapon in hand (`WEAPONS`, slot word 0x18c184; names as the Arsenal Mastery mods' `tiers_data`):
//! - `Ring::Centre`: the shot follows the ring. `aim_hero` (+ the Lancer spawn hooks of `aim_shot`) points the weapon's own retail aim
//!   at the point under the screen centre; the ring stays at the centre (build 58..102). Lancer / Heavy Lancer, Pulse Rifle: proven in
//!   pictures (b59 R stage 2).
//! - `Ring::Line`: the shot does NOT follow a redirected aim vector (b59 / b60 R find-out runs: Seeker kept retail's shots; [b139 AM] the
//!   Blitz Gun and Gravity Bomb now follow through the hero frame rows = `Ring::Centre`, the Minirocket Tube launches along the vector
//!   but homes on a target in its search cone and is listed `Centre` too), so nothing is redirected and the ring is drawn where the weapon's OWN retail aim line meets the world: from the gun height
//!   point along retail's aim vector 0x18a600 (the producer's last output; in strafe it is the hero's level heading, or the lock
//!   target's direction where retail turns it), cast with retail's segment test (`aim_point::line_point`), projected with the render
//!   camera (`omni_bind::camera_of`, the renderer's projection: `offset`). The game is not changed: the cast is undone bit for bit and
//!   the producer hook still declines (retail runs it). Homing shots (Seeker, RYNO II, Chopper) leave along that line and
//!   then steer on their own: the ring shows where they are launched.
//! - `Ring::Off`: no ring: thrown / lobbed weapons (retail's own landing marker for the Gravity Bomb; no trajectory model for the Bomb
//!   Glove, Bouncer, Lava Gun's falling stream), deployers (Synthenoid, Spiderbot, Mini-Turret, Decoy, Shield Charger, Hoverbomb mines
//!   that drive themselves), screen-wide (Zodiac), melee (Omniwrench, Walloper), the Visibomb's own first-person view, Clank Zapper.
//! Reticle aiming Off (`aim_shot::active()` false): nothing here runs; the RAM is byte-identical.

use crate::aim_point;
use crate::modcam_pose::V3;
use ee_oracle::cpu::Cpu;
use std::sync::atomic::{AtomicU32, Ordering};

/// What the ring means for one weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
	/// The shot follows the ring at the screen centre (`aim_shot::COVERED_ITEMS`).
	Centre,
	/// The ring sits where the weapon's own retail aim line meets the world.
	Line,
	/// No ring.
	Off,
}

/// (slot, ring, name, why) per weapon / gadget slot [C slots: `b79\mod\arsenal-mastery\tiers_data.luau`, held classes from the item
/// records +0x14 in states 0011 / 0316]. [C] = read in the code or seen in a find-out picture, [I] = inferred, the tour proves it.
pub const WEAPONS: [(u32, Ring, &str, &str); 25] = [
	(0x09, Ring::Off, "Clank Zapper", "zaps around Clank, no aim line [I]"),
	(0x0a, Ring::Off, "Omniwrench", "melee"),
	(0x0c, Ring::Off, "Bomb Glove", "lobbed (thrower class 0xa5a 0x3c6d10, the Gravity Bomb's 11.06 m signature [C]); no landing model"),
	(0x0e, Ring::Off, "Visibomb Gun", "the missile's own first-person view"),
	(0x10, Ring::Line, "Sheepinator", "straight beam forward [I]"),
	(0x11, Ring::Off, "Decoy Glove", "deployer"),
	(0x12, Ring::Line, "Tesla Claw", "straight stream forward [I]"),
	(0x16, Ring::Line, "Chopper", "blades leave forward, then home and return [I]"),
	(0x17, Ring::Centre, "Pulse Rifle", "follows the aim vector (b59 `pr_P1` vs `pr_Pb58`) [C]"),
	(0x18, Ring::Centre, "Seeker Gun", "[b137 M] leaves along the vector (climbs to the ring height, b59 `sk_P1`) then homes on its own target like R&C1's homing shots [I, tour]"),
	(0x19, Ring::Off, "Hoverbomb Gun", "the mine drives itself along the ground"),
	(0x1a, Ring::Centre, "Blitz Gun", "[b139 AM] the volley is built from the hero frame rows 0x18a5d0.. (held updater 0x3a89f0, third-person branch): `aim_frame` tilts them [C]"),
	(0x1b, Ring::Centre, "Minirocket Tube", "[b139 AM] rocket class 0x5da copies 0x18a600 (0x3af190) then steers; vector + frame tilt [C]"),
	(0x1c, Ring::Line, "Plasma Coil", "ball forward, arcs to near enemies [I]"),
	(0x1d, Ring::Off, "Lava Gun", "short falling stream: a far line point would lie about its reach [I]"),
	(0x1e, Ring::Centre, "Lancer / Heavy Lancer", "own spawn hooks (b58 `p3_lancer`, b59 `hl_P1`) [C]"),
	(0x1f, Ring::Off, "Synthenoid", "deployer"),
	(0x20, Ring::Off, "Spiderbot Glove", "deployer (own control)"),
	(0x25, Ring::Off, "Bouncer", "lobbed, bounces"),
	(0x29, Ring::Off, "Mini-Turret Glove", "deployer"),
	(0x2a, Ring::Centre, "Gravity Bomb / Mini-Nuke", "[b139 AM] the throw solver 0x37fc20 without a target builds its arc from the hero frame rows: `aim_frame` tilts them [C]"),
	(0x2b, Ring::Off, "Zodiac", "hits the whole screen"),
	(0x2c, Ring::Line, "RYNO II", "rockets leave forward, then home [I]"),
	(0x2d, Ring::Off, "Shield Charger", "a shield around the hero"),
	(0x35, Ring::Off, "Walloper", "melee"),
];

/// The ring of the weapon in slot `slot` (unknown slots: none).
pub fn ring_of(slot: u32) -> Ring {
	WEAPONS.iter().find(|w| w.0 == slot).map_or(Ring::Off, |w| w.1)
}

/// Offset of the world point `p` from the picture centre in units of half the picture HEIGHT (x right, y up), through a camera at `eye`
/// looking along `fwd` with `up` and the vertical tangent `tan_v` (the renderer's projection: `rac_engine::omni::draw_w2s::project`,
/// whose horizontal tangent is `tan_v` x the aspect, so the window aspect cancels). None behind the camera or for a bad camera.
/// Window pixel = (w / 2 + x * h / 2, h / 2 - y * h / 2).
pub fn offset(eye: V3, fwd: V3, up: V3, tan_v: f32, p: V3) -> Option<[f32; 2]> {
	let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
	let r = aim_point::unit(cross(fwd, up))?;
	let u = cross(r, fwd);
	let d = aim_point::sub(p, eye);
	let z = aim_point::dot(d, fwd);
	if !(z > 0.3) || !(tan_v > 0.0) {
		return None;
	}
	let o = [aim_point::dot(d, r) / (z * tan_v), aim_point::dot(d, u) / (z * tan_v)];
	o.iter().all(|x| x.is_finite()).then_some(o)
}

/// [b103 K3c] Metres along the weapon's line where the ring sits at most [I: the tour of build 103_1 showed Blitz blasts bursting about
/// this far from the hero (a vertical floor cast was tried: it put the ring lower still), while the world hit 20..60 m out put the ring at the feet or on the health bar]. A nearer world hit wins.
pub const REACH: f32 = 6.0;

/// `p` (the line's world hit) pulled back onto the line to `REACH` m from `from` when it is further out.
pub fn reach(from: V3, p: V3) -> V3 {
	let d = aim_point::sub(p, from);
	let l = aim_point::dot(d, d).sqrt();
	if l.is_finite() && l > REACH { aim_point::add(from, aim_point::mul(d, REACH / l)) } else { p }
}

/// The newest line point (world, f32 bits) and its field + 1 (0 = none). [b103 K3c] The point is kept, not its offset: the offset is
/// projected after the game field (`current`) with the camera the field ENDED with (the modern camera hand and its pitch / yaw are in by
/// then), not the camera the producer saw in the middle of the field (tour of 103_1: the ring sat at the feet with the camera pitched).
static AT: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static AT_FIELD: AtomicU32 = AtomicU32::new(0);
static N: AtomicU32 = AtomicU32::new(0);

/// Game thread, from the producer hook (`aim_hero::hook`) after the producer ran, while `aim_shot::active()` with a `Ring::Line` weapon in
/// hand: casts the weapon's retail aim line and keeps where it meets the world (at most `REACH` m out). Reads only (the cast is undone).
pub fn note(c: &mut Cpu, field: u32) {
	let Some(a) = aim_point::addrs(&c.mem.ram) else { return };
	let Some(who) = crate::modcam_who::find(&c.mem.ram, a.moby) else { return };
	let v = crate::disc_usa::va(crate::aim_shot::AIM_VEC);
	let Some(dir) = aim_point::unit([0u32, 4, 8].map(|k| f32::from_bits(c.mem.rd32(v + k)))) else { return };
	let from = [who.pos[0], who.pos[1], who.pos[2] + crate::aim_hero::GUN_Z];
	let Some(p) = aim_point::line_point(c, field, from, dir) else { return };
	let p = reach(from, p);
	for k in 0..3 {
		AT[k].store(p[k].to_bits(), Ordering::Relaxed);
	}
	AT_FIELD.store(field.wrapping_add(1), Ordering::Relaxed);
	let n = N.fetch_add(1, Ordering::Relaxed);
	if crate::aim_shot::log_on() && n % 8 == 0 && n < 4000 {
		eprintln!("rac2: aim line field {field} from {from:.2?} dir {dir:.3?} point {p:.2?}");
	}
}

/// The line ring's offset in `field`: the point noted in `field` or the field before, projected with the camera now in `ram` (else
/// none: the ring is not drawn rather than drawn stale).
pub fn current(field: u32, ram: &[u8]) -> Option<[f32; 2]> {
	if !fresh(AT_FIELD.load(Ordering::Relaxed), field) {
		return None;
	}
	let p = [0, 1, 2].map(|k| f32::from_bits(AT[k].load(Ordering::Relaxed)));
	let (eye, fwd, up, scalar) = crate::omni_bind::camera_of(ram)?;
	offset(eye, fwd, up, scalar * rac_engine::viewer::PROJ_Y_RATIO, p)
}

fn fresh(last: u32, field: u32) -> bool {
	last != 0 && field.wrapping_sub(last - 1) <= 1
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_centre_weapons_are_exactly_the_covered_ones_and_every_slot_is_listed_once() {
		let mut centre: Vec<u32> = WEAPONS.iter().filter(|w| w.1 == Ring::Centre).map(|w| w.0).collect();
		centre.sort();
		assert_eq!(centre, crate::aim_shot::COVERED_ITEMS.to_vec());
		let mut slots: Vec<u32> = WEAPONS.iter().map(|w| w.0).collect();
		slots.sort();
		slots.dedup();
		assert_eq!(slots.len(), WEAPONS.len());
		assert_eq!(ring_of(0x1a), Ring::Centre, "Blitz Gun [b139 AM]");
		assert_eq!(ring_of(0x2a), Ring::Centre, "Gravity Bomb [b139 AM]");
		assert_eq!(ring_of(0x0c), Ring::Off, "Bomb Glove: no model");
		assert_eq!(ring_of(0x77), Ring::Off, "unknown slot");
	}

	#[test]
	fn a_point_on_the_view_axis_is_the_centre_and_offsets_follow_the_tangent() {
		let (eye, fwd, up) = ([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
		let o = offset(eye, fwd, up, 0.5, [0.0, 10.0, 0.0]).unwrap();
		assert!(o[0].abs() < 1e-6 && o[1].abs() < 1e-6);
		// 10 m out, 2.5 m up with tan 0.5: half the half-height up; 5 m right: the full half-height right.
		let o = offset(eye, fwd, up, 0.5, [5.0, 10.0, 2.5]).unwrap();
		assert!((o[0] - 1.0).abs() < 1e-5 && (o[1] - 0.5).abs() < 1e-5, "{o:?}");
		assert!(offset(eye, fwd, up, 0.5, [0.0, -10.0, 0.0]).is_none(), "behind the camera");
		assert!(offset(eye, fwd, fwd, 0.5, [0.0, 10.0, 0.0]).is_none(), "up along the view: no camera");
	}

	#[test]
	fn the_offset_matches_the_renderers_projection_in_any_window() {
		let (eye, fwd, up, tan_v) = ([1.0, 2.0, 3.0], [0.6, 0.8, 0.0], [0.0, 0.0, 1.0], 0.42);
		let p = [9.0, 8.0, 5.0];
		let o = offset(eye, fwd, up, tan_v, p).unwrap();
		for (w, h) in [(1920.0f32, 1080.0f32), (3440.0, 1440.0), (1280.0, 800.0)] {
			let (px, front) = rac_engine::omni::draw_w2s::project(eye, fwd, up, tan_v, w, h, p);
			assert!(front);
			assert!((px[0] - (w / 2.0 + o[0] * h / 2.0)).abs() < 0.01 && (px[1] - (h / 2.0 - o[1] * h / 2.0)).abs() < 0.01, "{w}x{h}");
		}
	}

	#[test]
	fn a_far_hit_is_pulled_back_to_the_reach_and_a_near_one_stays() {
		let from = [1.0, 2.0, 3.0];
		let q = reach(from, [1.0, 62.0, 3.0]);
		assert!((q[1] - 2.0 - REACH).abs() < 1e-4 && q[0] == 1.0 && q[2] == 3.0, "{q:?}");
		assert_eq!(reach(from, [1.0, 6.0, 3.0]), [1.0, 6.0, 3.0]);
	}

	#[test]
	fn a_noted_offset_is_used_in_its_field_and_the_next_only() {
		assert!(!fresh(0, 0) && !fresh(0, 9));
		assert!(fresh(101, 100) && fresh(101, 101) && !fresh(101, 102));
	}
}
