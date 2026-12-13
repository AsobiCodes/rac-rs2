//! [b127 P4] Strafe Lock-on (port of R&C1's strafe lock: `rac1/retail/aim.rs strafe_lock`, `aim/lock.rs strafe_numbers`; parity row 4).
//! While Reticle aiming acts (`aim_shot::active`) with a covered weapon (Lancer, Heavy Lancer, Pulse Rifle) and the Lock-on row is On (or
//! Auto with a controller), the aim point is the nearest live enemy inside a cone about the reticle line instead of the point under the
//! circle: the hero's aim vector (`aim_hero`) and the Lancer spawns (`aim_shot::window`, which also hands the target over as retail's own
//! lock argument a2) aim at it, and the circle moves onto it, red (`aim_shot::after_field`, `aim_reticle`). No target: everything as
//! without Lock-on. Lock-on Off (or Auto on keyboard and mouse, or strength 0 %): `point` is `aim_point::point`, nothing more runs, the
//! game is build 126's.
//!
//! Retail facts (PAL Aranos, `./rac2\notes_aim.md` "Build 127 P4"): retail's own target search (0x3265d0, called by the held
//! Lancer updater through 0x326dc0) takes a moby when its slot byte +0x20 is live, +0x31 (visible) != 0, its target record (moby +0x34
//! bit 0x20, record = first word of pvars +0x68) holds health > 0 and its class header (+0x24) has kind 5 at +0x46 [C]; its aim point is
//! the position +0x10 raised by the record's +0x10 [C]. The search's list (0x1fad20 on Aranos) is per level, so this module walks the
//! moby table instead (`Addrs::moby` cells: start, end, end of the spawned records, stride 0x100), with the same tests. Crates (retail's
//! Lancer search also takes classes 0x1f4..0x21c) are left out [I: the row text promises enemies]. The moby layout is the same on PAL,
//! [b128 RV127_B n3] Retail's 0x3265d0 also rotates the record's +0x10 lift by the moby basis (m+0xe0) when [0x1b9070] or [0x18a1e8] is
//! set; `lockable` always adds the lift to z (the ring and retail's own bolt can differ by the lift there) [C, not modelled].
//! USA and JP [I: `modcam_who` / `omni_dyn` read the same offsets on every disc]; no fixed RAM address is used here.

use crate::aim_point::{self, dot, sub, unit};
use crate::modcam_pose::V3;
use ee_oracle::cpu::Cpu;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Reach (m) [C]: the Lancer spawn's own auto-aim call passes 30.0 as its range (`notes_aim.md`, spawn branch 3).
pub const REACH: f32 = 30.0;
/// The full cone's half angle (rad) at 100 %: R&C1's wide lock-on cone (`LockOn::wide`, 0.3491 = 20 deg); retail R&C2's auto-aim cone in
/// the Lancer spawn is 0.3486 [C].
pub const CONE: f32 = 0.3491;
/// Targets nearer than this to the gun are not taken (the hero's own surroundings; retail's search skips under 0.1).
const MIN_DIST: f32 = 1.0;
/// The line of sight counts as clear when the first contact is no more than this short of the target's point (m) [I: the target's own
/// body is hit first, R&C2 enemies are up to about 2 m round].
const SIGHT_SLACK: f32 = 2.5;

/// The search numbers at Lock-on strength `pct`: None at 0 % (no lock, as Off); the cone scaled by `pct` / 100 (100 = `CONE` bit for bit).
pub fn numbers(pct: u8) -> Option<(f32, f32)> {
	match pct {
		0 => None,
		100.. => Some((REACH, CONE)),
		p => Some((REACH, CONE * p as f32 / 100.0)),
	}
}

/// The Lock-on decision (R&C1 `camopts::lockon_decide`): 1 On, 2 Off, else Auto = on unless the keyboard / mouse is in use.
pub fn decide(mode: u8, keyboard: bool) -> bool {
	match mode {
		1 => true,
		2 => false,
		_ => !keyboard,
	}
}

