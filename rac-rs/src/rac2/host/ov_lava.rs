//! [PC] b47 X2 (sweep D M8): the heat haze over R&C2's lava, as R&C1 has it over its lava oceans (engine heathaze.rs; Lighting
//! Enhanced with Graphics -> Fire Medium / High, the same rows; Classic or Fire Low / Off = no haze, the picture unchanged).
//! R&C2's lava is no ocean draw: level 14's lava is a GS world layer sheet, ALPHA 0x88 replace with ZMSK off [C: lane lav,
//! RAC_GSPIX q60903; `LayerTri::replace` + `zwrite`]. Its triangles' world points (`ov_layers::unproject_exact`, the sheet's own
//! depth) are kept per level in 2 m cells; a cell counts once it was seen in `SEEN` fields (a stray point of one field never makes
//! haze), and the cells of one height make one box (as R&C1's box over a whole ocean draw), so the haze does not follow the part of
//! the sheet the camera happens to see. The boxes go to the engine each field (viewer/haze_lava.rs). Joba (level 11, fg1 0512)
//! draws its lava without such a sheet [C: run b47/x2/runs/joba_kind, RAC2_OVLKIND: ALPHA 0x44 / 0x48 / 0x49 / 0x68 only]: no sheet
//! box (b132 gave it measured boxes, see below). `LAVA_LEVELS` = the levels whose replace sheets are proven lava.
//! [b132 PFE] Joba's arena lava is drawn as level geometry (no sheet), so its boxes are measured: the collision tree's flat floor of
//! surface id 1 under the arena (`TERRAIN_LAVA`; rac2/notes_water.md), handed on every live field of the level.
//! [b133 H] They are marked `haze_lava::surface_bound`: the shader hazes a pixel only when the surface it shows lies over a strip (the
//! lava, what stands on it), not the island ring, rocks or enemies seen across a strip (build 132 tour A item 2).
//! [b134 SN2] False boxes at walkway / pillar-top height (crust floating over the walkway in the Enhanced lava, haze and upscaler
//! depth there; b134 LV5): a cell kept the lowest and highest point it ever got and never expired, so one misplaced point lifted a
//! whole box's top for the rest of the level. Now (1) a triangle counts only when its colour is the lava's (`hot`: texel mean x vertex
//! colour, red over green and blue; the only replace + z-write kind on level 14 is the lava sheet itself, prog 8 ALPHA 0x8000000088
//! TEX0 0x80065985dd30b2d0 [C: RAC2_OVLKIND run `b134\SN2\runs\kind1`], so this guards any other); (2) cells are keyed by their 1 m
//! height band too, so a point at another height makes its own cell instead of stretching the lava's; (3) a confirmed cell that lies
//! in the middle of the view for `MISS` fields of a live sheet without a point of its own is dropped (a cell out of view stays: the
//! box does not flicker when the lava leaves the view).
//! [b135 L] Level 14's lava SINKS about 2 m and rises again (RAC2_LAVALOG run `b135\L\runs\l14log`, still camera: the box's
//! lowest point went 109.03 -> 107.39 over 390 fields while its top stayed 109.43). The cells kept the highest point ever, so the box
//! top hung over the sunk lava and the Enhanced look (drawn only where the scene lies at the box top) fell back to the Original
//! after ~150 fields (tour 134 A #1). A cell now holds its newest field's height, a column whose lava moved to the next band drops its
//! old cell at once and confirms the new one with its first field, and misses count in a row.

use super::ov_layers::unproject_exact;
use crate::scene::View;
use rac_engine::gsfull::layer_tris::LayerTri;
use std::collections::HashMap;

