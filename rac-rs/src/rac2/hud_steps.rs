//! [PC] The stepped corner boxes of R&C2's HUD (parity row 27, HUD position Corners / HUD scale; used by hud_layout.rs).
//! R&C2's top boxes are not rectangles that a vertical cut separates from the middle element: the weapon-level meter's frame has a pointed
//! tip that reaches left under the nanotech box's tail (and right under the bolt box's), so no single cell width keeps both whole. The
//! picture's top rows are therefore cut into SEGMENTS (rows `v0 .. v1`, fractions of the picture's height), each with the width `l` of the
//! left box piece and `r` of the right box piece in that row range (fractions of the picture's width, 0 = no box there): the meter's tip
//! rows get a narrower box piece than the tail rows. Every piece is drawn anchored to its window corner (Corners) or its picture corner (4:3)
//! at the chosen scale, all pieces with the same transform, so the box moves whole; everything in the middle of a segment stays where the game
//! draws it (centred); what a piece leaves behind is filled with a stretch of its inner column (HUD free by construction, hud_layout.rs
//! `segs_of`), and the margins beside a 16:9 picture in a wider window with a stretch of its outer column.
//! [b61] Square HUD (`sx` < 1): with the game's own widescreen row the picture is anamorphic (the game draws its 2D at 4:3 sizes for a TV that
//! stretches it to 16:9), so the boxes looked a third too wide. Each piece is drawn `sx` as wide about its anchor (its picture or window
//! corner) and the middle of the box rows (the weapon-level meter) `sx` as wide about the picture's centre: the HUD keeps the shape it has in
//! the game's 4:3 picture, at the place the game puts it.
//! [b62] The picture rect is the caller's (a letterboxed picture: 16:10 windows, the Steam Deck, the Aspect ratio row; review M1). At the
//! scale 100 % the band of the box rows is covered exactly once (piece, then its fill up to the middle, the middle, the other fill, the other
//! piece; a side without a piece is filled from the outer column), so a uniform layer over the whole picture (a fade, the pause dimming)
//! keeps its level everywhere (hud_layout.rs accepts such a picture for the square HUD; review M3).
//! [b64] Bottom boxes (the arena's round counter, user 2026-11-27 "Make it square"): a second band of segments counted from the
//! picture's BOTTOM edge (`quads_tb` `bot`), drawn as the top band mirrored: the pieces anchored to the bottom corners, the rows between
//! the two bands as the game draws them.
use rac_engine::overlay::Quad;

/// Rows `v0 .. v1` (fractions of the picture's height) with a left box piece `l` wide and a right box piece `r` wide (0 = none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
	pub v0: f32,
	pub v1: f32,
	pub l: f32,
	pub r: f32,
}

/// The quads of texture `tex` (`tw` x `th` texels) drawn into the picture rect `pic` (x, y, w, h in window pixels) of a window `sw` x `sh`:
/// segments `segs` (contiguous from row 0, at least one piece) at `scale`, `sx` = the extra width factor of the square HUD (1 = as the game
/// draws it). None = the picture rect is not inside the window or the segments are not usable.
#[allow(clippy::too_many_arguments)]
pub fn quads(tex: usize, sw: f32, sh: f32, pic: [f32; 4], tw: u32, th: u32, corners: bool, scale: f32, sx: f32, segs: &[Seg]) -> Option<Vec<Quad>> {
	quads_tb(tex, sw, sh, pic, tw, th, corners, scale, sx, segs, &[])
}

/// [b64] What one band is drawn with (`band`).
struct Ctx {
	tex: usize,
	x0: f32,
	py: f32,
	pw: f32,
	ph: f32,
	s: f32,
	sx: f32,
	ax_l: f32,
	ax_r: f32,
	htx: f32,
}

