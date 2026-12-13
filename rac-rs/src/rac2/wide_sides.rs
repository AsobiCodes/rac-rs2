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
/// [b126 Q5g, rac-rs#132 class] Rows where a HUD piece is cut at or touches the picture's edge (engine `gscap::edge_cut`: a target
/// marker flush at the edge) get no margin there: the stretch would repeat the piece's edge pixels over the margin as a streak.
pub fn quads(tex: usize, sw: f32, sh: f32, pic: [f32; 4]) -> Vec<Quad> {
	quads_cut(tex, sw, sh, pic, rac_engine::gscap::edge_cut::published().as_deref())
}

/// `quads` with the cut rows `cut` (flags `edge_cut::LEFT` / `RIGHT`, one entry per row of the picture; None = no row cut).
fn quads_cut(tex: usize, sw: f32, sh: f32, pic: [f32; 4], cut: Option<&[u8]>) -> Vec<Quad> {
	use rac_engine::gscap::edge_cut::{LEFT, RIGHT};
	let [x, _, w, _] = pic;
	let right = sw - x - w;
	let mk = |rect: [f32; 4], uv: [f32; 4]| Quad { tex, rect, uv, colour: [1.0; 4], angle: 0.0, corners: None };
	let mut v = Vec::new();
	for (on, flag, x0, mw, u0, u1) in [(x > 0.5, LEFT, 0.0, x, 0.0, EDGE), (right > 0.5, RIGHT, x + w, right, 1.0 - EDGE, 1.0)] {
		if on {
			for (a, b) in runs(cut, flag) {
				v.push(mk([x0, a * sh, mw, (b - a) * sh], [u0, a, u1, b]));
			}
		}
	}
	v
}

/// The v ranges (0..1) of the rows without `flag` in `cut` (one run over all rows without marks).
pub(crate) fn runs(cut: Option<&[u8]>, flag: u8) -> Vec<(f32, f32)> {
	let Some(cut) = cut.filter(|c| !c.is_empty()) else { return vec![(0.0, 1.0)] };
	let n = cut.len();
	let (mut r, mut out) = (0, Vec::new());
	while r < n {
		if cut[r] & flag != 0 {
			r += 1;
			continue;
		}
		let s = r;
		while r < n && cut[r] & flag == 0 {
			r += 1;
		}
		out.push((s as f32 / n as f32, r as f32 / n as f32));
	}
	out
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

	/// [b126 Q5g] A marker touching the picture's left edge on rows 130..133 of 448: the left margin skips those rows, the right one not.
	#[test]
	fn cut_rows_get_no_margin_on_their_side() {
		let mut cut = vec![0u8; 448];
		cut[130..133].fill(rac_engine::gscap::edge_cut::LEFT);
		let q = quads_cut(7, 3440.0, 1440.0, [440.0, 0.0, 2560.0, 1440.0], Some(&cut));
		let (left, right): (Vec<&Quad>, Vec<&Quad>) = q.iter().partition(|m| m.rect[0] == 0.0);
		assert_eq!((left.len(), right.len()), (2, 1));
		assert!((left[0].rect[3] - 130.0 / 448.0 * 1440.0).abs() < 1e-3 && (left[0].uv[3] - 130.0 / 448.0).abs() < 1e-6);
		assert!((left[1].rect[1] - 133.0 / 448.0 * 1440.0).abs() < 1e-3 && left[1].uv[3] == 1.0);
		assert_eq!(right[0].rect, [3000.0, 0.0, 440.0, 1440.0]);
		assert_eq!(quads_cut(7, 3440.0, 1440.0, [440.0, 0.0, 2560.0, 1440.0], None).len(), 2);
	}
}
