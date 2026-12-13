//! [PC] b137 S (R66): R&C2's Shield Charger bubble under Weapon effects Enhanced. What draws it [C b137 S, notes_shield.md]: the game
//! sends the bubble as a VU1 program 10 run (the water program; b126 Q1c), so it reaches the native picture as gsfull water batches
//! (`gsfull::water`, water.rs): a sphere of radius ~0.85 m round Ratchet in three strip batches (36 + 109 + 148 vertices, PRIM 0x7c,
//! ALPHA 0x8000000044) of one texture. `find` tells it from level water by shape (one texture's vertices lie on a small sphere that is
//! as tall as it is wide), water.rs leaves those batches out while the engine's shield draws (`shieldfx::will_draw`), and `publish`
//! hands the engine its centre, radius, raise time, drop and hits (engine viewer/shieldfx.rs). Original = retail exactly (nothing is
//! taken, nothing drawn). The raise and the drop are the bubble's first and last drawn fields (the game's bubble has no scale
//! animation [C: run_a1, same extents every field]); hits = a drawn moby that flew at the bubble and vanished at its shell [I].

use rac_engine::gsfull::water::WaterBatch;
use rac_engine::viewer::shieldfx::{self, Shield, HITS};
use std::sync::Mutex;
use std::time::Instant;

/// A bubble's sphere radius (m) must lie in this range.
const R_RANGE: [f32; 2] = [0.4, 3.0];
/// The vertices' spread off the fitted sphere (RMS, x the radius) must stay under this.
const FIT_RMS: f32 = 0.12;
/// The shape must be at least this tall (z extent, x the radius): a closed bubble, not a curved piece of water.
const TALL: f32 = 1.2;
/// Vertices of one texture needed to try a fit, and at most (a bubble is a few hundred).
const VERTS: [usize; 2] = [24, 4000];
/// Seconds the drop dissolves over, and the gap after which a bubble seen again is a new raise.
const DROP_S: f32 = 0.5;
const NEW_GAP_S: f32 = 0.3;
/// [b137 S2] A clock step back larger than this (s) is a jump (a savestate load), smaller ones are float rounding.
const BACK_S: f32 = 0.5;

/// [b137 S2] The field clock's next value: never back by less than BACK_S. Cause of build 137 S's "dome vanishes on hits": a redraw
/// later than one field after its field capped the clock at `field x dt + dt`, and the next field's `(field + 1) x dt` came out one
/// float step SMALLER (8.0200005 then 8.0199995 at field 401), so `see` took the bubble as a new raise every field or two (the cells
/// off above the raise band, the hits cleared): slow redraws = explosions = exactly the hit fields.
fn next_clock(old: f32, c: f32) -> f32 {
	if c < old && c > old - BACK_S { old } else { c }
}
/// Seconds a hit ripples.
const HIT_S: f32 = 1.0; // [b139 SR] was 0.7: the engine's wave takes a second to run over the shell
/// A moby that vanishes between these distances from the centre (x the radius), after flying at it this fast (m per field), hit it.
/// [b138 SC] A-m3: pickups (bolts) fly into Ratchet's body and vanish well inside the dome, so the shell band starts near the dome
/// itself, and the mover must fly AT the centre (cosine of its step with the way to the centre at least HIT_AIM).
const HIT_SHELL: [f32; 2] = [0.85, 1.6];
const HIT_SPEED: f32 = 0.08;
const HIT_AIM: f32 = 0.7;
/// [b139 SR] R77: no retail hit state was found in RAM (notes_shield.md), so a mover that touches the shell also rings it: it is at
/// this distance band from the centre (x the radius), not flying away, and the same record rings at most every TOUCH_GAP_S (a melee
/// enemy pressing on the dome, a sprite-like shot grazing it).
const TOUCH_SHELL: [f32; 2] = [0.95, 1.4];
const TOUCH_GAP_S: f32 = 0.45;
/// [b138 SC] A-m2: the bubble belongs to Ratchet: its centre lies within this (m, horizontal) of the hero and within its radius + HERO_DZ
/// vertically (as ground_src.rs `bubble_r`). A bubble elsewhere is not the Shield Charger.
const HERO_NEAR: f32 = 1.5;
const HERO_DZ: f32 = 0.5;
/// A centre this many radii from the last one is another bubble (a new raise).
const JUMP_R: f32 = 2.0;