/// Levels whose replace + z-write layer sheets are lava [C: level 14, q60903].
const LAVA_LEVELS: &[i32] = &[14];
/// [b132 PFE] Lava drawn as level geometry, per level: the boxes (min x, y, z, max x, y, z; z = the lava surface) [C: the collision
/// tree of Joba's arena section (fg1 0509 / 0512 / 0539, res 0x1c0e00, `b132\PLANET\PFE\tools\lavamap.py`): 798 faces of surface id 1,
/// all at z 418.5, x 517.6..583.4, y 629.6..717.2, round an island (x 536..564, y 657..690, floor 419.8 where the hero stands) that
/// has none; the other sections' tree has no face within 45 m of it (fg1 0477 / 0534 / 0545)]. Four strips round the island, so the
/// hot layer (1.6 m) is not laid over the island floor 1.3 m above the lava. Id 1 is no lava flag in R&C2 (Barlow's race, Boldan,
/// Maktar, Endako and Dobbo have id-1 floors that are not lava): only levels proven by their picture are listed.
const TERRAIN_LAVA: &[(i32, &[[f32; 6]])] = &[(
	11,
	&[
		[517.6, 629.6, 418.5, 583.4, 657.0, 418.5],
		[517.6, 689.9, 418.5, 583.4, 717.25, 418.5],
		[517.6, 657.0, 418.5, 536.0, 689.9, 418.5],
		[564.0, 657.0, 418.5, 583.4, 689.9, 418.5],
	],
)];

/// The measured geometry-lava boxes of `level` (empty: none).
fn terrain_lava(level: i32) -> &'static [[f32; 6]] {
	TERRAIN_LAVA.iter().find(|t| t.0 == level).map_or(&[], |t| t.1)
}

/// Joba's collision floor stays at 418.5 even when the arena floods. The central
/// lift (class 0xe5d) moves from 419.76 to 421.27. A camera lowered over the
/// outer floor sees the raised sheet down to 420.65, then steel at 420.60
/// (PAL 0509). In 0504 the low floor remains visible down to 418.55.
/// Keep the four original strips in the dry layout. In the raised layout
/// use one continuous surface, letting the depth and colour tests mask the
/// surviving platforms. Stacking the two heights would double the glow.
fn geometry_boxes(level: i32, centre: Option<[f32; 3]>) -> Vec<[f32; 6]> {
	use rac_engine::viewer::haze_lava::surface_bound;
	if let (11, Some([x, y, z])) = (level, centre) {
		if (x - 551.0).abs() < 0.5 && (y - 674.0).abs() < 0.5 && (419.8..=421.5).contains(&z) {
			let rise = ((z - 419.76) / (421.27 - 419.76)).clamp(0.0, 1.0);
			let top = 418.5 + rise * (420.625 - 418.5);
			if top > 419.8 {
				return vec![surface_bound([517.6, 629.6, top, 583.4, 717.25, top])];
			}
			return terrain_lava(level).iter().copied().map(|mut b| {
				b[5] = top;
				surface_bound(b)
			}).collect();
		}
	}
	terrain_lava(level).iter().copied().map(surface_bound).collect()
}
/// Cell size (world units, x / y), the reach from the eye a point is kept within, one box's height band, the fields a cell must be
/// seen in, and the most boxes (the engine's `MAX_LAVA`).
const CELL: f32 = 2.0;
const REACH: f32 = 80.0;
const BAND: f32 = 1.0;
const SEEN: u32 = 2;
const MOST: usize = 4;
/// [b134 SN2] The fields a confirmed cell may sit in the view's middle (`MARGIN` of the half screen, in front, within `REACH`) without
/// a point before it is dropped, and the fields an unconfirmed cell is kept after its last point.
const MISS: u32 = 30;
const STALE: u64 = 600;
const MARGIN: f32 = 0.8;
/// [b134 SN2] The texel means kept per level (an animated texture has a few ids); over it the cache starts again.
const TEX_CACHE: usize = 256;
/// [b135 L] How far (m) a confirmed cell's height may move before the boxes are made again.
const MOVED: f32 = 0.03;
/// [b135 L] `in_view` counts misses only within this share of `REACH`: a cell at the reach's edge whose points lie just past it
/// (points are cut by their own distance, the test takes the cell's middle) does not expire with the camera standing still.
const VIEW_REACH: f32 = 0.85;

#[derive(Clone, Copy)]
struct Cell {
	lo: f32,
	hi: f32,
	fields: u32,
	last: u64,
	/// [b134 SN2] Live fields in a row with the cell in the view's middle and no point of its own.
	miss: u32,
	/// [b135 L] `lo` / `hi` when the boxes were last made (NaN: not in them yet).
	built: (f32, f32),
}