/// Lock-on acts now (options file + the input device): the cone, or None.
fn now() -> Option<(f32, f32)> {
	if std::env::var_os("RAC2_LOCKON").is_some_and(|v| v == "0") {
		return None;
	}
	let o = crate::options::get();
	decide(o.lockon_mode(), crate::pc_prompts::keyboard_in_use()).then(|| numbers(o.lockon_strength_pct())).flatten()
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	let a = a as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn rdf(ram: &[u8], a: u32) -> Option<f32> {
	rd32(ram, a).map(f32::from_bits).filter(|x| x.is_finite())
}

/// The lock-on point of the moby at `m` when retail's target search would take it (module text), else None.
pub fn lockable(ram: &[u8], m: u32) -> Option<V3> {
	let b = |o: u32| ram.get((m + o) as usize).copied();
	if b(0x20)? >= 0xfd || b(0x31)? == 0 || rd32(ram, m + 0x34)? & 0x20 == 0 {
		return None;
	}
	let rec = rd32(ram, rd32(ram, m + 0x68)? & 0x01ff_ffff)? & 0x01ff_ffff;
	if rec == 0 || !(rdf(ram, rec)? > 0.0) {
		return None;
	}
	let head = rd32(ram, m + 0x24)? & 0x01ff_ffff;
	if head == 0 || ram.get((head + 0x46) as usize..(head + 0x48) as usize)? != [5, 0] {
		return None;
	}
	let lift = rdf(ram, rec + 0x10)?;
	let p = [rdf(ram, m + 0x10)?, rdf(ram, m + 0x14)?, rdf(ram, m + 0x18)? + lift];
	Some(p)
}

/// A lock candidate: the moby, its lock-on point, its distance from the gun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cand {
	pub moby: u32,
	pub point: V3,
	pub dist: f32,
}

/// The nearest lockable moby of the table at `cells` (not `hero`) within `reach` of `gun` and `cone` of the line `dir` (unit).
pub fn nearest(ram: &[u8], cells: u32, hero: u32, gun: V3, dir: V3, (reach, cone): (f32, f32)) -> Option<Cand> {
	let (start, end) = (rd32(ram, cells)? & 0x01ff_ffff, rd32(ram, cells + 8)? & 0x01ff_ffff);
	if start == 0 || end < start || end - start > 0x10_0000 || end as usize > ram.len() {
		return None;
	}
	let cos = cone.cos();
	let mut best: Option<Cand> = None;
	for m in (start..end).step_by(0x100) {
		if ram.get((m + 0x20) as usize) == Some(&0xff) {
			break; // [b128 M] RV127_B n2: slot byte 0xff ends the table (retail's walkers stop there); later records are tail
		}
		if m == hero {
			continue;
		}
		let Some(p) = lockable(ram, m) else { continue };
		let d = sub(p, gun);
		let dist = dot(d, d).sqrt();
		if !(MIN_DIST..=reach).contains(&dist) || dot(d, dir) < cos * dist {
			continue;
		}
		if best.is_none_or(|b| dist < b.dist) {
			best = Some(Cand { moby: m, point: p, dist });
		}
	}
	best
}

/// The line from `gun` to the target is clear when the first contact `hit` is not more than `SIGHT_SLACK` short of it.
pub fn clear(gun: V3, target: V3, hit: V3) -> bool {
	let (t, h) = (sub(target, gun), sub(hit, gun));
	dot(h, h).sqrt() + SIGHT_SLACK >= dot(t, t).sqrt()
}

/// This field's answer: (field, target moby or 0, aim point).
static LAST: Mutex<Option<(u32, u32, V3)>> = Mutex::new(None);