fn near_hero(c: [f32; 3], r: f32, hero: [f32; 3]) -> bool {
	(c[0] - hero[0]).hypot(c[1] - hero[1]) <= HERO_NEAR && (c[2] - hero[2]).abs() <= r + HERO_DZ
}

/// A least-squares sphere through `pts`: (centre, radius, RMS of the distance off it). None: too few points or a flat set.
pub fn fit_sphere(pts: &[[f32; 3]]) -> Option<([f32; 3], f32, f32)> {
	if pts.len() < 4 {
		return None;
	}
	// |p|^2 = 2 c.p + k  (k = r^2 - |c|^2): normal equations in (cx, cy, cz, k), in f64 about the mean (well conditioned far from 0).
	let n = pts.len() as f64;
	let m: [f64; 3] = std::array::from_fn(|k| pts.iter().map(|p| p[k] as f64).sum::<f64>() / n);
	let mut a = [[0.0f64; 5]; 4];
	for p in pts {
		let q = [p[0] as f64 - m[0], p[1] as f64 - m[1], p[2] as f64 - m[2]];
		let row = [2.0 * q[0], 2.0 * q[1], 2.0 * q[2], 1.0];
		let b = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
		for i in 0..4 {
			for j in 0..4 {
				a[i][j] += row[i] * row[j];
			}
			a[i][4] += row[i] * b;
		}
	}
	let x = solve4(a)?;
	let c = [x[0] + m[0], x[1] + m[1], x[2] + m[2]];
	let r2 = x[3] + x[0] * x[0] + x[1] * x[1] + x[2] * x[2];
	if !(r2 > 0.0) {
		return None;
	}
	let r = r2.sqrt();
	let rms = (pts.iter().map(|p| (dist(*p, c) - r).powi(2)).sum::<f64>() / n).sqrt();
	let c32 = [c[0] as f32, c[1] as f32, c[2] as f32];
	c32.iter().all(|v| v.is_finite()).then_some((c32, r as f32, rms as f32))
}

fn dist(p: [f32; 3], c: [f64; 3]) -> f64 {
	((p[0] as f64 - c[0]).powi(2) + (p[1] as f64 - c[1]).powi(2) + (p[2] as f64 - c[2]).powi(2)).sqrt()
}

/// Gauss-Jordan with partial pivoting on a 4 x 5 augmented matrix.
fn solve4(mut a: [[f64; 5]; 4]) -> Option<[f64; 4]> {
	for col in 0..4 {
		let piv = (col..4).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
		if a[piv][col].abs() < 1e-9 {
			return None;
		}
		a.swap(col, piv);
		for i in 0..4 {
			if i != col {
				let f = a[i][col] / a[col][col];
				for j in col..5 {
					a[i][j] -= f * a[col][j];
				}
			}
		}
	}
	Some(std::array::from_fn(|i| a[i][4] / a[i][i]))
}

/// The shield bubble among a field's water batches: (the batches that draw it, centre, radius). Small batches (each piece of a bubble
/// is at most its diameter across) are clustered by place, whatever their texture (the game's water textures animate: a texture key
/// is no bubble's name), and each cluster is tried as a sphere. Level water joining a cluster spoils the fit: the game's bubble stays.
pub fn find(batches: &[WaterBatch], hero: Option<[f32; 3]>) -> Option<(Vec<usize>, [f32; 3], f32)> {
	let hero = hero?; // [b138 SC] A-m2: no hero read yet = no bubble taken
	let boxes: Vec<Option<([f32; 3], [f32; 3])>> = batches.iter().map(|b| bbox(b).filter(|(lo, hi)| (0..3).all(|k| hi[k] - lo[k] <= 2.0 * R_RANGE[1]))).collect();
	let mut group: Vec<usize> = (0..batches.len()).collect();
	fn root(g: &mut [usize], mut i: usize) -> usize {
		while g[i] != i {
			g[i] = g[g[i]];
			i = g[i];
		}
		i
	}
	for a in 0..batches.len() {
		for b in a + 1..batches.len() {
			if let (Some(x), Some(y)) = (boxes[a], boxes[b]) {
				if (0..3).all(|k| x.0[k] <= y.1[k] + JOIN && y.0[k] <= x.1[k] + JOIN) {
					let (ra, rb) = (root(&mut group, a), root(&mut group, b));
					group[ra] = rb;
				}
			}
		}
	}
	let mut roots: Vec<usize> = (0..batches.len()).filter(|&i| boxes[i].is_some()).map(|i| root(&mut group, i)).collect();
	roots.sort_unstable();
	roots.dedup();
	for r in roots {
		let idx: Vec<usize> = (0..batches.len()).filter(|&i| boxes[i].is_some() && root(&mut group, i) == r).collect();
		let pts: Vec<[f32; 3]> = idx.iter().flat_map(|&i| batches[i].verts.iter().map(|v| v.xyz)).collect();
		if !(VERTS[0]..=VERTS[1]).contains(&pts.len()) {
			continue;
		}
		let Some((c, r, rms)) = fit_sphere(&pts) else { continue };
		let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[2]), h.max(p[2])));
		if (R_RANGE[0]..=R_RANGE[1]).contains(&r) && rms <= FIT_RMS * r && hi - lo >= TALL * r && near_hero(c, r, hero) {
			return Some((idx, c, r));
		}
	}
	None
}