/// The lava seen on this level, and the boxes made of it.
#[derive(Default)]
pub(super) struct Lava {
	level: i32,
	/// Key: x and y cell, 1 m height band (`BAND`).
	cells: HashMap<(i32, i32, i32), Cell>,
	/// [b134 SN2] Texel mean (0..1) per texture id (`hot`).
	tex_mean: HashMap<u64, [f32; 3]>,
	boxes: Vec<[f32; 6]>,
	dirty: bool,
	/// The engine holds a non-empty list.
	handed: bool,
}

impl Lava {
	/// One GS frame (host/frame.rs, after `Layers::update`): `level` the game's, `live` = this frame's layers and their camera when
	/// the engine draws them (an overlay field with the world shown), `frozen` = a held menu field (the boxes stay, as the layers do).
	pub(super) fn field(&mut self, level: i32, centre: Option<[f32; 3]>, field: u64, live: Option<(&[LayerTri], &View)>, frozen: bool) {
		if level != self.level {
			*self = Lava { level, handed: self.handed, ..Lava::default() };
		}
		if frozen {
			return;
		}
		match live.filter(|_| LAVA_LEVELS.contains(&level)) {
			Some((tris, v)) => {
				let offset = rac_engine::gsfull::layer_tris::z_offset_for(field);
				let sheet = tris.iter().filter(|t| t.world.is_none() && t.replace && t.zwrite && t.v.iter().all(|p| p.z > 0 && p.z < 0x00ff_0000));
				let mut pts = Vec::new();
				let (mut n_sheet, mut n_cold, mut cold_ids) = (0u32, 0u32, Vec::new());
				for t in sheet {
					n_sheet += 1;
					if self.hot(t) {
						pts.extend(t.v.iter().map(|p| unproject_exact(v, p, offset)));
					} else {
						n_cold += 1;
						if log_on() && !cold_ids.contains(&t.id) {
							cold_ids.push(t.id);
						}
					}
				}
				// No lava drawn this field (a cut, a menu over the world): no cell can miss its points.
				let any = !pts.is_empty();
				let n_pts = pts.len();
				self.note(field, pts.into_iter(), v.eye);
				let before = self.cells.len();
				if any {
					self.age(field, |p| in_view(v, p));
				}
				let b = self.boxes();
				if log_on() {
					let conf = self.cells.values().filter(|c| c.fields >= SEEN).count();
					let cold: Vec<String> = cold_ids.iter().take(4).map(|id| format!("{id:x}={:?}", self.tex_mean.get(id).map(|m| m.map(|x| (x * 255.0) as u8)))).collect();
					eprintln!("lavalog f{field} eye {:?} sheet {n_sheet} cold {n_cold} {cold:?} pts {n_pts} cells {before}->{} conf {conf} boxes {b:?}", v.eye.map(|x| x as i32), self.cells.len());
				}
				self.hand(b);
			}
			// [b132 PFE] a level whose lava is geometry: its measured boxes on a live field, as the sheet's boxes are handed
			None if live.is_some() => self.hand(geometry_boxes(level, centre)),
			None => self.hand(Vec::new()),
		}
	}

	fn hand(&mut self, b: Vec<[f32; 6]>) {
		if b.is_empty() && !self.handed {
			return;
		}
		self.handed = !b.is_empty();
		rac_engine::viewer::haze_lava::set(b);
	}

	/// [b134 SN2] Whether sheet triangle `t` is drawn in the lava's colour (`lava_colour` of its texel mean x its vertex colour).
	fn hot(&mut self, t: &LayerTri) -> bool {
		if self.tex_mean.len() >= TEX_CACHE && !self.tex_mean.contains_key(&t.id) {
			self.tex_mean.clear();
		}
		let m = *self.tex_mean.entry(t.id).or_insert_with(|| texel_mean(&t.tex.rgba));
		lava_colour(tri_colour(m, &t.v, t.decal))
	}

