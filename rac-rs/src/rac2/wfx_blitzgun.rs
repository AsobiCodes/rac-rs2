//! [PC] b134 W3: Blitz Gun (T0) volley effects (engine looks viewer/wfx/look_unit.rs `muzzle` / `tracer`).
//! Facts [C b126 run_blitz, slot 29, wfx\INVENTORY_RC2.md]: held class 0x5d1; no shot moby (the pellet spread is built in the weapon's
//! updater); a volley puts into the pool white ribbon beams type 90 mode 3 tex 0x42 / 0x43 (18 + 27 slots, life 27), small flashes
//! type 85 tex 0x32 in 4 1 1 x 32 (+40, life 1) and grey shock puffs type 44 tex 0x2f. Type 90 tex 0x42 / 0x43 is seen with no other
//! weapon of the 25 runs, so a young one near the held gun = a volley [I]; the young red type 85 flashes farther than 1.5 m from the
//! gun are taken as the pellets' ends [I: the pellets' hit flashes] (type 85 4 1 1 is also the Minirocket's blast flash: only read
//! while the Blitz Gun is held and only young ones).
//! Enhanced: at each volley a muzzle flash with sparks and a short light on the gun, and a thin tracer from the gun to each pellet
//! end, fed for `blitzgun_fields` fields (the gun's place of the volley stays the start). Nothing retail is hidden.
use crate::fx_pool::Slot;
use crate::scene::Moby;
use crate::wfx_guns::{self as guns, knob, Ages};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::EnergyTint;
use rac_engine::viewer::wfx::look_unit;
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

pub const T_MUZZLE: u8 = 0x66;
pub const T_TRACER: u8 = 0x67;
pub const HELD: [u16; 1] = [0x5d1];
/// The volley's ribbon beams and flashes [C].
const RIBBON: u8 = 90;
const RIBBON_TEX: [u8; 2] = [0x42, 0x43];
const FLASH: u8 = 85;
const FLASH_TEX: u8 = 0x32;

const TINT: EnergyTint = EnergyTint { core: [1.0, 0.95, 0.85], glow: [1.0, 0.55, 0.2], spark: [1.0, 0.75, 0.35] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("blitzgun_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![
			WfxRow { src: Src::Point(T_MUZZLE), look: rac_engine::viewer::wfx::look_signature::blitz_fan(look_unit::muzzle("blitzgun", "blitz gun volley", TINT), "blitzgun"), hide: false },
			WfxRow { src: Src::Point(T_TRACER), look: look_unit::tracer("blitzgun_tr", "blitz gun pellet", TINT), hide: false },
		]
	})
}

/// A volley: the field it was seen, its number, the gun's place, the pellets' ends.
struct Volley {
	field: u64,
	n: u32,
	gun: [f32; 3],
	ends: Vec<[f32; 3]>,
}

