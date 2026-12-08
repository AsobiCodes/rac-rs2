//! [b59 W] Ultrawide: the margins beside the game's picture when the world fills the window (host/frame.rs `fill`).
//! The retail overlay (the pause dimming, a fade, a cutscene's caption plate) covers only the game's 16:9 picture, so in a 21:9
//! window the world beside it stayed undimmed / unfaded next to a dimmed middle. The margins show the overlay's outermost texel
//! column stretched over them (the dimming and fades of retail are flat colours that reach the picture's edges).
use rac_engine::overlay::Quad;

/// Width in texture units of the edge strip that is stretched (about one texel of the 512-wide buffer).
const EDGE: f32 = 0.002;

/// The two margin quads of the layer `tex` for a picture rect `[x, y, w, h]` in a window `sw` wide (empty when the picture spans
/// the window). [b60] One pair per layer: with the sharp HUD on, a pause menu's dimming and a fade are in the sharp HUD picture
/// (`RETAIL_HD_TEX`), not in the overlay plane (host/ov_hold.rs: that plane then holds the frozen effects), so build 59's margins of
/// the overlay plane alone showed nothing under the classic pause menu.
pub fn quads(tex: usize, sw: f32, sh: f32, pic: [f32; 4]) -> Vec<Quad> {
	let [x, _, w, _] = pic;
	let right = sw - x - w;
	let mk = |rect: [f32; 4], uv: [f32; 4]| Quad { tex, rect, uv, colour: [1.0; 4], angle: 0.0, corners: None };
	let mut v = Vec::new();
	if x > 0.5 {
		v.push(mk([0.0, 0.0, x, sh], [0.0, 0.0, EDGE, 1.0]));
	}
	if right > 0.5 {
		v.push(mk([x + w, 0.0, right, sh], [1.0 - EDGE, 0.0, 1.0, 1.0]));
	}
	v
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn margins_only_when_the_picture_is_narrower_than_the_window() {
		assert!(quads(7, 1920.0, 1080.0, [0.0, 0.0, 1920.0, 1080.0]).is_empty());
		let q = quads(7, 3440.0, 1440.0, [440.0, 0.0, 2560.0, 1440.0]);
		assert_eq!(q.len(), 2);
		assert!(q.iter().all(|m| m.tex == 7));
		assert_eq!(q[0].rect, [0.0, 0.0, 440.0, 1440.0]);
		assert_eq!(q[1].rect, [3000.0, 0.0, 440.0, 1440.0]);
	}
}