	/// The sheet points of one field (world, z up), those within `REACH` of the eye.
	fn note(&mut self, field: u64, pts: impl Iterator<Item = [f32; 3]>, eye: [f32; 3]) {
		for p in pts.filter(|p| p.iter().all(|x| x.is_finite())) {
			let d: f32 = (0..3).map(|k| (p[k] - eye[k]) * (p[k] - eye[k])).sum();
			if d > REACH * REACH {
				continue;
			}
			let key = ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32, (p[2] / BAND).floor() as i32);
			if !self.cells.contains_key(&key) {
				// [b135 L] A cell the moving lava enters next to a confirmed one of its column is confirmed with its first field (the box
				// does not lose that column for a field while the lava crosses a band border).
				let next = (-1..=1).any(|dz| dz != 0 && self.cells.get(&(key.0, key.1, key.2 + dz)).is_some_and(|o| o.fields >= SEEN));
				let fields = if next { SEEN - 1 } else { 0 };
				self.cells.insert(key, Cell { lo: p[2], hi: p[2], fields, last: u64::MAX, miss: 0, built: (f32::NAN, f32::NAN) });
			}
			let c = self.cells.get_mut(&key).expect("inserted");
			if c.last != field {
				c.last = field;
				c.fields += 1;
				c.miss = 0;
				self.dirty |= c.fields == SEEN;
				// [b135 L] The cell holds the height of its newest field (was: the lowest and highest of every field since the level
				// load): level 14's lava sinks ~2 m and rises again, and a top kept at the highest level hung the Enhanced look over it.
				(c.lo, c.hi) = (p[2], p[2]);
			}
			(c.lo, c.hi) = (c.lo.min(p[2]), c.hi.max(p[2]));
			if c.fields >= SEEN && !((c.lo - c.built.0).abs() <= MOVED && (c.hi - c.built.1).abs() <= MOVED) {
				self.dirty = true;
			}
		}
	}

	/// [b134 SN2] After a live field with lava points: a confirmed cell `in_view` that got none counts a miss and goes at `MISS`; an
	/// unconfirmed one goes `STALE` fields after its last point.
	/// [b135 L] A cell without a point this field whose column (same x / y cell, another band) got one is gone at once: the lava there
	/// moved to the other band. Misses count in a row: a cell that leaves the view middle starts again from 0.
	fn age(&mut self, field: u64, in_view: impl Fn([f32; 3]) -> bool) {
		let mut gone = false;
		let fresh: std::collections::HashSet<(i32, i32)> = self.cells.iter().filter(|(_, c)| c.last == field).map(|(k, _)| (k.0, k.1)).collect();
		self.cells.retain(|&(ix, iy, _), c| {
			if c.last == field {
				return true;
			}
			if fresh.contains(&(ix, iy)) {
				gone = true;
				return false;
			}
			if c.fields < SEEN {
				return field.saturating_sub(c.last) < STALE;
			}
			if in_view([(ix as f32 + 0.5) * CELL, (iy as f32 + 0.5) * CELL, 0.5 * (c.lo + c.hi)]) {
				c.miss += 1;
			} else {
				c.miss = 0;
			}
			let keep = c.miss < MISS;
			gone |= !keep;
			keep
		});
		self.dirty |= gone;
	}

	/// The boxes (min x, y, z, max x, y, z): the cells seen in `SEEN` fields, one box per connected group per `BAND` of surface height, the `MOST` biggest.
	/// [b134 SN2] Groups join cells of neighbouring bands whose heights lie within `BAND` (a surface on a band border stays one box).
	fn boxes(&mut self) -> Vec<[f32; 6]> {
		if !self.dirty {
			return self.boxes.clone();
		}
		self.dirty = false;
		for c in self.cells.values_mut() {
			c.built = (c.lo, c.hi);
		}
		// [b48 Y1] one box per CONNECTED group of cells of a height band (cells up to 2 apart on the 2 m grid, vertices are sparse): two pools of one height
		// no longer make one box over the floor between them.
		let mut left: HashMap<(i32, i32, i32), Cell> = self.cells.iter().filter(|(_, c)| c.fields >= SEEN).map(|(&k, c)| (k, *c)).collect();
		let mut v: Vec<([f32; 6], usize)> = Vec::new();
		while let Some(&start) = left.keys().next() {
			let mut b = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
			let mut n = 0;
			let mut todo = vec![start];
			while let Some((ix, iy, iz)) = todo.pop() {
				let Some(c) = left.remove(&(ix, iy, iz)) else { continue };
				let (x0, y0) = (ix as f32 * CELL, iy as f32 * CELL);
				(b[0], b[1], b[2]) = (b[0].min(x0), b[1].min(y0), b[2].min(c.lo));
				(b[3], b[4], b[5]) = (b[3].max(x0 + CELL), b[4].max(y0 + CELL), b[5].max(c.hi));
				n += 1;
				for (dx, dy, dz) in (-2..=2).flat_map(|dx| (-2..=2).flat_map(move |dy| (-1..=1).map(move |dz| (dx, dy, dz)))) {
					let k = (ix + dx, iy + dy, iz + dz);
					if left.get(&k).is_some_and(|o| (o.lo.max(c.lo) - o.hi.min(c.hi)) <= BAND) {
						todo.push(k);
					}
				}
			}
			v.push((b, n));
		}
		v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0[5].total_cmp(&b.0[5])));
		self.boxes = v.into_iter().take(MOST).map(|b| b.0).collect();
		self.boxes.clone()
	}
}