/// The aim point for `field`: the locked target's point while Lock-on acts and a target is in the cone and in sight, else the point under
/// the circle (`aim_point::point`). One search per field (cached).
pub fn point(c: &mut Cpu, field: u32) -> Option<V3> {
	let base = aim_point::point(c, field)?;
	let Some(k) = now() else {
		*LAST.lock().unwrap_or_else(|e| e.into_inner()) = None;
		return Some(base);
	};
	if let Some((f, _, p)) = *LAST.lock().unwrap_or_else(|e| e.into_inner()) {
		if f == field {
			return Some(p);
		}
	}
	let found = search(c, field, base, k);
	let (m, p) = found.map_or((0, base), |t| (t.moby, t.point));
	*LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some((field, m, p));
	if found.is_some() && crate::aim_shot::log_on() {
		eprintln!("rac2: lock field {field} target {m:#x} class {:#x} point {p:.2?}", c.mem.rd16(m + 0xaa));
	}
	Some(p)
}

fn search(c: &mut Cpu, field: u32, base: V3, k: (f32, f32)) -> Option<Cand> {
	let a = aim_point::addrs(&c.mem.ram)?;
	let who = crate::modcam_who::find(&c.mem.ram, a.moby)?;
	let gun = [who.pos[0], who.pos[1], who.pos[2] + crate::aim_hero::GUN_Z];
	let dir = unit(sub(base, gun))?;
	let t = nearest(&c.mem.ram, a.moby, who.moby, gun, dir, k)?;
	let to = unit(sub(t.point, gun))?;
	let hit = aim_point::line_point(c, field, gun, to)?;
	clear(gun, t.point, hit).then_some(t)
}

/// The target locked in `field` (0 = none), for the Lancer spawns' lock argument.
pub fn target(field: u32) -> u32 {
	LAST.lock().unwrap_or_else(|e| e.into_inner()).filter(|l| l.0 == field).map_or(0, |l| l.1)
}

/// The locked target's point in `field` or the field before (the circle is placed after the field).
pub fn locked_point(field: u32) -> Option<V3> {
	LAST.lock().unwrap_or_else(|e| e.into_inner()).filter(|l| l.1 != 0 && field.wrapping_sub(l.0) <= 1).map(|l| l.2)
}