/// Batches whose boxes come this close (m) are one cluster.
const JOIN: f32 = 0.5;

fn bbox(b: &WaterBatch) -> Option<([f32; 3], [f32; 3])> {
	let mut it = b.verts.iter().map(|v| v.xyz).filter(|p| p.iter().all(|v| v.is_finite()));
	let first = it.next()?;
	Some(it.fold((first, first), |(lo, hi), p| (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k])))))
}

/// [PC] `RAC2_SHIELDLOG=1`: one line per field (the bubble found or not, the track) for find-out runs.
fn log_on() -> bool {
	static L: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*L.get_or_init(|| std::env::var_os("RAC2_SHIELDLOG").is_some())
}

/// The bubble's life across frames. Times are the field clock (s): the field number x the field's length, plus the wall time since
/// that field came up (at most one field: smooth between fields, frozen with the game, the same in a tour's unpaced run).
struct Track {
	/// The bubble drawn now / last: centre, radius.
	at: Option<([f32; 3], f32)>,
	since: Option<f32>,
	seen: Option<f32>,
	/// The drop started (the game's bubble is gone).
	gone: Option<f32>,
	hits: Vec<([f32; 3], f32)>,
	/// [b139 SR] Movers that rang the shell by touch: (record, clock of the ring).
	touched: Vec<(u32, f32)>,
	/// Movers of the last two fields (record, position) and the newest field number, its wall time and the clock.
	movers: [Vec<(u32, [f32; 3])>; 2],
	field: u64,
	field_at: Option<Instant>,
	clock: f32,
	logged: u64,
	seed: f32,
	/// [b138 SC] The hero's position of the last field (the bubble must lie round him).
	hero: Option<[f32; 3]>,
}

static TRACK: Mutex<Track> = Mutex::new(Track { touched: Vec::new(), hero: None, at: None, since: None, seen: None, gone: None, hits: Vec::new(), movers: [Vec::new(), Vec::new()], field: 0, field_at: None, clock: 0.0, logged: 0, seed: 0.0 });

impl Track {
	/// A bubble seen (`Some`) or not in this redraw's water, at clock `now`.
	fn see(&mut self, found: Option<([f32; 3], f32)>, now: f32) {
		match found {
			Some((c, r)) => {
				// [b137 S2] a clock that runs back by a hair (the field clock's float rounding at a field change) is no new raise: only a
				// real jump back (BACK_S; a savestate load also clears `seen` in `publish`).
				let moved = self.at.is_some_and(|(o, r0)| (0..3).map(|k| (c[k] - o[k]).powi(2)).sum::<f32>().sqrt() > JUMP_R * r0); // [b138 SC] another bubble: a new raise, no jump
				let fresh = self.seen.is_none_or(|s| now - s > NEW_GAP_S || now + BACK_S < s) || self.gone.is_some_and(|g| now - g > NEW_GAP_S) || moved;
				if fresh || self.since.is_none() {
					self.since = Some(now);
					self.hits.clear();
					self.seed = (c[0] * 7.31 + c[1] * 3.17).fract().abs();
				}
				self.at = Some((c, r));
				self.seen = Some(now);
				self.gone = None;
			}
			None => {
				if self.at.is_some() && self.gone.is_none() {
					self.gone = Some(now);
				}
			}
		}
	}

