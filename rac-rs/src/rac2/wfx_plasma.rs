//! [PC] b133 WB: Plasma Coil / Plasma Storm weapon effects (engine kit, looks viewer/wfx/look_energy.rs `orb` / `arc`).
//! Facts [C b126 run_plasma, wfx\INVENTORY_RC2.md]: held class 0xc4a (Plasma Storm 0x5ca); the coil ball is moby class 0xa9b (4 alive
//! at a time, born every ~16..20 fields, speed 2 -> 58 per field); along its path the pool gets type 53 tex 0x32 sprites in two colours
//! (blue-white 3 3 3 / 1 1 3 and violet 2 2 7 x 32, life 48..50: the shared sparkle crackle row of wfx_guns.rs draws over them).
//! [?] The Plasma Storm's own ball class is not measured (the evolved tiers keep the base's classes elsewhere [C]): 0xa9b is assumed.
//! Enhanced: on each ball a plasma orb (white core, the 8-frame plasma loop, a halo, a light; a flash at its birth, a star / burst /
//! ring / sparks / light where it ends) and `plasma_arcs` jagged arcs of 3 segments out of it, new each field. Nothing retail is hidden.
use crate::scene::Moby;
use crate::wfx_guns::{self as guns, knob, T_PLASMA_ARC, T_PLASMA_ORB};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const BALL: [u16; 1] = [0xa9b];

const TINT: EnergyTint = EnergyTint { core: [0.9, 0.95, 1.0], glow: [0.35, 0.55, 1.0], spark: [0.6, 0.75, 1.0] };
/// The arcs a touch more violet (the retail path's second colour, 2 2 7).
const ARC: EnergyTint = EnergyTint { core: [0.92, 0.9, 1.0], glow: [0.5, 0.45, 1.0], spark: [0.7, 0.6, 1.0] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("plasma_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![
			WfxRow { src: Src::Point(T_PLASMA_ORB), look: look_energy::orb("plasma", "plasma coil ball", TINT), hide: false },
			WfxRow { src: Src::Point(T_PLASMA_ARC), look: rac_engine::viewer::wfx::look_arc::fork("plasma_arc", "plasma coil arc", guns::arc_tint(ARC)), hide: false },
		]
	})
}

/// Segments per arc.
const SEGS: u32 = 3;

/// The arcs round a ball at `pos` (record `addr`) in field `field`: (point id, from, to), `n` arcs of `SEGS` segments.
pub fn arcs(addr: u32, pos: [f32; 3], field: u64, n: u32, reach: f32) -> Vec<(u32, [f32; 3], [f32; 3])> {
	let mut out = Vec::new();
	let seed = addr ^ (field as u32).wrapping_mul(0x2545_f491);
	for j in 0..n {
		let d = guns::dir(seed, j);
		let l = reach * (0.6 + 0.4 * guns::hash01(seed, 100 + j));
		let end = [pos[0] + d[0] * l, pos[1] + d[1] * l, pos[2] + d[2] * l];
		for (k, (a, b)) in guns::chain(pos, end, SEGS as usize, 0.22, seed.wrapping_add(j * 7919)).into_iter().enumerate() {
			out.push(((addr & 0x01ff_ffff).wrapping_mul(16).wrapping_add(j * SEGS + k as u32), a, b));
		}
	}
	out
}

pub fn points(field: u64, ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	let n = knob("plasma_arcs", 3.0).clamp(0.0, 5.0) as u32;
	let reach = knob("plasma_arc_len", 0.9);
	for (addr, pos) in guns::shots(ram, mobies, &BALL) {
		out.push(WfxPoint { tag: T_PLASMA_ORB, id: addr, pos, to: None, rgb: None, normal: None });
		for (id, a, b) in arcs(addr, pos, field, n, reach) {
			out.push(WfxPoint { tag: T_PLASMA_ARC, id, pos: a, to: Some(b), rgb: None, normal: None });
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn plasma_arcs_start_on_the_ball_change_each_field_and_keep_ids() {
		let p = [5.0, 5.0, 1.0];
		let a = arcs(0x1b_0000, p, 10, 3, 0.9);
		assert_eq!(a.len(), 9);
		for j in 0..3 {
			assert_eq!(a[(j * SEGS) as usize].1, p, "arc {j} starts on the ball");
		}
		let b = arcs(0x1b_0000, p, 11, 3, 0.9);
		assert_eq!(a.iter().map(|x| x.0).collect::<Vec<_>>(), b.iter().map(|x| x.0).collect::<Vec<_>>(), "same ids: the smoothing pairs them");
		assert_ne!(a[0].2, b[0].2, "a new shape each field");
		assert!(a.iter().all(|(_, s, e)| guns::dist(*s, p) <= 1.5 && guns::dist(*e, p) <= 1.5), "close to the ball");
		let ids: std::collections::HashSet<_> = a.iter().chain(arcs(0x1b_0300, p, 10, 3, 0.9).iter()).map(|x| x.0).collect();
		assert_eq!(ids.len(), 18, "two balls never share an id");
	}

	#[test]
	fn plasma_rows_name_the_ball_and_its_arcs() {
		let r = rows();
		assert!(rac_engine::viewer::wfx::rows::find_point(r, T_PLASMA_ORB).is_some() && rac_engine::viewer::wfx::rows::find_point(r, T_PLASMA_ARC).is_some());
	}
}
