//! [b77 X] Screen-locked effect layers are not warped (B68 item 11, video findings A: the glitch boxes around explosions, also in v0.1).
//! Frame smoothing fetches every effect texel of the GS overlay along the move between the newest field's camera and the shown one
//! (`ov_warp.rs`, engine `ov_depth.rs`): a texel with a depth is a point of the world. The game's full-picture flashes, fades and dims
//! (Tesla Claw blasts, ship explosions in the flights, the rain flight's darkening) are effect prims too, but they are one flat quad
//! a short way in front of the camera that covers the whole picture: reprojected like a point of the world it shrank into a partial
//! rectangle that moved and grew over the field's pictures, with the world showing around it (Tabora sub 1794527370_17540 fields 97..112:
//! a white box over x 0.22..0.78 at the field's first picture, x 0.14..0.86 at its last; the emulated PS2 picture and every
//! unsmoothed picture are white all over) [C: b77 x runs t3 / t8 / t9: the box stays with the HUD hidden, with the native effects and the
//! world layers off, and its inside is a shrunken copy of the overlay with the HUD boxes' holes].
//! Such a layer is found by its depth: one depth (a sprite has one Z) on at least half of a coarse grid of the plane and reaching its
//! four sides. While it is there every effect texel gets the HUD's depth 0 (`pin`): drawn where the game drew it, in front of the world,
//! as on the PS2. A world effect
//! (water, rain, a glow) has varying depths or does not reach all four sides; the flights' cosmos (backdrop depth) is never taken.
//! Display only: the game's RAM is not touched.

use std::borrow::Cow;

/// Grid step of the search in plane texels (a 512 x 448 plane: 64 x 56 samples).
const STEP: usize = 8;
/// Depth buckets per e-fold: depths within ~0.4 % are one layer (the GS Z of a sprite is one value; its view depth one float).
const PER_E: f32 = 256.0;
/// Depths from here on are the flights' backdrop (engine `gsfull::ovl_vote::SPACE_M` = 1e9, `ov_depth.rs` SPACE_MIN).
const BACKDROP: f32 = 1.0e8;

fn key(d: f32) -> Option<i32> {
	(d > 0.0 && d < BACKDROP && d.is_finite()).then(|| (d.ln() * PER_E).round() as i32)
}

/// The bucket of the screen-locked layer of a `w` x `h` depth plane, if it has one.
fn screen_key(w: usize, h: usize, depth: &[f32]) -> Option<i32> {
	if w < STEP * 4 || h < STEP * 4 || depth.len() < w * h {
		return None;
	}
	// [b77 X2] At most ~64 x 56 samples whatever the plane's size, and a majority vote (Boyer-Moore) instead of a bucket list: the layer
	// must cover half of the samples, so only the majority candidate can be it (`pin_cost`: 80 -> see the handoff us per new picture).
	let (sx, sy) = ((w / 64).max(STEP), (h / 56).max(STEP));
	let grid = || (sy / 2..h).step_by(sy).flat_map(move |y| (sx / 2..w).step_by(sx).map(move |x| (x, y)));
	let (mut cand, mut weight) = (0i32, 0u32);
	for (x, y) in grid() {
		let Some(k) = key(depth[y * w + x]) else {
			weight = weight.saturating_sub(1);
			continue;
		};
		if weight == 0 {
			(cand, weight) = (k, 1);
		} else if (k - cand).abs() <= 1 {
			weight += 1;
		} else {
			weight -= 1;
		}
	}
	if weight == 0 {
		return None;
	}
	// (samples, of them the candidate's, min x, max x, min y, max y)
	let (mut n, mut c, mut x0, mut x1, mut y0, mut y1) = (0u32, 0u32, w, 0, h, 0);
	for (x, y) in grid() {
		n += 1;
		if key(depth[y * w + x]).is_some_and(|k| (k - cand).abs() <= 1) {
			(c, x0, x1, y0, y1) = (c + 1, x0.min(x), x1.max(x), y0.min(y), y1.max(y));
		}
	}
	let (ex, ey) = (sx * 2, sy * 2);
	let sides = x0 < ex && x1 + ex >= w && y0 < ey && y1 + ey >= h;
	(c * 2 >= n && sides).then_some(cand)
}