	/// The engine's shield at clock `now` (None: no bubble, or the drop is over).
	fn shield(&mut self, now: f32, rgb: [f32; 3], gain: f32) -> Option<Shield> {
		self.hits.retain(|h| (0.0..HIT_S).contains(&(now - h.1)));
		let excess = self.hits.len().saturating_sub(HITS);
		self.hits.drain(..excess);
		let drop = self.gone.map_or(0.0, |g| ((now - g) / DROP_S).max(0.0));
		if drop >= 1.0 {
			(self.at, self.gone, self.since) = (None, None, None);
		}
		let (centre, r) = self.at?;
		let mut hits = [None; HITS];
		for (k, h) in self.hits.iter().enumerate().take(HITS) {
			hits[k] = Some((h.0, now - h.1));
		}
		let up_s = self.since.map_or(10.0, |s| (now - s).max(0.0));
		Some(Shield { centre, r, up_s, drop: drop.min(1.0), rgb, gain, hits, seed: self.seed })
	}
}

/// water.rs, per redraw: the batches about to be drawn. Returns the batches to leave out (the bubble, while the engine draws its own).
/// The bubble is tracked under both looks (the snow trench, ground_src.rs R51, wants it too); only Enhanced hides it.
pub(crate) fn note(batches: &[WaterBatch]) -> Vec<usize> {
	let mut t = TRACK.lock().unwrap_or_else(|e| e.into_inner());
	let found = find(batches, t.hero);
	let now = t.clock;
	let dropped = test().1.is_some_and(|d| t.field >= d);
	t.see(found.as_ref().filter(|_| !dropped).map(|f| (f.1, f.2)), now);
	if log_on() && t.logged != t.field {
		t.logged = t.field;
		let small: Vec<(usize, u64, usize)> = batches.iter().enumerate().filter(|(_, b)| bbox(b).is_some_and(|(l, h)| (0..3).all(|k| h[k] - l[k] <= 6.0))).map(|(i, b)| (i, b.tex0, b.verts.len())).collect();
		eprintln!("shield: field {} batches {} small {small:x?} found {:?} draws {} at {:?} since {:?} gone {:?} clock {:.3}", t.field, batches.len(), found.as_ref().map(|f| (&f.0, f.1, f.2)), shieldfx::will_draw(), t.at, t.since, t.gone, now);
	}
	match found {
		Some((idx, ..)) if rac_engine::wfx_option::enabled() && shieldfx::will_draw() => idx,
		_ => Vec::new(),
	}
}

/// ground_src.rs `game_field`, per redraw after water.rs: new field = hits from the movers; then the engine gets this frame's shield.
pub(crate) fn publish(field: u64, movers: &[(u32, [f32; 3], f32)], hero: Option<[f32; 3]>) {
	let wall = Instant::now();
	let dt = rac_engine::field::field_dt();
	let mut t = TRACK.lock().unwrap_or_else(|e| e.into_inner());
	t.hero = hero.or(t.hero); // the last known position stays while a field has no hero record
	if field != t.field {
		t.field_at = Some(wall);
		let now = field as f32 * dt;
		if now < t.clock - 1.0 {
			// an older field: the old bubble's times mean nothing now (R&C2's F9 starts a new process, so this is only a guard)
			(t.at, t.gone, t.since, t.seen) = (None, None, None, None);
			t.hits.clear();
		}
		let cur: Vec<(u32, [f32; 3])> = movers.iter().map(|m| (m.0, m.1)).collect();
		if let Some((c, r)) = t.at.filter(|_| t.gone.is_none()) {
			for d in hits(&t.movers, &cur, c, r) {
				t.hits.push((d, now));
			}
			t.touched.retain(|x| now - x.1 < TOUCH_GAP_S && now >= x.1);
			for (id, d) in touches(&t.movers[1], &cur, c, r) {
				if !t.touched.iter().any(|x| x.0 == id) {
					t.touched.push((id, now));
					t.hits.push((d, now));
				}
			}
			if test().0.contains(&field) {
				let a = field as f32 * 2.39996;
				t.hits.push(([0.8 * a.cos(), 0.8 * a.sin(), 0.6], now)); // RAC2_SHIELD_TEST: a hit for the proof sheet
			}
		}
		t.movers = [std::mem::take(&mut t.movers[1]), cur];
		t.field = field;
	}
	let since = t.field_at.map_or(0.0, |a| wall.duration_since(a).as_secs_f32().min(dt));
	t.clock = next_clock(t.clock, field as f32 * dt + since);
	let now = t.clock;
	let tint = [knob("shield_r", 0.32), knob("shield_g", 0.68), knob("shield_b", 1.0)];
	match t.shield(now, tint, knob("shield_gain", 1.0)).filter(|_| rac_engine::wfx_option::enabled()) {
		Some(s) => shieldfx::set(&[s]),
		None => shieldfx::set(&[]),
	}
}

