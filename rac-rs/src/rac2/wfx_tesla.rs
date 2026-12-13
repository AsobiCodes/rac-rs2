//! [PC] b133 WB: Tesla Claw weapon effects (engine kit, looks viewer/wfx/look_arc.rs and look_energy.rs).
//! Facts [C b126 run_tesla, wfx\INVENTORY_RC2.md]: held class 0xb1 (the Mega tier the same), no shot moby (a held arc drawn by the
//! weapon code); at the target the pool gets type 53 tex 0x32 blue sprites (1 1 3 x 32, 19 slots, life 11, size 577000).
//! Enhanced: while the claw has young target sprites, `tesla_arcs` jagged arcs of `tesla_segs` segments from the held claw to their
//! centre, new each field (the electric arcs crackle), and a hit glow / flare at the target. Nothing retail is hidden.
use crate::fx_pool::Slot;
use crate::scene::Moby;
use crate::wfx_guns::{self as guns, knob, Ages, SPARKLE, SPARKLE_TEX, T_TESLA_ARC, T_TESLA_HIT};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const HELD: [u16; 1] = [0xb1];

/// The shared arc look supplies the line lights along the whole length.

const TINT: EnergyTint = EnergyTint { core: [0.92, 0.96, 1.0], glow: [0.3, 0.6, 1.0], spark: [0.55, 0.8, 1.0] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("tesla_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![
			WfxRow { src: Src::Point(T_TESLA_ARC), look: rac_engine::viewer::wfx::look_arc::arc("tesla_arc", "tesla claw arc", guns::arc_tint(TINT)), hide: false },
			WfxRow { src: Src::Point(T_TESLA_HIT), look: look_energy::hit("tesla", "tesla claw target", TINT), hide: false },
		]
	})
}

/// The centre of the young (<= `max_age` fields) sparkle slots within `reach` m of the claw.
/// [b134 F2] At least `MIN_FIRING` of them: a firing claw fills 19 slots at its target [C], a single stray sparkle of another source
/// (the shared type 53 tex 0x32 crackle: Blitz, Plasma, Pulse) near an idle claw is no beam.
pub fn target(field: u64, claw: [f32; 3], slots: &[Slot], ages: &Ages, max_age: u64, reach: f32) -> Option<[f32; 3]> {
	let young: Vec<[f32; 3]> = slots
		.iter()
		.filter(|s| s.ty == SPARKLE && s.tex == SPARKLE_TEX && field - ages.born(s, field) <= max_age && guns::dist(s.pos, claw) <= reach)
		.map(|s| s.pos)
		.collect();
	if young.len() < knob("tesla_min", MIN_FIRING as f32) as usize {
		return None;
	}
	guns::centroid(young.into_iter())
}

/// Young sparkles near the claw that make it "firing".
const MIN_FIRING: usize = 3;

/// The arcs from `claw` to `at` in field `field`: (point id, from, to).
pub fn arcs(claw: [f32; 3], at: [f32; 3], field: u64, n: u32, segs: u32) -> Vec<(u32, [f32; 3], [f32; 3])> {
	let seed = (field as u32).wrapping_mul(0x2545_f491) ^ 0x7e51;
	let mut out = Vec::new();
	for j in 0..n {
		for (k, (a, b)) in guns::chain(claw, at, segs as usize, 0.1 + 0.05 * j as f32, seed.wrapping_add(j * 104_729)).into_iter().enumerate() {
			out.push((j * 64 + k as u32, a, b));
		}
	}
	out
}

pub fn points(field: u64, ram: &[u8], mobies: &[Moby], slots: &[Slot], ages: &Ages, out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	let Some(claw) = guns::held(ram, mobies, &HELD) else { return };
	let Some(at) = target(field, claw, slots, ages, 3, knob("tesla_reach", 30.0)) else { return };
	let (n, segs) = (knob("tesla_arcs", 2.0).clamp(1.0, 4.0) as u32, knob("tesla_segs", 6.0).clamp(1.0, 16.0) as u32);
	for (id, a, b) in arcs(claw, at, field, n, segs) {
		out.push(WfxPoint { tag: T_TESLA_ARC, id, pos: a, to: Some(b), rgb: None, normal: None });
	}
	out.push(WfxPoint { tag: T_TESLA_HIT, id: 0, pos: at, to: None, rgb: None, normal: None });
}

#[cfg(test)]
mod tests {
	use super::*;

	fn s(index: u16, pos: [f32; 3]) -> Slot {
		Slot { index, ty: SPARKLE, tex: SPARKLE_TEX, alpha_op: 0x48, rot: 0, b9: 0, rgba: 0x8060_2020, size: 5.0, pos }
	}

	#[test]
	fn tesla_target_is_the_young_sparkles_near_the_claw() {
		let mut ages = Ages::default();
		let a = [s(1, [4.0, 0.0, 0.0]), s(2, [6.0, 0.0, 0.0]), s(4, [5.0, 0.0, 0.0]), s(3, [90.0, 0.0, 0.0])];
		ages.update(50, &a);
		assert_eq!(target(51, [0.0; 3], &a, &ages, 3, 30.0), Some([5.0, 0.0, 0.0]));
		assert_eq!(target(54, [0.0; 3], &a, &ages, 3, 30.0), None, "old sparkles: the claw stopped");
		assert_eq!(target(51, [0.0; 3], &a[..2], &ages, 3, 30.0), None, "two stray sparkles are no beam");
	}

	#[test]
	fn tesla_arcs_join_the_claw_to_the_target() {
		let a = arcs([0.0; 3], [8.0, 0.0, 0.0], 7, 2, 6);
		assert_eq!(a.len(), 12);
		assert_eq!((a[0].1, a[5].2, a[6].1, a[11].2), ([0.0; 3], [8.0, 0.0, 0.0], [0.0; 3], [8.0, 0.0, 0.0]));
		let ids: std::collections::HashSet<_> = a.iter().map(|x| x.0).collect();
		assert_eq!(ids.len(), 12);
		let r = rows();
		assert!(rac_engine::viewer::wfx::rows::find_point(r, T_TESLA_ARC).is_some() && rac_engine::viewer::wfx::rows::find_point(r, T_TESLA_HIT).is_some());
	}
}
