//! Vegetation (viewer/vegfx.rs): what may and may not grow plants, apart from the terrain's own grass test.
//!
//! - Grass blocks (`tie_blocks`): on the swamp levels a tie is a raised grass bed only when it stands at least `BLOCK_MIN_H` tall. Retail gives a
//!   block's top no floor of its own, so a block skips the floor test; a thin slab is no bed. Umbris' pump room holds seven
//!   62 x 62 m slabs 1.2 m thick (ties 1116..1122, one per water level) textured all over with the pale-green water texture;
//!   as "blocks" they grew bright grass on the water and on the dark metal floor beside it (the YouTuber's picture, v0.3.1).
//! - Dark swamp ground (`Cover::lit_green`): the baked shade of a swamp level is so dark that the ground's green no longer
//!   passes the grass test as drawn; the shade is lifted to `SWAMP_LUM` for the green test only, and the swamp plants are
//!   sparser (`SWAMP_DENSITY`) and carry no flower heads.

use super::*;

/// The least height (m) of a grass block: Eudora's lowest raised bed is 3.4 m, Umbris' water slabs are 1.2-1.3 m.
const BLOCK_MIN_H: f32 = 2.0;
/// The luminance the shade is lifted to for the green test, and the most it is lifted by.
const SWAMP_LUM: f32 = 0.8;
const SWAMP_LIFT_MAX: f32 = 4.0;
/// The blade density of a swamp level against the Vegetation row's.
const SWAMP_DENSITY: f32 = 0.8;
/// The smallest ground texture (side, texels) a swamp's plants grow on (the 32 x 32 ones are effects).
const GROUND_MIN: usize = 64;
/// A grass-textured tie top (a water slab) from this far below (m) to this far above a ground point puts it under or on the water.
const SLAB_MIN: f32 = -2.5;
const SLAB_REACH: f32 = 40.0;
/// How far (m) the water of a slab reaches past its footprint.
const SLAB_MARGIN: f32 = 40.0;
/// The mark of a thin grass tie (a water slab) among the ids of `Cover::blocks`.
const SLAB_FLAG: u32 = 1 << 31;
/// The patch noise (`patch_noise`, 0..1) the tufts start growing at, and the rise over which they thicken to full.
const TUFT_FROM: f32 = 0.38;
const TUFT_RISE: f32 = 0.17;
/// The tuft blade colour (unit luminance 0.446) at the luminance of the ground under it, and the most it may brighten.
const TUFT_COL: [f32; 3] = [0.30, 0.46, 0.14];
const TUFT_BOOST: f32 = 0.6;
/// The least baked shade luminance of the ground a tuft grows on (the ground drowned in the dark of the pump room is not lit).
const TUFT_LIT: f32 = 0.3;

pub(super) fn is_swamp(level: usize) -> bool {
	(crate::looks::get().swamp)(level)
}

/// The share of the opaque texels of `t` that are `leafy` (moss and the like).
pub(super) fn moss_share(t: &Texture) -> f32 {
	let (mut n, mut m) = (0usize, 0usize);
	for p in t.rgba.iter().filter(|p| p[3] >= 128) {
		n += 1;
		m += leafy([p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32]) as usize;
	}
	m as f32 / n.max(1) as f32
}

/// Whether the ground texture `t` of level `level` is tried for swamp plants without being a grass texture: any ground texture of a swamp
/// level. The baked shade of the dark swamp tints the textures (a blue-grey one is drawn olive), so the texture alone says nothing;
/// the per-texel test of the ground as drawn (`Cover::grows`) decides.
pub(super) fn mossy(level: usize, t: &Texture) -> bool {
	is_swamp(level) && t.w >= GROUND_MIN && t.h >= GROUND_MIN
}