/// [PC] Proof-sheet switch `RAC2_SHIELD_TEST=hit:F,F,...;drop:F` (fields): forced hits, and the game's bubble taken as gone from field
/// F on (Enhanced: its drop runs, the batches stay hidden). Never set by the game or the launcher.
fn test() -> &'static (Vec<u64>, Option<u64>) {
	static T: std::sync::OnceLock<(Vec<u64>, Option<u64>)> = std::sync::OnceLock::new();
	T.get_or_init(|| {
		let v = std::env::var("RAC2_SHIELD_TEST").unwrap_or_default();
		let mut out = (Vec::new(), None);
		for part in v.split(';') {
			match part.split_once(':') {
				Some(("hit", l)) => out.0 = l.split(',').filter_map(|f| f.trim().parse().ok()).collect(),
				Some(("drop", f)) => out.1 = f.trim().parse().ok(),
				_ => {}
			}
		}
		out
	})
}

/// The bubble drawn now (centre, sphere radius); None while none is up or it is dropping.
pub(crate) fn bubble() -> Option<([f32; 3], f32)> {
	let t = TRACK.lock().unwrap_or_else(|e| e.into_inner());
	t.at.filter(|_| t.gone.is_none())
}

fn knob(name: &str, v: f32) -> f32 {
	rac_engine::devtune::f32(name, v)
}