/// [b64] `quads` with a top band `top` (contiguous from row 0) and a bottom band `bot` (its rows counted from the picture's BOTTOM edge:
/// `v0 .. v1` = fractions of the height above the bottom, contiguous from 0); either may be empty, not both. One scale for both bands.
#[allow(clippy::too_many_arguments)]
pub fn quads_tb(tex: usize, sw: f32, sh: f32, pic: [f32; 4], tw: u32, _th: u32, corners: bool, scale: f32, sx: f32, top: &[Seg], bot: &[Seg]) -> Option<Vec<Quad>> {
	let ht = top.last().map_or(0.0, |s| s.v1);
	let hb = bot.last().map_or(0.0, |s| s.v1);
	let [x0, py, pw, ph] = pic;
	let inside = pw > 1.0 && ph > 1.0 && x0 >= -0.5 && py >= -0.5 && x0 + pw <= sw + 0.5 && py + ph <= sh + 0.5;
	// [b67 n4] Pieces that would overlap (l + r > 1, e.g. after hud_cut.rs `add_clean` moved both inner edges) are refused here with the
	// rest of the too-wide rows; NaN fractions too (they passed the comparisons). [b68 n4-67] Any non-finite fraction (l = -inf with a
	// finite r summed to -inf and passed).
	let bad = |segs: &[Seg]| segs.iter().any(|s| !(s.v1 > s.v0) || !(s.l + s.r <= 0.95) || ![s.v0, s.v1, s.l, s.r].iter().all(|f| f.is_finite()));
	if !inside || (top.is_empty() && bot.is_empty()) || !(0.0..=1.0).contains(&(ht + hb)) || !(0.25..=1.0).contains(&sx) || bad(top) || bad(bot) {
		return None;
	}
	let (x0, py) = (x0.max(0.0), py.max(0.0));
	// [b68 n4-67] The widest pieces from the clamped segments (the ones drawn).
	let (top, bot) = (clamped(top), clamped(bot));
	let (lmax, rmax) = top.iter().chain(&bot).fold((0.0f32, 0.0f32), |a, s| (a.0.max(s.l), a.1.max(s.r)));
	let s = if lmax + rmax > 0.0 { scale.min(if corners { sw } else { pw } / ((lmax + rmax) * pw * sx)) } else { scale };
	let (ax_l, ax_r) = if corners { (0.0, sw) } else { (x0, x0 + pw) };
	let c = Ctx { tex, x0, py, pw, ph, s, sx, ax_l, ax_r, htx: 0.5 / tw.max(1) as f32 };
	let q = |rect: [f32; 4], uv: [f32; 4]| Quad { tex, rect, uv, colour: [1.0; 4], angle: 0.0, corners: None };
	let mut out = Vec::new();
	// The margins beside the picture: the stretched outer columns.
	let right = sw - x0 - pw;
	// [b126 Q5g] Rows cut at the picture's edge (engine `gscap::edge_cut`, rac-rs#132 class) get no margin on that side.
	let (cut, (lf, rf)) = (rac_engine::gscap::edge_cut::published(), (rac_engine::gscap::edge_cut::LEFT, rac_engine::gscap::edge_cut::RIGHT));
	for (on, flag, mx, mw, u) in [(x0 > 0.5, lf, 0.0, x0, c.htx), (right > 0.5, rf, x0 + pw, right, 1.0 - c.htx)] {
		for (a, b) in if on { super::wide_sides::runs(cut.as_deref(), flag) } else { Vec::new() } {
			out.push(q([mx, a * sh, mw, (b - a) * sh], [u, a, u, b]));
		}
	}
	// Rows between the bands: the picture as the game draws it.
	if ht + hb < 1.0 {
		out.push(q([x0, py + ht * ph, pw, (1.0 - ht - hb) * ph], [0.0, ht, 1.0, 1.0 - hb]));
	}
	let mut pieces = Vec::new();
	band(&c, &top, false, &mut out, &mut pieces);
	band(&c, &bot, true, &mut out, &mut pieces);
	out.extend(pieces);
	Some(out)
}

/// [b67 n4] The segments with each piece width in 0 ..= 1 and the left piece + the right piece never wider than the picture (a negative
/// width is no piece), so the two pieces of a row never cover the same columns.
fn clamped(segs: &[Seg]) -> Vec<Seg> {
	segs.iter()
		.map(|g| {
			let l = g.l.clamp(0.0, 1.0);
			Seg { l, r: g.r.clamp(0.0, 1.0 - l), ..*g }
		})
		.collect()
}

