//! [b139 AM] Reticle aiming for the weapons that do NOT read the aim vector 0x18a600 alone (ledger R76: "aim up or down like R&C1").
//! Retail facts [C, `./rac2\notes_aim.md` "Build 139"]: the hero frame is three rows of 4 floats at 0x18a5d0 / 0x18a5e0 / 0x18a5f0
//! (hero + 0x730; forward, left, up; 0x18a600 = the forward row, copied by the aim producer once a field). The Blitz Gun volley (held
//! updater 0x3a89f0 on Aranos, third-person branch), the Gravity Bomb throw solver (0x37fc20 without a target: arc from the frame rows)
//! and the Minirocket launch (0x3af190: copy of 0x18a600) all build their direction from those rows / that vector, not from the
//! camera. So the producer hook (`aim_hero`) tilts the frame ONCE per field, right after the producer: the minimal rotation that takes
//! the forward row onto the aimed vector (right / up stay orthonormal, a level shot stays exactly retail's). The rows are rewritten by
//! the producer in the next field. Only while `aim_shot::active()` with one of these weapons in hand (`aim_hero::covered`), so the
//! game is byte-identical otherwise. `RAC2_AIM_FRAME=0` keeps only the vector (find-out comparison).

use crate::modcam_pose::V3;
use std::sync::OnceLock;

/// Weapon slots whose direction comes from the frame rows: 26 Blitz Gun, 27 Minirocket Tube, 42 Gravity Bomb / Mini-Nuke.
pub const FRAME_ITEMS: [u32; 3] = [26, 27, 42];
/// Distance from the forward row to the three rows' base: rows start at the aim vector minus 0x30.
pub const ROWS_BELOW_AIM: u32 = 0x30;

/// The frame rotation is on (default); `RAC2_AIM_FRAME=0` turns it off.
pub fn on() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var("RAC2_AIM_FRAME").map_or(true, |v| v.trim() != "0"))
}

/// The slot in hand follows the frame rows.
pub fn frame_slot(slot: u32) -> bool {
	FRAME_ITEMS.contains(&slot)
}

fn cross(a: V3, b: V3) -> V3 {
	[a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V3, b: V3) -> f32 {
	a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The three rows turned by the minimal rotation that takes the unit `rows[0]` onto the unit `to`; None when they already agree
/// (within f32 noise) or are opposite (no unique rotation: retail keeps its frame).
pub fn tilt(rows: [V3; 3], to: V3) -> Option<[V3; 3]> {
	let a = rows[0];
	let k = cross(a, to);
	let s2 = dot(k, k);
	let c = dot(a, to);
	if s2 < 1e-12 || c <= -0.9999 {
		return None;
	}
	let f = (1.0 - c) / s2;
	let rot = |x: V3| -> V3 {
		let kx = cross(k, x);
		let kd = dot(k, x) * f;
		[x[0] * c + kx[0] + k[0] * kd, x[1] * c + kx[1] + k[1] * kd, x[2] * c + kx[2] + k[2] * kd]
	};
	Some([rot(rows[0]), rot(rows[1]), rot(rows[2])])
}

#[cfg(test)]
mod tests {
	use super::*;

	fn close(a: V3, b: V3) -> bool {
		(0..3).all(|i| (a[i] - b[i]).abs() < 1e-5)
	}

	#[test]
	fn a_level_frame_tilts_up_and_keeps_its_axes_orthonormal() {
		let rows = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
		let to = [0.0, 0.8, 0.6];
		let r = tilt(rows, to).unwrap();
		assert!(close(r[0], to));
		assert!(dot(r[0], r[1]).abs() < 1e-5 && dot(r[0], r[2]).abs() < 1e-5 && dot(r[1], r[2]).abs() < 1e-5);
		assert!(close(r[1], [-1.0, 0.0, 0.0]), "yaw-free tilt leaves the left row alone");
		assert!(close(r[2], [0.0, -0.6, 0.8]), "the up row tilts back");
	}

	#[test]
	fn the_same_direction_or_the_opposite_changes_nothing() {
		let rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
		assert!(tilt(rows, [1.0, 0.0, 0.0]).is_none());
		assert!(tilt(rows, [-1.0, 0.0, 0.0]).is_none());
	}

	#[test]
	fn the_frame_slots_are_blitz_minirocket_and_gravity_bomb() {
		assert!(frame_slot(26) && frame_slot(27) && frame_slot(42));
		assert!(!frame_slot(30) && !frame_slot(23));
	}
}