/// RAC2_LAVALOG set (read once): one `lavalog` line per live lava field (sheet / cold triangles, points, cells, boxes).
fn log_on() -> bool {
	static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*ON.get_or_init(|| std::env::var_os("RAC2_LAVALOG").is_some())
}

/// [b134 SN2] The mean texel colour (0..1) of a texture: the texels with alpha, else all; at most ~4096 samples.
fn texel_mean(rgba: &[[u8; 4]]) -> [f32; 3] {
	let step = (rgba.len() / 4096).max(1);
	let mut sum = ([0.0f32; 3], 0u32, [0.0f32; 3], 0u32);
	for t in rgba.iter().step_by(step) {
		for k in 0..3 {
			sum.2[k] += t[k] as f32;
		}
		sum.3 += 1;
		if t[3] > 0 {
			for k in 0..3 {
				sum.0[k] += t[k] as f32;
			}
			sum.1 += 1;
		}
	}
	let (s, n) = if sum.1 > 0 { (sum.0, sum.1) } else { (sum.2, sum.3.max(1)) };
	s.map(|x| x / (n as f32 * 255.0))
}

/// [b134 SN2] The colour a sheet triangle draws: its texel mean, times its vertex colour (128 = 1) unless TFX decal.
fn tri_colour(mean: [f32; 3], v: &[rac_engine::gsfull::layer_tris::LayerVert; 3], decal: bool) -> [f32; 3] {
	if decal {
		return mean;
	}
	std::array::from_fn(|k| mean[k] * v.iter().map(|p| p.rgba[k] as f32).sum::<f32>() / (3.0 * 128.0))
}

/// [b134 SN2] Lava: red at least 0.25, at least 1.4 times the green and 3 times the blue. Level 14's sheet as drawn averages 215,
/// 105, 3 and 171, 67, 6 (b133 tour A `l14_orig` w00300, two lava crops); `looks.rs lava_grid` (twice the green) is the grids' vertex
/// colour test, too tight for a mean over the yellow streaks. A shadow, grey or blue surface fails.
fn lava_colour(c: [f32; 3]) -> bool {
	c[0] >= 0.25 && c[0] >= 1.4 * c[1] && c[0] >= 3.0 * c[2]
}