/// How a texture's detail is spread (`leaf_detail`): the mean luminance step between neighbouring texels (bytes), and the share of its
/// 8 x 8 texel blocks that are flat (luminance range under `FLAT_RANGE`). Grass and leaves are noisy everywhere; painted metal,
/// sand and stone are smooth with a few hard edges.
pub(super) fn detail(t: &Texture) -> (f32, f32, f32) {
	let (w, h) = (t.w, t.h);
	if w < 8 || h < 8 {
		return (0.0, 0.0, 0.0);
	}
	let l = |x: usize, y: usize| {
		let p = t.rgba[(y % h) * w + x % w];
		0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32
	};
	let mut step = 0.0;
	// The edge profile of the tile's interior only: the step across the wrap-around border is a seam, not a panel edge. A grass tile
	// with dirt patches ends in a mismatched border (a "line" of 6 - 13 on Barlow's 18 / 23 / 24 / 28), a metal panel's rim at the
	// border is the same thing, so the border cannot tell them apart; the panel's own ribs and borders inside the tile can.
	let (mut rows, mut cols) = (vec![0.0f32; h - 1], vec![0.0f32; w - 1]);
	for y in 0..h {
		for x in 0..w {
			let (dx, dy) = ((l(x, y) - l(x + 1, y)).abs(), (l(x, y) - l(x, y + 1)).abs());
			step += dx + dy;
			if y + 1 < h {
				rows[y] += dy / (w - 1) as f32;
			}
			if x + 1 < w {
				cols[x] += dx / (h - 1) as f32;
			}
		}
	}
	// Hard straight edges (panel borders, ribs, rivets in a row): one row or column carries far more edge than the average.
	let peak = |v: &[f32]| v.iter().cloned().fold(0.0, f32::max) / (v.iter().sum::<f32>() / v.len() as f32).max(0.05);
	let line = peak(&rows).max(peak(&cols));
	let (mut flat, mut blocks) = (0usize, 0usize);
	for by in 0..h / 8 {
		for bx in 0..w / 8 {
			let (mut lo, mut hi) = (f32::MAX, f32::MIN);
			for y in 0..8 {
				for x in 0..8 {
					let v = l(bx * 8 + x, by * 8 + y);
					lo = lo.min(v);
					hi = hi.max(v);
				}
			}
			blocks += 1;
			flat += (hi - lo < FLAT_RANGE) as usize;
		}
	}
	(step / (2 * w * h) as f32, flat as f32 / blocks.max(1) as f32, line)
}

/// A block of 8 x 8 texels counts as flat under this luminance range (bytes).
const FLAT_RANGE: f32 = 14.0;

/// The ground textures of a level without terrain mip chains (R&C2's plain meshes) the planner may plant on: with the earthy blue share
/// of grass and soil (blue at most `BLUE_MAX` of green: grey-green metal and stone sit at 0.8-0.9), not hard-edged (`detail().2`, the
/// interior edge line, under `LINE_MAX`: panel borders, ribs and rivets make painted metal, whose olive tints pass the green test) and
/// not featureless (`FEATURELESS_STEP` / `FEATURELESS_FLAT`: grass is noisy, a smudge of flat dark olive is a floor or a shadow).
/// Measured over the 27 levels of R&C2 (RAC2_VEG_CENSUS, handoff_N3.md / handoff_Q6.md; test `grass_rule_on_measured_textures`):
/// interior line of every grass texture (Barlow's dirt-patched 18 / 23 / 24 / 28 included) is at most 3.7 (16:2), of every painted-metal
/// texture that passes the blue test at least 5.1.
pub(super) fn grass_like(t: &Texture, mean: [f32; 3]) -> bool {
	let (step, flat, line) = detail(t);
	grass_measures(mean, step, flat, line)
}

/// `grass_like` on the measures (`detail`'s step, flat share and line peak) and the texture's mean colour (bytes).
pub(super) fn grass_measures(mean: [f32; 3], step: f32, flat: f32, line: f32) -> bool {
	mean[2] <= BLUE_MAX * mean[1].max(1.0) && line < LINE_MAX && !(step < FEATURELESS_STEP && flat > FEATURELESS_FLAT)
}

