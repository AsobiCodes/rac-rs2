//! DIRECT electric strips. Joba 0504 and the Zodiac both emit pairs of four-corner
//! strips: white / tint / grey / grey, then tint / clear / tint / tint. The latter
//! is the wide halo. This signature survives texture relocation and colour changes.
use crate::wfx_guns::{T_STRAND, T_BRANCH};
use rac_engine::gsfull::layer_tris::LayerTri;
use rac_engine::viewer::gpu::layer_fx::WorldTri;
use rac_engine::viewer::wfx::{feed::{self, WfxPoint}, look_arc};

type Colour = [u8; 4];
type Pos = [f32; 3];
const WHITE: Colour = [255, 255, 255, 127];
const GREY: Colour = [127; 4];
const CLEAR: Colour = [0; 4];

fn signature([a, b, c]: [Colour; 3]) -> bool {
	(a == WHITE && c == GREY) || (b == GREY && c == GREY && a != GREY)
		|| (a == c && a != CLEAR && b == CLEAR) || (a == CLEAR && b != CLEAR && b == c)
}

pub(super) fn accept(col: [Colour; 3]) -> bool {
	signature(col) && feed::wanted() && crate::fx_rows::wfx_on() && super::ov_fire::gate()
}

#[derive(Default)]
pub(super) struct Strips(Vec<(usize, Colour, u8)>);

fn mid(a: Pos, b: Pos) -> Pos {
	std::array::from_fn(|k| (a[k] + b[k]) * 0.5)
}

fn distance(a: Pos, b: Pos) -> f32 {
	(0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}

fn paired(quad: [&LayerTri; 4]) -> Option<(Colour, u8)> {
	let [a, b, c, d] = quad;
	let energy = a.fixed_add?;
	if b.fixed_add != Some(energy) || c.fixed_add.is_none() || c.fixed_add != d.fixed_add {
		return None;
	}
	let tint = a.v[1].rgba;
	let expected = [[WHITE, tint, GREY], [tint, GREY, GREY], [tint, CLEAR, tint], [CLEAR, tint, tint]];
	if !quad.iter().zip(expected).all(|(t, cols)| t.id == a.id && t.v.each_ref().map(|p| p.rgba) == cols) {
		return None;
	}
	let joins = |x: &LayerTri, y: &LayerTri| x.v[1..].iter().zip(&y.v).all(|(p, q)| (p.px, p.py, p.z) == (q.px, q.py, q.z));
	(joins(a, b) && joins(c, d)).then_some((tint, energy))
}

impl Strips {
	#[cfg(test)]
	pub(super) fn len(&self) -> usize { self.0.len() }

	pub(super) fn clear(&mut self) {
		self.0.clear();
	}

	pub(super) fn note(&mut self, tris: &[LayerTri], src: &[usize]) {
		self.clear();
		for (i, q) in src.windows(4).enumerate() {
			if tris[q[0]].fixed_add.is_none() { continue; }
			if let Some((tint, power)) = paired([&tris[q[0]], &tris[q[1]], &tris[q[2]], &tris[q[3]]]) {
				self.0.push((i, tint, power));
			}
		}
	}

	/// Use the actual placed corners, including the view's motion. Preserve a whole
	/// strip if either layer is incomplete. No pairing by texture address or level.
	pub(super) fn points(&self, shown: &[WorldTri], drop: &mut [bool], field: u64) -> Vec<WfxPoint> {
		let mut out = Vec::new();
		if self.0.is_empty() || !feed::wanted() || !crate::fx_rows::wfx_on() { return out; }
		let mut spans = Vec::new();
		let mut last = None;
		for &(i, tint, power) in &self.0 {
			let Some(q) = shown.get(i..i + 4) else { continue };
			let a = mid(q[0].pos[0], q[0].pos[1]);
			let b = mid(q[1].pos[1], q[1].pos[2]);
			let len = distance(a, b);
			if !len.is_finite() || len > 100.0 { continue; }
			if last != Some((a, tint, power)) {
				if let Some((_, c, f)) = last {
					emit(&spans, c, f, field, &mut out);
				}
				spans.clear();
			}
			last = Some((b, tint, power));
			spans.push((a, b));
			drop[i..i+4].fill(true);
		}
		if let Some((_, c, f)) = last { emit(&spans, c, f, field, &mut out); }
		out
	}
}

fn emit(spans: &[(Pos, Pos)], tint: Colour, power: u8, field: u64, out: &mut Vec<WfxPoint>) {
	let length: f32 = spans.iter().map(|&(a, b)| distance(a, b)).sum();
	let large = length >= 2.0;
	let gain = (power as f32 / 96.0).min(1.0).sqrt();
	let peak = tint[..3].iter().copied().max().unwrap_or(1).max(1) as f32;
	let rgb = Some(std::array::from_fn(|k| gain * (0.36 + 0.74 * tint[k] as f32 / peak)));
	let seed = (field as u32).wrapping_mul(7919) ^ out.len() as u32;
	let mut push = |tag, pos, to| {
		out.push(WfxPoint { tag, id: out.len() as u32, pos, to: Some(to), rgb, normal: None });
	};
	// Preserve the retail bend points on long arcs. A tight crackle has 23 tiny
	// spans too: group those so that adjacent flares don't burn out the contact.
	let mut main = Vec::new();
	for group in spans.chunks(if large { 2 } else { 4 }) {
		let (a, b) = (group[0].0, group[group.len()-1].1);
		if large { main.push((a, b)); }
		push(if large { T_STRAND } else { T_BRANCH }, a, b);
	}
	if large && spans.len() >= 5 {
		let mut forks = Vec::new();
		look_arc::forks(&main, 3, (length * 0.12).min(1.5), seed, &mut forks);
		for (a, b) in forks { push(T_BRANCH, a, b); }
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn both_dumps_match_and_ordinary_glows_do_not() {
		for t in [[0, 0, 255, 128], [125, 0, 130, 68]] {
			for c in [[WHITE, t, GREY], [t, GREY, GREY], [t, CLEAR, t], [CLEAR, t, t]] {
				assert!(signature(c));
			}
			assert!(!signature([t; 3]));
		}
		assert!(!signature([GREY; 3]));
	}

	#[test]
	fn paths_keep_contacts_and_branch_without_crossing_between_bolts() {
		let spans: Vec<_> = (0..23).map(|i| ([i as f32, 0., 0.], [(i+1) as f32, 0., 0.])).collect();
		let mut out = Vec::new();
		emit(&spans, [0, 0, 255, 128], 78, 99, &mut out);
		assert_eq!(out[0].pos, spans[0].0);
		assert_eq!(out[11].to, Some(spans[22].1));
		assert!(out[12..].iter().any(|p| p.tag == T_BRANCH));
		assert!(out.iter().enumerate().all(|(i, p)| p.id == i as u32));
	}
}