/// [b64] One band's quads (the fills into `out`, the box pieces into `pieces`, drawn last), computed as a top band; `flip` mirrors them
/// about the picture's middle row (rects and texture rows alike), which makes a bottom band of segments counted from the bottom.
fn band(c: &Ctx, segs: &[Seg], flip: bool, out: &mut Vec<Quad>, pieces: &mut Vec<Quad>) {
	let (x0, py, pw, ph, s, sx, htx) = (c.x0, c.py, c.pw, c.ph, c.s, c.sx, c.htx);
	let q = |rect: [f32; 4], uv: [f32; 4]| {
		let (rect, uv) = if flip { ([rect[0], 2.0 * py + ph - rect[1] - rect[3], rect[2], rect[3]], [uv[0], 1.0 - uv[3], uv[2], 1.0 - uv[1]]) } else { (rect, uv) };
		Quad { tex: c.tex, rect, uv, colour: [1.0; 4], angle: 0.0, corners: None }
	};
	let (lmin, rmin) = segs.iter().fold((1.0f32, 1.0f32), |a, s| (if s.l > 0.0 { a.0.min(s.l) } else { a.0 }, if s.r > 0.0 { a.1.min(s.r) } else { a.1 }));
	// A piece's width on screen: `w` (fraction of the picture's width) at the scale and the square factor.
	let pwx = |w: f32| w * pw * s * sx;
	// Where column `u` (fraction of the picture's width) of the middle lands: squeezed about the picture's centre.
	let cx = x0 + 0.5 * pw;
	let mid_x = |u: f32| cx + (x0 + u * pw - cx) * sx;
	let (ax_l, ax_r) = (c.ax_l, c.ax_r);
	// At 100 % every piece stays in its own rows, so each segment's fill starts at its own piece (exact cover); a scaled piece leaves other
	// rows, so the fill starts beside the narrowest one.
	let exact = s == 1.0;
	let (mut dest_l, mut dest_r) = (Vec::new(), Vec::new());
	for g in segs {
		let (y, hh) = (py + g.v0 * ph, (g.v1 - g.v0) * ph);
		// The middle of the rows, in place (`sx` < 1: squeezed about the picture's centre).
		let (m0, m1) = (mid_x(g.l), mid_x(1.0 - g.r));
		if m1 - m0 > 0.01 {
			out.push(q([m0, y, m1 - m0, hh], [g.l, g.v0, 1.0 - g.r, g.v1]));
		}
		let (dy, dh) = (py + g.v0 * ph * s, hh * s);
		if g.l > 0.0 {
			// Beside the piece: from its new inner edge to where the middle now starts, a stretch of its inner column.
			let (from, to) = (ax_l + pwx(if exact { g.l } else { lmin }), m0);
			if to - from > 0.01 {
				out.push(q([from, y, to - from, hh], [g.l - htx, g.v0, g.l - htx, g.v1]));
			}
			dest_l.push(q([ax_l, dy, pwx(g.l), dh], [0.0, g.v0, g.l, g.v1]));
		} else if m0 - x0 > 0.01 {
			// No piece in these rows: what the squeezed middle leaves at the picture's edge, a stretch of the outer column.
			out.push(q([x0, y, m0 - x0, hh], [htx, g.v0, htx, g.v1]));
		}
		if g.r > 0.0 {
			let (from, to) = (m1, ax_r - pwx(if exact { g.r } else { rmin }));
			if to - from > 0.01 {
				out.push(q([from, y, to - from, hh], [1.0 - g.r + htx, g.v0, 1.0 - g.r + htx, g.v1]));
			}
			dest_r.push(q([ax_r - pwx(g.r), dy, pwx(g.r), dh], [1.0 - g.r, g.v0, 1.0, g.v1]));
		} else if x0 + pw - m1 > 0.01 {
			out.push(q([m1, y, x0 + pw - m1, hh], [1.0 - htx, g.v0, 1.0 - htx, g.v1]));
		}
	}
	// Under the pieces that shrank (scale < 1): [b67] the fill beside them carried on in place (each segment's inner column, HUD free and
	// add-checked over all its rows), from the edge to where the fill beside them starts. Was: a stretch of the last piece row, which in
	// the flights is the radar's top tab (a solid pale-blue block above the shrunken radar, tour b66_fl_scale75). [b68 n1-67] Over each
	// piece segment's own rows minus the rows the shrunken pieces of that side cover (was: rows `end * s .. end` only, which left a hole
	// in a piece segment above a segment without a piece). Rows of a segment without a piece on that side are already filled.
	if s < 1.0 {
		for left in [true, false] {
			let piece = |g: &Seg| if left { g.l } else { g.r };
			let drawn: Vec<(f32, f32)> = segs.iter().filter(|g| piece(g) > 0.0).map(|g| (g.v0 * s, g.v1 * s)).collect();
			for g in segs.iter().filter(|g| piece(g) > 0.0) {
				for (a, b) in uncovered(g.v0, g.v1, &drawn) {
					let (w, (y, hh)) = (pwx(if left { lmin } else { rmin }), (py + a * ph, (b - a) * ph));
					let (x, u) = if left { (ax_l, g.l - htx) } else { (ax_r - w, 1.0 - g.r + htx) };
					out.push(q([x, y, w, hh], [u, a, u, b]));
				}
			}
		}
	}
	pieces.extend(dest_l);
	pieces.extend(dest_r);
}

/// [b68 n1-67] The parts of rows `v0 .. v1` that no range of `drawn` covers (in order).
fn uncovered(v0: f32, v1: f32, drawn: &[(f32, f32)]) -> Vec<(f32, f32)> {
	let mut cov: Vec<(f32, f32)> = drawn.iter().map(|&(a, b)| (a.max(v0), b.min(v1))).filter(|&(a, b)| b > a).collect();
	cov.sort_by(|x, y| x.0.total_cmp(&y.0));
	let (mut out, mut at) = (Vec::new(), v0);
	for (a, b) in cov {
		if a > at {
			out.push((at, a));
		}
		at = at.max(b);
	}
	if v1 > at {
		out.push((at, v1));
	}
	out
}

#[cfg(test)]
#[path = "hud_steps_tests.rs"]
mod tests;