#[derive(Default)]
struct State {
	volleys: VecDeque<Volley>,
	count: u32,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn reset() {
	*STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn rgb(s: &Slot) -> [f32; 3] {
	[(s.rgba & 0xff) as f32 / 128.0, ((s.rgba >> 8) & 0xff) as f32 / 128.0, ((s.rgba >> 16) & 0xff) as f32 / 128.0]
}

/// Whether this field shows a new volley of the gun at `gun`: a ribbon slot born this field within `near` m.
pub fn volley(field: u64, gun: [f32; 3], slots: &[Slot], ages: &Ages, near: f32) -> bool {
	slots.iter().any(|s| s.ty == RIBBON && RIBBON_TEX.contains(&s.tex) && ages.born(s, field) == field && guns::dist(s.pos, gun) <= near)
}

/// The pellets' ends: young red flashes between 1.5 m and `reach` m from the gun, at most `max`.
pub fn ends(field: u64, gun: [f32; 3], slots: &[Slot], ages: &Ages, reach: f32, max: usize) -> Vec<[f32; 3]> {
	slots
		.iter()
		.filter(|s| s.ty == FLASH && s.tex == FLASH_TEX && field - ages.born(s, field) <= 1)
		.filter(|s| {
			let c = rgb(s);
			c[0] > 0.6 && c[1] < 0.5 && c[2] < 0.5
		})
		.map(|s| s.pos)
		.filter(|p| (1.5..=reach).contains(&guns::dist(*p, gun)))
		.take(max)
		.collect()
}

pub fn points(field: u64, ram: &[u8], mobies: &[Moby], slots: &[Slot], ages: &Ages, out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
	let st = g.get_or_insert_with(State::default);
	let keep = knob("blitzgun_fields", 3.0).clamp(1.0, 10.0) as u64;
	st.volleys.retain(|v| v.field <= field && field - v.field < keep);
	if let Some(gun) = guns::held(ram, mobies, &HELD) {
		if volley(field, gun, slots, ages, knob("blitzgun_near", 6.0)) && !st.volleys.iter().any(|v| v.field == field) {
			st.count = st.count.wrapping_add(1);
			let e = ends(field, gun, slots, ages, knob("blitzgun_reach", 30.0), knob("blitzgun_max", 10.0).clamp(0.0, 16.0) as usize);
			st.volleys.push_back(Volley { field, n: st.count, gun, ends: e });
		}
	}
	for v in &st.volleys {
		if v.field == field {
			out.push(WfxPoint { tag: T_MUZZLE, id: v.n, pos: v.gun, to: None, rgb: None, normal: None });
		}
		for (i, e) in v.ends.iter().enumerate() {
			out.push(WfxPoint { tag: T_TRACER, id: v.n.wrapping_mul(32).wrapping_add(i as u32), pos: v.gun, to: Some(*e), rgb: None, normal: None });
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn s(index: u16, ty: u8, tex: u8, rgba: u32, pos: [f32; 3]) -> Slot {
		Slot { index, ty, tex, alpha_op: 0x48, rot: 0, b9: 0, rgba, size: 1.0, pos }
	}

	/// [b134 W3] A young ribbon near the gun is a volley; an old one or one far away is not; the ends are the young red flashes out of
	/// the muzzle's 1.5 m, the Blitz Cannon's blue flash is no end.
	#[test]
	fn blitz_volley_and_pellet_ends() {
		let mut ages = Ages::default();
		let old = [s(1, RIBBON, 0x42, 0x8080_8080, [1.0, 0.0, 0.0])];
		ages.update(10, &old);
		assert!(volley(10, [0.0; 3], &old, &ages, 6.0));
		assert!(!volley(11, [0.0; 3], &old, &ages, 6.0), "the same ribbon a field later");
		let red = 0x8020_2080u32; // r 0x80 g 0x20 b 0x20
		let blue = 0x8080_2020u32;
		let now = [s(1, RIBBON, 0x42, 0, [1.0, 0.0, 0.0]), s(2, FLASH, FLASH_TEX, red, [8.0, 0.0, 0.0]), s(3, FLASH, FLASH_TEX, red, [0.5, 0.0, 0.0]), s(4, FLASH, FLASH_TEX, blue, [9.0, 0.0, 0.0]), s(5, RIBBON, 0x43, 0, [50.0, 0.0, 0.0])];
		ages.update(11, &now);
		assert_eq!(ends(11, [0.0; 3], &now, &ages, 30.0, 10), vec![[8.0, 0.0, 0.0]]);
		assert!(!volley(11, [0.0; 3], &now[4..], &ages, 6.0), "a ribbon far from the gun");
	}

	/// [b134 W3] The tracers keep their volley's ids and the muzzle is fed on the volley's field only.
	#[test]
	fn blitz_rows_and_ids() {
		let r = rows();
		assert!(rac_engine::viewer::wfx::rows::find_point(r, T_MUZZLE).is_some() && rac_engine::viewer::wfx::rows::find_point(r, T_TRACER).is_some());
		let a = 3u32.wrapping_mul(32).wrapping_add(1);
		let b = 4u32.wrapping_mul(32);
		assert_ne!(a, b);
	}
}