/// The circle shows a lock (red; render thread). Set by `aim_shot::after_field`.
static RED: AtomicBool = AtomicBool::new(false);
pub fn set_red(on: bool) {
	RED.store(on, Ordering::Relaxed);
}
pub fn red() -> bool {
	RED.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn w32(ram: &mut [u8], a: u32, v: u32) {
		ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
	}
	fn wf(ram: &mut [u8], a: u32, v: f32) {
		w32(ram, a, v.to_bits());
	}

	/// A table at 0x1000 with records from 0x2000; a target record per moby at 0x9000 + 0x100 i, class header at 0xa000.
	fn world(enemies: &[(V3, f32, u16)]) -> Vec<u8> {
		let mut ram = vec![0u8; 0x10000];
		let start = 0x2000u32;
		w32(&mut ram, 0x1000, start);
		w32(&mut ram, 0x1008, start + 0x100 * (enemies.len() as u32 + 1));
		ram[0xa046] = 5;
		ram[0xa146] = 22;
		for (i, &(p, hp, kind)) in enemies.iter().enumerate() {
			let m = start + 0x100 * (i as u32 + 1);
			ram[(m + 0x31) as usize] = 1;
			w32(&mut ram, m + 0x34, 0x20);
			w32(&mut ram, m + 0x24, if kind == 5 { 0xa000 } else { 0xa100 });
			let pv = 0x8000 + 0x10 * i as u32;
			w32(&mut ram, m + 0x68, pv);
			let rec = 0x9000 + 0x100 * i as u32;
			w32(&mut ram, pv, rec);
			wf(&mut ram, rec, hp);
			wf(&mut ram, rec + 0x10, 0.5);
			for k in 0..3 {
				wf(&mut ram, m + 0x10 + 4 * k as u32, p[k]);
			}
		}
		ram
	}

	#[test]
	fn strength_scales_the_cone_and_zero_is_no_lock() {
		assert!(numbers(0).is_none());
		assert_eq!(numbers(100), Some((REACH, CONE)));
		assert_eq!(numbers(50).unwrap().1, CONE * 0.5);
		assert!(numbers(10).unwrap().1 < numbers(90).unwrap().1);
	}

	#[test]
	fn auto_is_on_with_a_controller_only() {
		assert!(decide(0, false) && !decide(0, true));
		assert!(decide(1, true) && !decide(2, false));
	}

	#[test]
	fn only_live_visible_kind_5_enemies_lock_and_their_point_is_raised() {
		let ram = world(&[([10.0, 0.0, 0.0], 2.0, 5), ([10.0, 0.0, 0.0], 0.0, 5), ([10.0, 0.0, 0.0], 2.0, 22)]);
		assert_eq!(lockable(&ram, 0x2100), Some([10.0, 0.0, 0.5]));
		assert_eq!(lockable(&ram, 0x2200), None, "dead");
		assert_eq!(lockable(&ram, 0x2300), None, "not an enemy kind");
		let mut hidden = ram.clone();
		hidden[0x2131] = 0;
		assert_eq!(lockable(&hidden, 0x2100), None, "not visible");
		let mut gone = ram.clone();
		gone[0x2120] = 0xff;
		assert_eq!(lockable(&gone, 0x2100), None, "table end marker (0xff; deleted slots are 0xfe)");
	}

	#[test]
	fn the_walk_stops_at_the_end_marker() {
		let mut ram = world(&[([20.0, 0.0, 0.5], 1.0, 5), ([12.0, 0.0, 0.5], 1.0, 5)]);
		ram[0x2120] = 0xff; // slot byte 0xff of the first record ends the table: the second is tail
		assert!(nearest(&ram, 0x1000, 0x2000, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], (REACH, CONE)).is_none());
	}

	#[test]
	fn the_nearest_target_inside_the_cone_and_reach_wins() {
		let ram = world(&[([20.0, 0.0, 0.5], 1.0, 5), ([12.0, 1.0, 0.5], 1.0, 5), ([8.0, 8.0, 0.5], 1.0, 5), ([40.0, 0.0, 0.5], 1.0, 5)]);
		let gun = [0.0, 0.0, 1.0];
		let c = nearest(&ram, 0x1000, 0x2000, gun, [1.0, 0.0, 0.0], (REACH, CONE)).unwrap();
		assert_eq!(c.moby, 0x2200, "the near one in the cone; 45 deg off and 40 m out are not taken");
		// A narrow cone (10 %) keeps only the one on the line.
		let n = nearest(&ram, 0x1000, 0x2000, gun, [1.0, 0.0, 0.0], numbers(10).unwrap()).unwrap();
		assert_eq!(n.moby, 0x2100);
		assert!(nearest(&ram, 0x1000, 0x2000, gun, [-1.0, 0.0, 0.0], (REACH, CONE)).is_none(), "behind");
		let at3 = unit([8.0, 8.0, -0.5]).unwrap();
		assert_eq!(nearest(&ram, 0x1000, 0x2000, gun, at3, (REACH, 0.05)).map(|c| c.moby), Some(0x2300));
		assert!(nearest(&ram, 0x1000, 0x2300, gun, at3, (REACH, 0.05)).is_none(), "the hero's own record is skipped");
	}

	#[test]
	fn sight_is_clear_when_the_first_contact_is_at_the_target() {
		let g = [0.0, 0.0, 0.0];
		assert!(clear(g, [10.0, 0.0, 0.0], [8.0, 0.0, 0.0]), "its own body");
		assert!(!clear(g, [10.0, 0.0, 0.0], [4.0, 0.0, 0.0]), "a wall before it");
		assert!(clear(g, [10.0, 0.0, 0.0], [190.0, 0.0, 0.0]), "nothing hit");
	}
}