/// The plane's depth with every effect texel at 0 (HUD depth: not warped, in front) while a screen-locked layer covers the picture, or
/// the plane as it is.
/// [b77 X2] All effect texels, not only the layer's: the window fetches a warped texel along the camera move and a fetch that lands on a
/// pinned texel finds no effect there and turns see-through, so the other effects drawn into the flash (Notak's Tesla bolts, sub
/// 1794527370_4340 field 474) punched bolt-shaped holes into it (x1 run n_after). The flash covers the picture: for its few fields the
/// whole plane stays where the game drew it, as on the PS2 picture. The flights' backdrop keeps its depth (its own draw, `ov_depth.rs`).
pub(super) fn pin(w: u32, h: u32, depth: &[f32]) -> Cow<'_, [f32]> {
	if screen_key(w as usize, h as usize, depth).is_none() {
		return Cow::Borrowed(depth);
	}
	Cow::Owned(depth.iter().map(|&z| if z > 0.0 && z < BACKDROP { 0.0 } else { z }).collect())
}

#[cfg(test)]
mod tests {
	use super::*;

	const W: usize = 512;
	const H: usize = 448;

	fn plane(f: impl Fn(usize, usize) -> f32) -> Vec<f32> {
		(0..W * H).map(|i| f(i % W, i / W)).collect()
	}

	#[test]
	fn a_flat_layer_over_the_whole_picture_gets_hud_depth() {
		// The Tabora flash: one depth everywhere but a glow at 30 m, the HUD boxes (0) and a strip of the flights' backdrop.
		let d = plane(|x, y| if x < 80 && y < 40 { 0.0 } else if (200..240).contains(&x) { 30.0 } else if y > H - 8 { 1.0e9 } else { 0.42 });
		let p = pin(W as u32, H as u32, &d);
		assert!(matches!(p, Cow::Owned(_)));
		assert_eq!(p[100 * W + 100], 0.0, "the flash");
		assert_eq!(p[100 * W + 210], 0.0, "an effect inside the flash is pinned with it (no see-through holes)");
		assert_eq!(p[10 * W + 10], 0.0);
		assert_eq!(p[(H - 2) * W + 100], 1.0e9, "the backdrop keeps its depth");
	}

	/// [b77 X2] Cost of `pin` on a GS plane (640 x 448) and on a 2560 x 1440 one, with and without a layer:
	/// `cargo test ... pin_cost -- --ignored --nocapture`.
	#[test]
	#[ignore]
	fn pin_cost() {
		for (w, h) in [(640usize, 448usize), (2560, 1440)] {
			let flash: Vec<f32> = (0..w * h).map(|i| if i % 7 == 0 { 30.0 } else { 0.42 }).collect();
			let world: Vec<f32> = (0..w * h).map(|i| 5.0 + (i / w) as f32 * 0.5).collect();
			for (name, d) in [("flash", &flash), ("world", &world)] {
				let n = 200;
				let t = std::time::Instant::now();
				let mut s = 0usize;
				for _ in 0..n {
					s += pin(w as u32, h as u32, std::hint::black_box(d)).len();
				}
				eprintln!("pin_cost {w}x{h} {name}: {:.1} us per call ({s})", t.elapsed().as_secs_f64() * 1e6 / n as f64);
			}
		}
	}

	#[test]
	fn a_nearly_equal_float_is_the_same_layer() {
		let d = plane(|x, _| if x % 2 == 0 { 0.42 } else { 0.42 * 1.001 });
		assert!(pin(W as u32, H as u32, &d).iter().all(|&z| z == 0.0));
	}

	#[test]
	fn world_effects_are_left_alone() {
		// Water: the depth grows down the picture.
		let water = plane(|_, y| 5.0 + y as f32 * 0.5);
		assert!(matches!(pin(W as u32, H as u32, &water), Cow::Borrowed(_)));
		// A big glow at one depth that does not reach the picture's left side.
		let glow = plane(|x, _| if x > 100 { 12.0 } else { 0.0 });
		assert!(matches!(pin(W as u32, H as u32, &glow), Cow::Borrowed(_)));
		// A layer on the four sides but under half of the picture (a frame of smoke along the edges).
		let ring = plane(|x, y| if x < 60 || x > W - 60 || y < 50 || y > H - 50 { 8.0 } else { 0.0 });
		assert!(matches!(pin(W as u32, H as u32, &ring), Cow::Borrowed(_)));
		// The flights' cosmos (backdrop depth) over the whole picture.
		let space = plane(|_, _| 1.0e9);
		assert!(matches!(pin(W as u32, H as u32, &space), Cow::Borrowed(_)));
	}

	#[test]
	fn empty_short_or_tiny_planes_are_left_alone() {
		assert!(matches!(pin(W as u32, H as u32, &[]), Cow::Borrowed(_)));
		assert!(matches!(pin(2, 2, &[1.0; 4]), Cow::Borrowed(_)));
		let none = plane(|_, _| 0.0);
		assert!(matches!(pin(W as u32, H as u32, &none), Cow::Borrowed(_)));
	}
}