const LINE_MAX: f32 = 4.0;
const BLUE_MAX: f32 = 0.78;
/// A texture with a mean neighbour step under this and more than this share of flat 8 x 8 blocks has no grain at all.
const FEATURELESS_STEP: f32 = 0.85;
const FEATURELESS_FLAT: f32 = 0.85;

/// Earthy ground (bytes): olive, khaki and sandy browns, where green is not far under red and clearly over blue. Not the bluish
/// metal and rock, not the orange of lava and glow, not the red-brown of dirt.
fn soil(c: [f32; 4]) -> bool {
	let (r, g, b) = (c[0], c[1], c[2]);
	g >= 12.0 && g >= r * 0.80 && g >= b * 1.15 && g - b >= 8.0
}

/// How much of full density a grass tuft has where the patch noise `nz` (0..1) is: none below `TUFT_FROM`, all `TUFT_RISE` above it.
fn tuft_cover(nz: f32) -> f32 {
	((nz - TUFT_FROM) / TUFT_RISE).clamp(0.0, 1.0)
}

/// Whether a tie of this height is tall enough to be a raised grass block. Only the swamp levels ask for a height: elsewhere every
/// tie with a flat top counts, as in retail (Novalis' 1.2-2 m hedges and rocks carry their own plants).
fn tall_enough(level: usize, zlo: f32, zhi: f32) -> bool {
	!is_swamp(level) || zhi - zlo >= BLOCK_MIN_H
}

/// The factor the shade is lifted by for the green test: 1 for a swamp's light ground and above, up to `SWAMP_LIFT_MAX`.
fn lift(shade_lum: f32) -> f32 {
	(SWAMP_LUM / shade_lum.max(1e-3)).clamp(1.0, SWAMP_LIFT_MAX)
}

impl Cover<'_> {
	/// `seen` with the shade lifted (swamp levels).
	fn lifted(seen: [f32; 4], shade: [f32; 3]) -> [f32; 4] {
		let k = lift(lum(shade));
		[(seen[0] * k).min(255.0), (seen[1] * k).min(255.0), (seen[2] * k).min(255.0), seen[3]]
	}

	/// Whether the ground drawn as `seen` (texel x baked `shade`) is grass: `green`; on a swamp level the shade is lifted first
	/// and the test is the dark-tolerant `leafy` or earthy `soil` (the dirt margin and the cover tests use this one).
	pub(super) fn lit_green(&self, seen: [f32; 4], shade: [f32; 3]) -> bool {
		if !self.swamp {
			return green(seen);
		}
		let c = Self::lifted(seen, shade);
		leafy(c) || soil(c)
	}

	/// Whether a blade clump may grow at `p` (`r` its random 0..1): `lit_green`; on a swamp level the mossy ground always, the earthy
	/// ground only in the noise patches (a few metres across, thicker towards their middle) so the tufts come with bare gaps.
	pub(super) fn grows(&self, seen: [f32; 4], shade: [f32; 3], p: [f32; 3], r: f32) -> bool {
		if !self.swamp {
			return green(seen);
		}
		let c = Self::lifted(seen, shade);
		lum(shade) >= TUFT_LIT && (leafy(c) || (soil(c) && r < tuft_cover(patch_noise(p[0] + 313.0, p[1] - 71.0))))
	}

	/// The blade colour (`col`: ground texel x shade, 0..1) of a clump: unchanged, except on a swamp level over earthy ground, where
	/// the blades are dark olive green at the ground's brightness.
	pub(super) fn tint(&self, seen: [f32; 4], shade: [f32; 3], col: [f32; 3]) -> [f32; 3] {
		if !self.swamp || leafy(Self::lifted(seen, shade)) {
			return col;
		}
		let k = (lum(col) * TUFT_BOOST / lum(TUFT_COL)).min(1.0 / TUFT_COL[1]);
		TUFT_COL.map(|x| x * k)
	}

	/// Whether the point lies under or at the water of a water slab (the thin grass-textured ties of Umbris' pump room, marked with
	/// `SLAB_FLAG`): within `SLAB_MARGIN` m of the slab's footprint (the drawn water reaches past the slab) and from `SLAB_MIN` below to
	/// `SLAB_REACH` m under its top. Swamp levels only; the slabs have no collision, so the floor test cannot see the water.
	pub(super) fn under_slab(&self, p: [f32; 3]) -> bool {
		self.swamp
			&& self.slabs.iter().any(|&(lo, hi)| {
				let dz = hi[2] - p[2];
				(0..2).all(|k| p[k] > lo[k] - SLAB_MARGIN && p[k] < hi[k] + SLAB_MARGIN) && dz > SLAB_MIN && dz < SLAB_REACH
			})
	}

	/// The census line `veg: shrub faces ..` of RAC_VEG_LOG=1: how many shrub faces there are, how many have an authored texture chain
	/// and how many no texture at all.
	pub(super) fn log_shrub_faces(&self) {
		let (mut n, mut miss, mut chained) = (0, 0, 0);
		for s in self.shrubs {
			for &(k, _) in &s.mesh.faces {
				n += 1;
				let tk = k & crate::mobies::KEY_MASK & !shrubs::MATERIAL_BITS;
				chained += self.schains.get((tk & 0xff) as usize).is_some_and(|c| c.is_some()) as usize;
				miss += self.shrub_tex(k).0.is_none() as usize;
			}
		}
		eprintln!("veg: shrub faces {n}, chained {chained}, no texture {miss}");
	}

	/// The blade density factor of the level (`SWAMP_DENSITY` on a swamp, else 1).
	pub(super) fn density(&self) -> f32 {
		if self.swamp { SWAMP_DENSITY } else { 1.0 }
	}
}