/// [b134 SN2] World point `p` lies in front of view `v`, within `REACH`, inside `MARGIN` of the half screen.
fn in_view(v: &View, p: [f32; 3]) -> bool {
	let d: [f32; 3] = std::array::from_fn(|k| p[k] - v.eye[k]);
	let axis = |c: usize| (0..3).map(|k| d[k] * v.basis[k][c]).sum::<f32>();
	let (x, y, z) = (axis(0), axis(1), axis(2));
	if z < 1.0 || d.iter().map(|x| x * x).sum::<f32>() > (VIEW_REACH * REACH) * (VIEW_REACH * REACH) {
		return false;
	}
	(x / z * v.fx).abs() <= v.half[0] * MARGIN && (y / z * v.fy).abs() <= v.half[1] * MARGIN
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sheet(l: &mut Lava, field: u64, z: f32) {
		let pts = (0..10).flat_map(|i| (0..10).map(move |j| [i as f32 * 3.0, j as f32 * 3.0, z]));
		l.note(field, pts, [0.0, 0.0, z + 5.0]);
	}

	#[test]
	fn a_sheet_seen_in_two_fields_makes_one_box_and_a_stray_point_none() {
		let mut l = Lava::default();
		sheet(&mut l, 1, 10.0);
		assert!(l.boxes().is_empty(), "one field is not enough");
		sheet(&mut l, 2, 10.0);
		l.note(2, [[50.0, 50.0, 30.0]].into_iter(), [0.0; 3]);
		let b = l.boxes();
		assert_eq!(b.len(), 1);
		assert_eq!(b[0], [0.0, 0.0, 10.0, 28.0, 28.0, 10.0]);
	}

	#[test]
	fn two_pools_of_one_height_make_two_boxes() {
		let mut l = Lava::default();
		for f in 1..3 {
			let pts = (0..4).flat_map(|i| (0..4).map(move |j| [i as f32 * 3.0, j as f32 * 3.0, 10.0]));
			l.note(f, pts, [0.0, 0.0, 15.0]);
			let pts = (0..4).flat_map(|i| (0..4).map(move |j| [40.0 + i as f32 * 3.0, j as f32 * 3.0, 10.0]));
			l.note(f, pts, [0.0, 0.0, 15.0]);
		}
		assert_eq!(l.boxes().len(), 2);
	}

	#[test]
	fn the_box_does_not_shrink_when_the_camera_sees_less() {
		let mut l = Lava::default();
		sheet(&mut l, 1, 10.0);
		sheet(&mut l, 2, 10.0);
		let whole = l.boxes();
		l.note(3, [[1.0, 1.0, 10.0]].into_iter(), [0.0; 3]);
		assert_eq!(l.boxes(), whole);
	}

	#[test]
	fn points_beyond_the_reach_are_not_kept() {
		let mut l = Lava::default();
		for f in 0..3 {
			l.note(f, [[REACH + 10.0, 0.0, 0.0]].into_iter(), [0.0; 3]);
		}
		assert!(l.boxes().is_empty());
	}

	/// [b132 PFE] Joba's arena lava: four strips at the lava floor's height round the island, nothing on other levels or off a live field.
	#[test]
	fn joba_hands_its_measured_arena_lava_strips_only_on_live_fields() {
		let b = terrain_lava(11);
		assert_eq!(b.len(), 4, "four strips");
		assert!(b.len() <= MOST, "the engine keeps MAX_LAVA = MOST boxes");
		for r in b {
			assert!(r[2] == 418.5 && r[5] == 418.5 && r[0] < r[3] && r[1] < r[4], "flat at the lava floor: {r:?}");
			assert!(r[0] >= 517.6 && r[3] <= 583.4 && r[1] >= 629.6 && r[4] <= 717.25, "inside the measured lava: {r:?}");
			assert!(r[2] == 418.5, "the table holds plain boxes; the mark is added when handed on");
			let hero = [550.0, 670.0];
			assert!(!(r[0] < hero[0] && hero[0] < r[3] && r[1] < hero[1] && hero[1] < r[4]), "the island has no box: {r:?}");
		}
		assert!((0..32).filter(|&l| l != 11).all(|l| terrain_lava(l).is_empty()));
		assert!(!LAVA_LEVELS.contains(&11), "Joba has no lava sheet");
	}

	#[test]
	fn joba_flood_replaces_the_dry_strips_and_follows_the_lift() {
		let dry = geometry_boxes(11, Some([551.0, 674.0, 419.766]));
		assert_eq!(dry.len(), 4);
		assert!(dry.iter().all(|b| b[5] == 418.5));
		let high = Some([551.0, 674.0, 421.273]);
		let wet = geometry_boxes(11, high);
		assert_eq!(wet.len(), 1);
		let b = wet[0];
		assert_eq!(b[5], 420.625);
		assert!(b[0] < 556.2 && b[3] > 556.2 && b[1] < 676.0 && b[4] > 676.0);
		assert_eq!(b[2], f32::NEG_INFINITY);
		let moving = geometry_boxes(11, Some([551.0, 674.0, 420.5]));
		assert!(moving.iter().all(|r| r[5] > 418.5 && r[5] < 419.8));
		for absent in [None, Some([551.0, 674.0, f32::NAN]), Some([30.0, 70.0, 421.27])] {
			assert_eq!(geometry_boxes(11, absent), dry);
		}
		assert!((0..32).filter(|&l| l != 11).all(|l| geometry_boxes(l, high).is_empty()));
	}

	#[test]
	fn only_level_14_has_lava_and_a_level_change_forgets_it() {
		assert_eq!(LAVA_LEVELS, &[14]);
		let mut l = Lava { level: 14, ..Lava::default() };
		sheet(&mut l, 1, 10.0);
		sheet(&mut l, 2, 10.0);
		assert_eq!(l.boxes().len(), 1);
		l.field(3, None, 3, None, false);
		assert!(l.cells.is_empty() && l.boxes().is_empty());
	}

	/// [b134 SN2] Points at walkway height over the lava make their own cell (and box), never lift the lava's box top.
	#[test]
	fn points_at_another_height_do_not_lift_the_lava_box() {
		let mut l = Lava::default();
		for f in 1..3 {
			sheet(&mut l, f, 10.0);
			l.note(f, [[3.0, 3.0, 14.0]].into_iter(), [0.0, 0.0, 15.0]);
		}
		let b = l.boxes();
		assert_eq!(b.len(), 2);
		assert_eq!(b[0], [0.0, 0.0, 10.0, 28.0, 28.0, 10.0], "the lava keeps its height");
		assert_eq!((b[1][2], b[1][5]), (14.0, 14.0));
	}

	/// [b134 SN2] A surface on a band border (9.95 / 10.05) stays one box.
	#[test]
	fn a_surface_on_a_band_border_is_one_box() {
		let mut l = Lava::default();
		for f in 1..3 {
			let pts = (0..6).flat_map(|i| (0..6).map(move |j| [i as f32 * 3.0, j as f32 * 3.0, if (i + j) % 2 == 0 { 9.95 } else { 10.05 }]));
			l.note(f, pts, [0.0, 0.0, 15.0]);
		}
		assert_eq!(l.boxes().len(), 1);
	}

	/// [b135 L] Lava that sinks across a band border: the box top follows it down at once, no field without the column.
	#[test]
	fn the_box_top_follows_sinking_lava() {
		let mut l = Lava::default();
		let mut z = 109.4f32;
		for f in 1..200u64 {
			sheet(&mut l, f, z);
			l.age(f, |_| true);
			let b = l.boxes();
			if f >= 2 {
				assert_eq!(b.len(), 1, "field {f}: {b:?}");
				assert!((b[0][5] - z).abs() <= MOVED + 1e-4, "field {f}: top {} lava {z}", b[0][5]);
				assert_eq!((b[0][0], b[0][1], b[0][3], b[0][4]), (0.0, 0.0, 28.0, 28.0), "field {f}: the whole sheet");
			}
			z -= 0.01;
		}
		assert!(z < 107.5);
		// And up again.
		for f in 200..400u64 {
			z += 0.01;
			sheet(&mut l, f, z);
			l.age(f, |_| true);
			let b = l.boxes();
			assert!(b.len() == 1 && (b[0][5] - z).abs() <= MOVED + 1e-4, "field {f}: {b:?} lava {z}");
		}
	}

	/// [b135 L] Misses count in a row: leaving the view middle starts them again; a cell at the reach's edge is not tested.
	#[test]
	fn misses_count_in_a_row_only() {
		let mut l = Lava::default();
		for f in 1..3 {
			sheet(&mut l, f, 10.0);
			l.note(f, [[100.0, 0.0, 14.0]].into_iter(), [60.0, 0.0, 15.0]);
		}
		let mut f = 3;
		for round in 0..5 {
			for _ in 0..MISS - 1 {
				sheet(&mut l, f, 10.0);
				l.age(f, |_| true);
				f += 1;
			}
			sheet(&mut l, f, 10.0);
			l.age(f, |_| false);
			f += 1;
			assert_eq!(l.boxes().len(), 2, "round {round}: the walkway cell is never missed {MISS} fields in a row");
		}
		let v = View { eye: [0.0; 3], basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], fx: 256.0, fy: 224.0, half: [256.0, 224.0] };
		assert!(!in_view(&v, [0.0, 0.0, REACH - 1.0]), "the reach's edge is not counted");
		assert!(in_view(&v, [0.0, 0.0, VIEW_REACH * REACH - 1.0]));
	}

	/// [b134 SN2] A confirmed cell in the view's middle without points for `MISS` live fields goes; out of view it stays.
	#[test]
	fn cells_in_view_without_points_expire_and_out_of_view_stay() {
		let mut l = Lava::default();
		for f in 1..3 {
			sheet(&mut l, f, 10.0);
			l.note(f, [[100.0, 0.0, 14.0]].into_iter(), [60.0, 0.0, 15.0]);
		}
		assert_eq!(l.boxes().len(), 2);
		// Only the sheet keeps getting points; the walkway cell (x 100) is in view, the sheet's too.
		for f in 3..3 + MISS as u64 {
			sheet(&mut l, f, 10.0);
			l.age(f, |_| true);
		}
		let b = l.boxes();
		assert_eq!(b.len(), 1, "the walkway cell went: {b:?}");
		assert_eq!(b[0][5], 10.0);
		// The lava leaves the view: no point for long, no cell in view: the box stays.
		for f in 100..400 {
			l.age(f, |_| false);
		}
		assert_eq!(l.boxes(), b);
	}

	/// [b134 SN2] The colour test: level 14's measured lava passes, a shadow / grey / blue / brown does not; vertex colour applies.
	#[test]
	fn only_lava_coloured_triangles_count() {
		let c = |r: f32, g: f32, b: f32| [r / 255.0, g / 255.0, b / 255.0];
		assert!(lava_colour(c(215.0, 105.0, 3.0)) && lava_colour(c(171.0, 67.0, 6.0)) && lava_colour(c(244.0, 77.0, 0.0)));
		for x in [c(20.0, 20.0, 20.0), c(128.0, 128.0, 128.0), c(40.0, 80.0, 200.0), c(140.0, 110.0, 60.0), c(40.0, 10.0, 0.0)] {
			assert!(!lava_colour(x), "{x:?}");
		}
		let m = texel_mean(&[[255, 128, 0, 255], [255, 128, 0, 255], [0, 0, 255, 0]]);
		assert!((m[0] - 1.0).abs() < 1e-6 && m[2] == 0.0, "alpha-0 texels are left out: {m:?}");
		let vert = |rgba: [u8; 4]| rac_engine::gsfull::layer_tris::LayerVert { px: 0.0, py: 0.0, z: 1, rgba, uv: [0.0; 2], f: 255 };
		let grey = [vert([128, 128, 128, 128]); 3];
		let dark = [vert([16, 16, 16, 128]); 3];
		assert!(lava_colour(tri_colour(m, &grey, false)));
		assert!(!lava_colour(tri_colour(m, &dark, false)), "a dim vertex colour draws no lava");
		assert!(lava_colour(tri_colour(m, &dark, true)), "decal: the texel alone");
	}

	/// [b134 SN2] `in_view`: in front and near the middle only.
	#[test]
	fn in_view_is_the_screen_middle_in_front() {
		let v = View { eye: [0.0; 3], basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], fx: 256.0, fy: 224.0, half: [256.0, 224.0] };
		assert!(in_view(&v, [0.0, 0.0, 10.0]));
		assert!(!in_view(&v, [0.0, 0.0, -10.0]), "behind");
		assert!(!in_view(&v, [9.0, 0.0, 10.0]), "near the edge");
		assert!(!in_view(&v, [0.0, 0.0, REACH + 1.0]), "beyond the reach");
	}
}