/// The directions (unit, from the centre) of movers that vanished at the shell after flying at it: `prev` = the two older fields
/// ([0] older, [1] newer), `cur` = this field.
pub fn hits(prev: &[Vec<(u32, [f32; 3])>; 2], cur: &[(u32, [f32; 3])], c: [f32; 3], r: f32) -> Vec<[f32; 3]> {
	let d = |p: [f32; 3]| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
	let mut out = Vec::new();
	for &(id, p) in &prev[1] {
		if cur.iter().any(|m| m.0 == id) {
			continue;
		}
		let Some(&(_, q)) = prev[0].iter().find(|m| m.0 == id) else { continue };
		let (dp, dq) = (d(p), d(q));
		if dp < HIT_SHELL[0] * r || dp > HIT_SHELL[1] * r || dq - dp < HIT_SPEED {
			continue;
		}
		// [b138 SC] it flew at the centre (not past it or along the shell)
		let step = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
		let len = (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt();
		let aim = (step[0] * (c[0] - p[0]) + step[1] * (c[1] - p[1]) + step[2] * (c[2] - p[2])) / (len * dp).max(1e-6);
		if aim < HIT_AIM {
			continue;
		}
		out.push([(p[0] - c[0]) / dp, (p[1] - c[1]) / dp, (p[2] - c[2]) / dp]);
	}
	out
}

/// [b139 SR] Movers in the touch band round the shell this field that were not leaving it (`prev` = the last field's movers).
pub fn touches(prev: &[(u32, [f32; 3])], cur: &[(u32, [f32; 3])], c: [f32; 3], r: f32) -> Vec<(u32, [f32; 3])> {
	let d = |p: [f32; 3]| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
	let mut out = Vec::new();
	for &(id, p) in cur {
		let dp = d(p);
		if dp < TOUCH_SHELL[0] * r || dp > TOUCH_SHELL[1] * r {
			continue;
		}
		if prev.iter().find(|m| m.0 == id).is_some_and(|&(_, q)| d(q) + 0.02 < dp) {
			continue; // flying away
		}
		out.push((id, [(p[0] - c[0]) / dp, (p[1] - c[1]) / dp, (p[2] - c[2]) / dp]));
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::gsfull::water::WVert;

	fn sphere_pts(c: [f32; 3], r: f32, n: usize) -> Vec<[f32; 3]> {
		(0..n)
			.map(|i| {
				let (u, v) = (i as f32 * 2.399963, (i as f32 + 0.5) / n as f32);
				let z = 1.0 - 2.0 * v;
				let s = (1.0 - z * z).sqrt();
				[c[0] + r * s * u.cos(), c[1] + r * s * u.sin(), c[2] + r * z]
			})
			.collect()
	}

	fn batch(tex0: u64, pts: &[[f32; 3]]) -> WaterBatch {
		WaterBatch { prim: 0x7c, tex0, alpha: 0x80_0000_0044, verts: pts.iter().map(|p| WVert { st: [0.0; 3], rgba: [0x80; 4], xyz: *p }).collect(), ..Default::default() }
	}

	#[test]
	fn a_sphere_is_fitted_far_from_the_origin() {
		let (c, r, rms) = fit_sphere(&sphere_pts([432.04, 314.55, 201.25], 0.85, 293)).unwrap();
		assert!((c[0] - 432.04).abs() < 1e-3 && (c[1] - 314.55).abs() < 1e-3 && (c[2] - 201.25).abs() < 1e-3, "{c:?}");
		assert!((r - 0.85).abs() < 1e-3 && rms < 1e-3);
		assert!(fit_sphere(&[[0.0; 3]; 3]).is_none(), "too few");
	}

	/// The run_a1 bubble (three batches of one texture) is found among level water of another texture; flat water and a big or
	/// low curved piece are not bubbles.
	#[test]
	fn the_bubble_is_told_from_level_water() {
		let s = sphere_pts([432.04, 314.55, 201.25], 0.85, 293);
		let flat: Vec<[f32; 3]> = (0..100).map(|i| [400.0 + (i % 10) as f32, 300.0 + (i / 10) as f32, 199.0]).collect();
		let bs = vec![batch(7, &flat), batch(9, &s[..36]), batch(9, &s[36..145]), batch(9, &s[145..])];
		let h = Some([432.04, 314.55, 200.4]);
		let (idx, c, r) = find(&bs, h).unwrap();
		assert_eq!(idx, vec![1, 2, 3]);
		assert!((r - 0.85).abs() < 0.01 && (c[2] - 201.25).abs() < 0.01);
		assert!(find(&bs, Some([440.0, 314.55, 200.4])).is_none(), "[b138 SC] a bubble 8 m from Ratchet is not his");
		assert!(find(&bs, None).is_none(), "no hero read yet");
		assert!(find(&bs[..1], h).is_none(), "flat water");
		assert!(find(&[batch(3, &sphere_pts([0.0; 3], 20.0, 300))], Some([0.0; 3])).is_none(), "too big");
		let cap: Vec<[f32; 3]> = s.iter().copied().filter(|p| p[2] > 201.25 + 0.6).collect();
		assert!(find(&[batch(3, &cap)], h).is_none(), "a low cap is not a bubble");
		let pool: Vec<[f32; 3]> = (0..60).map(|i| [431.0 + (i % 6) as f32 * 0.4, 313.6 + (i / 6) as f32 * 0.3, 200.4]).collect();
		assert!(find(&[batch(9, &s), batch(5, &pool)], h).is_none(), "level water touching the bubble: no fit, the game's bubble stays");
		let mixed_tex = vec![batch(1, &s[..36]), batch(2, &s[36..145]), batch(3, &s[145..])];
		assert_eq!(find(&mixed_tex, h).map(|f| f.0), Some(vec![0, 1, 2]), "the pieces' texture keys differ (animated): still one bubble");
	}

	/// Raise at the first sight, held, a hit ages, the drop runs DROP_S after the bubble is gone, then nothing; seen again later = a new raise.
	#[test]
	fn the_track_raises_holds_and_drops() {
		let mut t = Track { touched: Vec::new(), hero: None, at: None, since: None, seen: None, gone: None, hits: Vec::new(), movers: [Vec::new(), Vec::new()], field: 0, field_at: None, clock: 0.0, logged: 0, seed: 0.0 };
		let b = Some(([1.0, 2.0, 3.0], 0.85));
		t.see(b, 10.0);
		assert_eq!(t.shield(10.0, [1.0; 3], 1.0).unwrap().up_s, 0.0);
		for k in 1..=20 {
			t.see(b, 10.0 + k as f32 * 0.1); // seen every redraw
		}
		t.hits.push(([1.0, 0.0, 0.0], 11.9));
		let s = t.shield(12.0, [1.0; 3], 1.0).unwrap();
		assert!((s.up_s - 2.0).abs() < 1e-5 && s.drop == 0.0 && s.hits[0].is_some_and(|h| (h.1 - 0.1).abs() < 1e-5));
		t.see(None, 12.1);
		assert!((t.shield(12.35, [1.0; 3], 1.0).unwrap().drop - 0.5).abs() < 1e-4, "half dropped");
		assert!(t.shield(12.7, [1.0; 3], 1.0).is_none(), "dropped");
		t.see(b, 14.0);
		assert_eq!(t.shield(14.0, [1.0; 3], 1.0).unwrap().up_s, 0.0, "a new raise");
	}

	/// [b137 S2] The run_enh case: a slow redraw capped field 400's clock at 400 x dt + dt, field 401 starts one float step lower.
	/// The clock holds, the bubble stays raised and keeps its hits; a real jump back (savestate) still counts.
	#[test]
	fn a_rounding_step_back_of_the_clock_is_no_new_raise() {
		let dt = 0.02f32;
		let capped = next_clock(0.0, 400.0 * dt + dt);
		let next = next_clock(capped, 401.0 * dt);
		assert!(next >= capped, "clock held: {capped} -> {next}");
		assert_eq!(next_clock(8.0, 2.0), 2.0, "a jump back is taken");
		let mut t = Track { touched: Vec::new(), hero: None, at: None, since: None, seen: None, gone: None, hits: Vec::new(), movers: [Vec::new(), Vec::new()], field: 0, field_at: None, clock: 0.0, logged: 0, seed: 0.0 };
		let b = Some(([1.0, 2.0, 3.0], 0.85));
		t.see(b, 8.0);
		t.see(b, 8.0200005);
		t.hits.push(([1.0, 0.0, 0.0], 8.01));
		t.see(b, 8.0199995); // even without the clock fix: a hair back is no raise
		assert_eq!(t.since, Some(8.0));
		assert_eq!(t.hits.len(), 1, "hits kept");
		t.see(b, 2.0);
		assert_eq!(t.since, Some(2.0), "a real jump back is a new raise");
	}

	/// [b139 SR] A mover resting at the shell rings it; one inside the body, far away or leaving does not.
	#[test]
	fn a_mover_at_the_shell_rings_it_unless_it_leaves() {
		let c = [0.0, 0.0, 1.0];
		let prev = vec![(1, [1.3, 0.0, 1.0]), (2, [1.0, 0.0, 1.0]), (3, [3.0, 0.0, 1.0]), (4, [1.0, 0.0, 1.0]), (5, [0.2, 0.0, 1.0])];
		let cur = [(1, [1.1, 0.0, 1.0]), (2, [1.2, 0.0, 1.0]), (3, [3.0, 0.0, 1.0]), (4, [1.1, 0.0, 1.0]), (5, [0.2, 0.0, 1.0]), (6, [0.0, 1.15, 1.0])];
		let ids: Vec<u32> = touches(&prev, &cur, c, 0.85).iter().map(|t| t.0).collect();
		assert_eq!(ids, vec![1, 6], "1 arrives, 6 is new; 2 and 4 move away, 3 far, 5 inside");
	}

	#[test]
	fn a_mover_vanishing_at_the_shell_after_flying_in_is_a_hit() {
		let c = [0.0, 0.0, 1.0];
		let prev = [vec![(1, [3.0, 0.0, 1.0]), (2, [0.0, 3.0, 1.0]), (3, [0.0, 0.0, 5.0]), (4, [2.0, 0.0, 1.0])], vec![(1, [1.0, 0.0, 1.0]), (2, [0.0, 2.9, 1.0]), (3, [0.0, 0.0, 5.0]), (4, [2.1, 0.0, 1.0])]];
		let h = hits(&prev, &[(2, [0.0, 2.8, 1.0])], c, 0.85);
		assert_eq!(h, vec![[1.0, 0.0, 0.0]], "1 flew in and vanished at the shell; 2 still there; 3 far; 4 flew away");
		// [b138 SC] A-m3: a bolt collected into the body vanishes inside the dome; one gliding along the shell is no hit
		let bolt = [vec![(5, [1.0, 0.0, 1.0]), (6, [0.0, 1.0, 1.0])], vec![(5, [0.5, 0.0, 1.0]), (6, [0.7, 0.7, 1.0])]];
		assert!(hits(&bolt, &[], c, 0.85).is_empty(), "5 vanished at 0.5 m (inside), 6 moved along the shell");
	}
}