/// The bounding boxes (lowest, highest corner of the LOD 0 positions) of the water slabs among `blocks`, made once per plan for
/// `Cover::under_slab`.
pub(super) fn slab_boxes(blocks: &std::collections::HashSet<u32>, ties: &[ties::LitTie]) -> Vec<([f32; 3], [f32; 3])> {
	let mut ids: Vec<u32> = blocks.iter().copied().filter(|ii| ii & SLAB_FLAG != 0).collect();
	ids.sort_unstable();
	ids.iter().map(|&ii| slab_box(&ties[(ii & !SLAB_FLAG) as usize].lods[0].positions)).collect()
}

fn slab_box(positions: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
	positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))))
}

/// The grass blocks among the ties (`Cover::blocks`): ties (on the swamp levels: at least `BLOCK_MIN_H` tall) with at least `BLOCK_TOP` m2 of flat
/// grass faces (a bush's rounded leaves have next to none). On the swamp levels the thin ones (the water slabs) are listed too,
/// their id marked with `SLAB_FLAG` (`Cover::under_slab`).
pub(super) fn tie_blocks(level: usize, tie_set: &[ties::LitTie], ttex: &HashMap<u32, &Texture>) -> std::collections::HashSet<u32> {
	let mut out = std::collections::HashSet::new();
	for ii in 0..tie_set.len() as u32 {
		let m = &tie_set[ii as usize].lods[0];
		let (zlo, zhi) = m.positions.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[2]), hi.max(p[2])));
		let flat: f32 = m
			.faces
			.iter()
			.filter(|(key, _)| ttex.contains_key(&(key & crate::mobies::KEY_MASK)))
			.map(|&(_, f)| {
				let [a, b, c] = f.map(|i| m.positions[i as usize]);
				let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
				let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
				let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
				let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
				if len > 1e-6 && n[2] / len >= BLOCK_FLAT { len * 0.5 } else { 0.0 }
			})
			.sum();
		if flat >= BLOCK_TOP {
			out.insert(if tall_enough(level, zlo, zhi) { ii } else { ii | SLAB_FLAG });
		}
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A tie whose LOD 0 holds `positions` (the other LODs and the rest are empty): all `slab_boxes` / `under_slab` read.
	fn tie(positions: Vec<[f32; 3]>) -> ties::LitTie {
		let mesh = |positions: Vec<[f32; 3]>| crate::mesh::Mesh {
			name: String::new(),
			positions,
			uvs: Vec::new(),
			faces: Vec::new(),
			colours: Vec::new(),
			lit: None,
			strip_phase: Vec::new(),
			normals: Vec::new(),
		};
		ties::LitTie {
			lods: [mesh(positions), mesh(Vec::new()), mesh(Vec::new())],
			morph: Default::default(),
			slots: Default::default(),
			cols: Vec::new(),
			cull: ties::TieCull { centre: [0.0; 3], radius: 1.0, dist: 1.0, lod: [1.0; 3], occ: (0, 0) },
		}
	}

	/// The old `under_slab` folded the slab's positions per query point. The real `slab_boxes` (flag filter, `& !SLAB_FLAG` index, tie
	/// lookup) feeding the real `Cover::under_slab` must answer like that fold over the flagged ties, and only for them.
	#[test]
	fn precomputed_slab_boxes_answer_like_the_per_point_fold() {
		let slab_pos: Vec<[f32; 3]> = (0..40).map(|i| [10.0 + (i * 7 % 13) as f32 * 4.6, -20.0 + (i * 5 % 11) as f32 * 5.6, 72.0 + (i % 2) as f32 * 1.2]).collect();
		let slab2_pos: Vec<[f32; 3]> = (0..30).map(|i| [-150.0 + (i * 3 % 7) as f32 * 9.0, 60.0 + (i * 5 % 9) as f32 * 3.0, 131.0 + (i % 2) as f32 * 1.3]).collect();
		// Tie 1 is a tall block (a block, no slab), tie 3 no block at all; both stand where a wrongly listed box would be seen.
		let block_pos: Vec<[f32; 3]> = vec![[200.0, 200.0, 54.8], [230.0, 230.0, 58.2]];
		let other_pos: Vec<[f32; 3]> = vec![[-300.0, -300.0, 10.0], [-260.0, -260.0, 40.0]];
		let tie_set = vec![tie(slab_pos.clone()), tie(block_pos.clone()), tie(slab2_pos.clone()), tie(other_pos.clone())];
		let blocks: std::collections::HashSet<u32> = [0 | SLAB_FLAG, 1, 2 | SLAB_FLAG].into_iter().collect();
		let boxes = slab_boxes(&blocks, &tie_set);
		assert_eq!(boxes.len(), 2, "only the two flagged ties: {boxes:?}");
		let fold = |pos: &[[f32; 3]]| pos.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
		assert_eq!(boxes, [fold(&slab_pos), fold(&slab2_pos)], "the boxes of ties 0 and 2, in id order");
		let (no_tex, no_chain) = (HashMap::new(), Vec::new());
		let cover = |swamp: bool| Cover {
			tf: HashMap::new(),
			sh: HashMap::new(),
			shrubs: &[],
			stex: &no_tex,
			schains: &no_chain,
			tg: HashMap::new(),
			ties: &tie_set,
			ttex: HashMap::new(),
			blocks: blocks.clone(),
			slabs: boxes.clone(),
			swamp,
		};
		let (swamp, dry) = (cover(true), cover(false));
		// The old per-point answer: fold the flagged ties' positions at every query.
		let old = |p: [f32; 3]| {
			blocks.iter().filter(|&&ii| ii & SLAB_FLAG != 0).any(|&ii| {
				let (lo, hi) = fold(&tie_set[(ii & !SLAB_FLAG) as usize].lods[0].positions);
				let dz = hi[2] - p[2];
				(0..2).all(|k| p[k] > lo[k] - SLAB_MARGIN && p[k] < hi[k] + SLAB_MARGIN) && dz > SLAB_MIN && dz < SLAB_REACH
			})
		};
		let (mut inside, mut near_block, mut near_other) = (0, 0, 0);
		for x in -90..=60 {
			for y in -60..=40 {
				for z in [60.0, 70.0, 73.5, 74.0, 100.0, 120.0, 131.0, 134.0, 160.0] {
					let p = [x as f32 * 3.1, y as f32 * 3.7, z];
					assert_eq!(swamp.under_slab(p), old(p), "{p:?}");
					assert!(!dry.under_slab(p), "a dry level has no water slabs: {p:?}");
					inside += old(p) as u32;
				}
			}
		}
		// Beside the tall block (tie 1) and the non-block (tie 3) there is no water, whatever the height.
		for z in [50.0, 56.0, 60.0, 80.0] {
			near_block += swamp.under_slab([215.0, 215.0, z]) as u32;
			near_other += swamp.under_slab([-280.0, -280.0, z]) as u32;
		}
		assert!(inside > 1000, "the test covers both answers ({inside})");
		assert_eq!((near_block, near_other), (0, 0), "only flagged ties make water");
	}

	#[test]
	fn slabs_are_no_blocks() {
		// A swamp level (R&C1: Umbris, 7).
		static SWAMP: crate::looks::Looks = crate::looks::Looks { swamp: |l| l == 7, ..crate::looks::NONE };
		crate::looks::with(&SWAMP, || {
			// Umbris' water slabs (1.2 and 1.3 m) are out, Eudora's lowest bed (3.4 m) and a tall block are in.
			assert!(!tall_enough(7, 72.0, 73.2));
			assert!(!tall_enough(7, 131.0, 132.3));
			assert!(tall_enough(7, 54.8, 58.2));
			// Off the swamp levels a thin tie still counts (Novalis' 1.2 m hedges).
			assert!(tall_enough(1, 82.8, 84.0));
			assert!(tall_enough(7, 30.1, 45.5));
		});
	}

	#[test]
	fn swamp_shade_lift() {
		// A bright ground is not lifted; a dark one is, up to the cap.
		assert_eq!(lift(1.0), 1.0);
		assert!((lift(0.4) - 2.0).abs() < 1e-5);
		assert_eq!(lift(0.05), SWAMP_LIFT_MAX);
		assert_eq!(lift(0.0), SWAMP_LIFT_MAX);
	}

	#[test]
	fn soil_is_olive_not_metal() {
		assert!(soil([93.0, 81.0, 58.0, 255.0]));
		assert!(soil([106.0, 89.0, 72.0, 255.0]));
		assert!(!soil([56.0, 63.0, 81.0, 255.0])); // bluish metal
		assert!(!soil([66.0, 65.0, 61.0, 255.0])); // grey rock
		assert!(!soil([122.0, 75.0, 0.0, 255.0])); // orange glow
		assert!(!soil([82.0, 58.0, 37.0, 255.0])); // red-brown dirt
	}

	#[test]
	fn tufts_come_in_patches() {
		assert_eq!(tuft_cover(0.1), 0.0);
		assert_eq!(tuft_cover(TUFT_FROM), 0.0);
		assert_eq!(tuft_cover(1.0), 1.0);
		assert!((tuft_cover(TUFT_FROM + TUFT_RISE * 0.5) - 0.5).abs() < 1e-5);
	}

	/// A 32 x 32 grass-like tile: a deterministic grain of `amp` bytes around `base`; `seam`: a smooth ramp down the tile, so the last row differs strongly
	/// from the first (a dirt-patched tile that does not wrap); `rib`: a hard bright row in the middle (a panel border).
	fn tile(base: [u8; 3], amp: i32, seam: bool, rib: bool) -> Texture {
		let (w, h) = (32usize, 32usize);
		let rgba = (0..w * h)
			.map(|n| {
				let (x, y) = (n % w, n / w);
				let g = ((x * 7 + y * 13 + x * y) % 9) as i32 * amp / 8 - amp / 2;
				let k = if seam { (y * 60 / (h - 1)) as i32 } else if rib && y == 16 { 90 } else { 0 };
				let c = |v: u8| (v as i32 + g + k).clamp(0, 255) as u8;
				[c(base[0]), c(base[1]), c(base[2]), 255]
			})
			.collect();
		Texture { w, h, rgba }
	}

	#[test]
	fn the_border_seam_is_no_panel_line_but_a_rib_is() {
		let grass = tile([90, 95, 69], 12, false, false);
		let seamed = tile([90, 95, 69], 12, true, false);
		let panel = tile([90, 95, 69], 12, false, true);
		let (l0, l1, l2) = (detail(&grass).2, detail(&seamed).2, detail(&panel).2);
		assert!(l1 < LINE_MAX && (l1 - l0).abs() < 0.5, "a mismatched border is no panel edge: {l0} {l1}");
		assert!(l2 > LINE_MAX * 1.5, "a rib in the middle is: {l2}");
		let mean = [90.0, 95.0, 69.0];
		assert!(grass_like(&seamed, mean) && !grass_like(&panel, mean));
		assert!(!grass_like(&tile([49, 53, 37], 0, false, false), [49.0, 53.0, 37.0]), "a featureless dark olive smudge");
	}

	/// The measured textures of R&C2 (census RAC2_VEG_CENSUS, probe RAC2_VEG_PROBE: handoff_Q6.md): (level:tex, mean colour, `detail`
	/// step, flat share, interior line peak, planted?).
	#[test]
	fn grass_rule_on_measured_textures() {
		#[rustfmt::skip]
		let table: &[(&str, [f32; 3], f32, f32, f32, bool)] = &[
			// Real grass, Barlow's dirt-patched ones (the seam made them "metal" in build 55) and the plain olive meadow.
			("4:18", [85.0, 88.0, 67.0], 2.4, 0.46, 1.8, true), ("4:23", [85.0, 89.0, 68.0], 1.9, 0.64, 1.7, true),
			("4:24", [88.0, 92.0, 71.0], 2.3, 0.43, 1.7, true), ("4:28", [87.0, 90.0, 67.0], 1.8, 0.66, 1.9, true),
			("4:27", [93.0, 100.0, 68.0], 1.0, 1.00, 1.4, true), ("4:29", [90.0, 95.0, 69.0], 2.2, 0.53, 1.8, true),
			("6:16", [99.0, 107.0, 57.0], 6.2, 0.00, 1.3, true), ("9:11", [77.0, 92.0, 56.0], 3.7, 0.09, 1.5, true),
			("12:69", [93.0, 99.0, 57.0], 3.4, 0.06, 1.5, true), ("18:29", [80.0, 87.0, 34.0], 4.7, 0.00, 1.3, true),
			("16:0", [48.0, 56.0, 22.0], 2.8, 0.18, 1.4, true), ("16:2", [69.0, 75.0, 53.0], 2.3, 0.29, 3.7, true),
			// Painted metal (olive / grey-green with panel ribs), sand and flat dark floor: no blades.
			("9:44", [84.0, 94.0, 68.0], 2.9, 0.31, 6.4, false), ("9:45", [76.0, 88.0, 67.0], 3.1, 0.29, 5.5, false),
			("9:46", [92.0, 102.0, 70.0], 2.7, 0.39, 6.1, false), ("18:1", [43.0, 49.0, 37.0], 0.9, 0.93, 13.4, false),
			("18:2", [43.0, 58.0, 44.0], 1.6, 0.59, 11.0, false), ("18:20", [90.0, 88.0, 62.0], 0.8, 0.91, 7.6, false),
			("14:65", [113.0, 120.0, 107.0], 1.0, 0.70, 15.8, false), ("0:29", [113.0, 120.0, 106.0], 1.1, 0.70, 14.2, false),
			("8:18", [160.0, 151.0, 131.0], 2.9, 0.06, 2.9, false), ("21:36", [112.0, 114.0, 98.0], 2.6, 0.43, 5.7, false),
			("21:35", [108.0, 111.0, 93.0], 1.8, 0.99, 1.3, false), ("21:34", [49.0, 53.0, 37.0], 0.7, 1.00, 1.3, false),
			("16:43", [49.0, 53.0, 37.0], 0.7, 1.00, 1.8, false),
		];
		for &(name, mean, step, flat, line, want) in table {
			assert_eq!(grass_measures(mean, step, flat, line), want, "texture {name}");
		}
	}
}
