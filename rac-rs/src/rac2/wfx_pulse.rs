//! [PC] b133 WB: Pulse Rifle / Vaporizer weapon effects (engine kit, looks viewer/wfx/look_energy.rs `beam` / `hit` / `halo`).
//! Facts [C b126 run_pulse, wfx\INVENTORY_RC2.md]: held class 0x5cb (Vaporizer 0xc04), no shot moby (hitscan); at a hit the pool gets
//! type 53 tex 0x32 slots in green (0 7 0 x 32) and white (7 7 7 x 32), life <= 6 fields, born together; the rising rings are type 60
//! tex 0x32 (3 3 4 / 2 2 4 x 32, life 38..54). The retail beam itself is drawn by the weapon code (no pool slot) and stays.
//! Enhanced: a beam from the held gun to each hit for `pulse_beam_fields` fields (a scrolling helix glow + a hot core), a hit flare (star,
//! electric burst, ring, sparks, light), a soft glow on the rings. Nothing retail is taken out.
use crate::fx_pool::Slot;
use crate::scene::Moby;
use crate::wfx_guns::{self as guns, knob, Ages, SPARKLE, SPARKLE_TEX, T_PULSE_BEAM, T_PULSE_HIT};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::sync::OnceLock;

pub const HELD: [u16; 2] = [0x5cb, 0xc04];
/// The rings' type.
pub const RING: u8 = 60;

const TINT: EnergyTint = EnergyTint { core: [0.9, 1.0, 0.92], glow: [0.3, 1.0, 0.5], spark: [0.6, 1.0, 0.7] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("pulse_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![
			WfxRow { src: Src::Point(T_PULSE_BEAM), look: look_energy::beam("pulse", "pulse rifle beam", TINT), hide: false },
			WfxRow { src: Src::Point(T_PULSE_HIT), look: look_energy::hit("pulse", "pulse rifle hit", TINT), hide: false },
			WfxRow { src: Src::Sprite { ty: RING, tex: Some(SPARKLE_TEX), hue: Hue::Any }, look: look_energy::halo("pulse_ring", "pulse rifle ring glow"), hide: false },
		]
	})
}

/// A Pulse Rifle hit slot: type 53 tex 0x32 in green (red and blue low) or white.
pub fn is_hit(s: &Slot) -> bool {
	let [r, g, b, _] = s.rgba.to_le_bytes();
	s.ty == SPARKLE && s.tex == SPARKLE_TEX && g >= 0xc0 && ((r < 0x40 && b < 0x40) || (r >= 0xc0 && b >= 0xc0))
}

/// The hits of this field: per birth field of young hit slots within `reach` m of the gun, their centre (birth field, centre).
pub fn hits(field: u64, gun: [f32; 3], slots: &[Slot], ages: &Ages, max_age: u64, reach: f32) -> Vec<(u64, [f32; 3])> {
	let mut births: Vec<u64> = slots.iter().filter(|s| is_hit(s)).map(|s| ages.born(s, field)).filter(|&b| field - b <= max_age).collect();
	births.sort_unstable();
	births.dedup();
	births
		.into_iter()
		.filter_map(|b| {
			let c = guns::centroid(slots.iter().filter(|s| is_hit(s) && ages.born(s, field) == b).map(|s| s.pos))?;
			(guns::dist(c, gun) <= reach).then_some((b, c))
		})
		.collect()
}

pub fn points(field: u64, ram: &[u8], mobies: &[Moby], slots: &[Slot], ages: &Ages, out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	let Some(gun) = guns::held(ram, mobies, &HELD) else { return };
	let beam_fields = knob("pulse_beam_fields", 4.0).max(0.0) as u64;
	for (born, at) in hits(field, gun, slots, ages, 6, knob("pulse_reach", 80.0)) {
		let id = born as u32;
		if field - born <= beam_fields {
			out.push(WfxPoint { tag: T_PULSE_BEAM, id, pos: gun, to: Some(at), rgb: None, normal: None });
		}
		out.push(WfxPoint { tag: T_PULSE_HIT, id, pos: at, to: None, rgb: None, normal: None });
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn s(index: u16, rgba: [u8; 4], pos: [f32; 3]) -> Slot {
		Slot { index, ty: SPARKLE, tex: SPARKLE_TEX, alpha_op: 0x48, rot: 0, b9: 0, rgba: u32::from_le_bytes(rgba), size: 1.0, pos }
	}

	#[test]
	fn pulse_rows_name_beam_hit_and_rings() {
		let r = rows();
		let find = |ty, tex, rgb| rac_engine::viewer::wfx::rows::find_sprite(r, ty, Some(tex), rgb);
		assert!(rac_engine::viewer::wfx::rows::find_point(r, T_PULSE_BEAM).is_some() && rac_engine::viewer::wfx::rows::find_point(r, T_PULSE_HIT).is_some());
		assert!(find(RING, 0x32, [0.75, 0.75, 1.0]).is_some());
		assert!(r.iter().all(|w| !w.hide));
	}

	#[test]
	fn hits_group_by_birth_and_keep_only_pulse_colours() {
		let mut ages = Ages::default();
		let a = [s(1, [0, 0xe0, 0, 0x80], [10.0, 0.0, 0.0]), s(2, [0xe0, 0xe0, 0xe0, 0x80], [12.0, 0.0, 0.0])];
		ages.update(100, &a);
		let mut b = a.to_vec();
		b.push(s(3, [0, 0xe0, 0, 0x80], [0.0, 30.0, 0.0]));
		b.push(s(4, [0x20, 0x20, 0x60, 0x80], [0.0, 5.0, 0.0])); // a blue sparkle (Plasma / Tesla): not the Pulse Rifle's
		ages.update(102, &b);
		let h = hits(102, [0.0; 3], &b, &ages, 6, 80.0);
		assert_eq!(h, vec![(100, [11.0, 0.0, 0.0]), (102, [0.0, 30.0, 0.0])]);
		assert!(hits(102, [0.0; 3], &b, &ages, 6, 20.0).len() == 1, "too far from the gun");
		assert!(hits(109, [0.0; 3], &b, &ages, 6, 80.0).is_empty(), "old hits age out");
		assert!(hits(107, [0.0; 3], &b, &ages, 6, 80.0).iter().all(|h| h.0 == 102), "the first hit is 7 fields old");
	}
}
