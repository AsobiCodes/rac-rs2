//! [b58 R] The reticle-aiming circle: a thin green ring at the centre of the window (= the picture centre, where `aim_point`'s ray goes)
//! while `aim_shot::show()` (the aim held; [b103 A] placed by `aim_shot::offset`: the centre or the weapon's own line), over the HUD (host/frame.rs `pages`). Green as R&C1's
//! crosshair (retail reticle colour 0x0fff0f). Not drawn while paused.

use rac_engine::overlay::Quad;

/// Segments of the ring.
const SEGS: usize = 24;
/// Ring radius as a share of the window height.
const RADIUS: f32 = 0.022;
const COLOUR: [f32; 4] = [0.06, 1.0, 0.06, 0.9];
/// [b127 P4] On a Lock-on target: R&C1's locked reticle colour (red).
const LOCKED: [f32; 4] = [1.0, 0.06, 0.06, 0.9];

/// The segments (centre x, centre y, length, angle) of a ring of radius `r` around (`cx`, `cy`).
pub fn segments(cx: f32, cy: f32, r: f32) -> Vec<[f32; 4]> {
	let step = std::f32::consts::TAU / SEGS as f32;
	// Each chord is a bit longer than the arc between segment centres so the ring has no gaps.
	let len = 2.0 * r * (step / 2.0).sin() + 1.0;
	(0..SEGS)
		.map(|i| {
			let a = step * i as f32;
			[cx + r * a.cos(), cy + r * a.sin(), len, a + std::f32::consts::FRAC_PI_2]
		})
		.collect()
}

/// [b103 A] The ring's centre in a `w` x `h` window for an offset in half picture heights (`aim_line::offset`); None when it falls
/// outside the window (no ring rather than one pinned to the edge).
pub fn place(o: [f32; 2], w: f32, h: f32) -> Option<(f32, f32)> {
	let (x, y) = (w / 2.0 + o[0] * h / 2.0, h / 2.0 - o[1] * h / 2.0);
	(x.is_finite() && y.is_finite() && (0.0..=w).contains(&x) && (0.0..=h).contains(&y)).then_some((x, y))
}

/// Appends the ring to the HUD quads of a `w` x `h` window when it is shown.
pub fn draw(out: &mut Vec<Quad>, w: f32, h: f32, paused: bool) {
	if paused || !crate::aim_shot::show() || w < 1.0 || h < 1.0 {
		return;
	}
	let r = (h * RADIUS).max(6.0);
	let t = (h / 540.0).clamp(1.5, 4.0);
	let Some((cx, cy)) = place(crate::aim_shot::offset(), w, h) else { return };
	for [x, y, len, angle] in segments(cx, cy, r) {
		let n = out.len();
		rac_engine::overlay::rect(out, [x - len / 2.0, y - t / 2.0, len, t], if crate::aim_lock::red() { LOCKED } else { COLOUR });
		if let Some(q) = out.get_mut(n) {
			q.angle = angle;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_ring_is_placed_by_its_offset_and_dropped_off_the_window() {
		assert_eq!(place([0.0, 0.0], 1920.0, 1080.0), Some((960.0, 540.0)));
		assert_eq!(place([0.5, -0.5], 1920.0, 1080.0), Some((960.0 + 270.0, 540.0 + 270.0)));
		assert_eq!(place([0.0, 1.5], 1920.0, 1080.0), None, "above the picture");
		assert_eq!(place([2.0, 0.0], 1920.0, 1080.0), None, "right of a 16:9 window");
		assert!(place([2.0, 0.0], 3440.0, 1440.0).is_some(), "inside a 21:9 one");
	}

	#[test]
	fn the_ring_is_centred_with_every_segment_on_the_radius() {
		let s = segments(100.0, 50.0, 10.0);
		assert_eq!(s.len(), SEGS);
		for [x, y, len, _] in &s {
			assert!((((x - 100.0).powi(2) + (y - 50.0).powi(2)).sqrt() - 10.0).abs() < 1e-3);
			assert!(*len > 2.0 && *len < 4.0);
		}
		let (sx, sy) = s.iter().fold((0.0, 0.0), |a, p| (a.0 + p[0], a.1 + p[1]));
		assert!((sx / SEGS as f32 - 100.0).abs() < 1e-3 && (sy / SEGS as f32 - 50.0).abs() < 1e-3);
	}
}
