//! [PC] Build 86 E (world shadows): the sun each level's baked (painted) terrain colours were lit from. Ignored test (RAC2_ISO =
//! the R&C2 PAL disc); writes `b86/e/sun_fit.txt` of the batch tree. Nothing here is drawn; the table it led to is
//! `planet_sun.rs`.
//!
//! Method: the level's terrain vertices (luma of the baked colour), per candidate direction d (elevations 15..75, 24 azimuths)
//! and its mirror m (same elevation, azimuth + 180):
//! - shadow asymmetry: the points the world (terrain, ties, shrubs, texel alpha cut 127) blocks towards d but not towards m
//!   against the points blocked towards m but not d. Overhead cover (the painted ambient darkness under roofs and trees) blocks
//!   both or neither and cancels; a painted sun from d leaves the first set darker: asym = (open - blocked) / open, Welch t.
//! - Lambert correlation (ground points, normal up >= 0.5): corr(luma, lit(d) - lit(m)), lit = max(n . d, 0) x unblocked.
//!   Antisymmetric again, so the even part of the painting (sky light, up-facing brighter) cancels.
//! A painted sun shows as one azimuth where both are clearly positive (and the mirror clearly negative); no such azimuth = the
//! level paints no sun.

/// [b131 PFA] The sun each level's sky paints (sky shells panorama).
#[path = "sky_sun_fit.rs"]
mod sky_sun_fit;

use rac_formats::level::Texture;
use rac_formats::mesh::Mesh;
use std::collections::HashMap;
use std::fmt::Write as _;

/// One caster triangle: corners, uvs (None: opaque), texture word.
#[derive(Clone, Copy)]
struct Tri {
	p: [[f32; 3]; 3],
	uv: Option<[[f32; 2]; 3]>,
	tex: u32,
}

/// Up to 32 consecutive triangles of one mesh and their bounding sphere.
struct Chunk {
	s: [f32; 4],
	tris: std::ops::Range<usize>,
}

/// The casters of a level in chunks, binned in a 2D grid of `CELL` m by their sphere's footprint.
struct Scene<'a> {
	tris: Vec<Tri>,
	chunks: Vec<Chunk>,
	grid: HashMap<(i32, i32), Vec<u32>>,
	tex: &'a HashMap<u32, Texture>,
}

const CELL: f32 = 8.0;
/// How far a caster may stand from the ground point (m).
const REACH: f32 = 100.0;
/// Texel alpha a blocker keeps (the tie cut, 64/128).
const CUT: u8 = 127;

impl<'a> Scene<'a> {
	fn new(meshes: &[&Mesh], tex: &'a HashMap<u32, Texture>) -> Self {
		let mut s = Scene { tris: Vec::new(), chunks: Vec::new(), grid: HashMap::new(), tex };
		for m in meshes {
			let has_uv = m.uvs.len() == m.positions.len();
			for group in m.faces.chunks(32) {
				let start = s.tris.len();
				let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
				for (t, f) in group {
					let p = f.map(|k| m.positions[k as usize]);
					for v in &p {
						for k in 0..3 {
							lo[k] = lo[k].min(v[k]);
							hi[k] = hi[k].max(v[k]);
						}
					}
					s.tris.push(Tri { p, uv: has_uv.then(|| f.map(|k| m.uvs[k as usize])), tex: *t });
				}
				let c = [0, 1, 2].map(|k| (lo[k] + hi[k]) * 0.5);
				let r = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() * 0.5;
				if !(r.is_finite() && c.iter().all(|x| x.is_finite())) || r > 1500.0 {
					s.tris.truncate(start);
					continue;
				}
				let id = s.chunks.len() as u32;
				s.chunks.push(Chunk { s: [c[0], c[1], c[2], r], tris: start..s.tris.len() });
				let cell = |x: f32| (x / CELL).floor() as i32;
				for gx in cell(c[0] - r)..=cell(c[0] + r) {
					for gy in cell(c[1] - r)..=cell(c[1] + r) {
						s.grid.entry((gx, gy)).or_default().push(id);
					}
				}
			}
		}
		s
	}

	/// Whether a texel that survives the cut sits at barycentric (u, v) of `t`.
	fn opaque(&self, t: &Tri, u: f32, v: f32) -> bool {
		let (Some(x), Some([a, b, c])) = (self.tex.get(&t.tex), t.uv) else { return true };
		let w = 1.0 - u - v;
		let uv = [a[0] * w + b[0] * u + c[0] * v, a[1] * w + b[1] * u + c[1] * v];
		let px = (uv[0].rem_euclid(1.0) * x.w as f32) as usize % x.w.max(1);
		let py = (uv[1].rem_euclid(1.0) * x.h as f32) as usize % x.h.max(1);
		x.rgba.get(py * x.w + px).map_or(true, |p| p[3] >= CUT)
	}

	/// Any caster within `REACH` along unit `d` from `o` (`stamp` / `mark`: each chunk tested once per ray).
	fn blocked(&self, o: [f32; 3], d: [f32; 3], stamp: &mut [u32], mark: u32) -> bool {
		let h = (d[0] * d[0] + d[1] * d[1]).sqrt();
		let n = ((REACH * h) / (CELL * 0.25)).ceil() as usize;
		let mut last = (i32::MIN, i32::MIN);
		for i in 0..=n {
			let t = if n == 0 { 0.0 } else { REACH * i as f32 / n as f32 };
			let cell = (((o[0] + d[0] * t) / CELL).floor() as i32, ((o[1] + d[1] * t) / CELL).floor() as i32);
			if cell == last {
				continue;
			}
			last = cell;
			let Some(ids) = self.grid.get(&cell) else { continue };
			for &id in ids {
				if stamp[id as usize] == mark {
					continue;
				}
				stamp[id as usize] = mark;
				let c = &self.chunks[id as usize];
				let v = [c.s[0] - o[0], c.s[1] - o[1], c.s[2] - o[2]];
				let tc = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
				if tc < -c.s[3] || tc > REACH + c.s[3] || v[0] * v[0] + v[1] * v[1] + v[2] * v[2] - tc * tc > c.s[3] * c.s[3] {
					continue;
				}
				for tri in &self.tris[c.tris.clone()] {
					if let Some((s, u, w)) = super::hit(o, d, tri.p[0], tri.p[1], tri.p[2]) {
						if s <= REACH && self.opaque(tri, u, w) {
							return true;
						}
					}
				}
			}
		}
		false
	}
}

/// Unit vector towards elevation `el`, azimuth `az` (degrees; azimuth from +x towards +y).
fn dir_of(el: f32, az: f32) -> [f32; 3] {
	let (e, a) = (el.to_radians(), az.to_radians());
	[e.cos() * a.cos(), e.cos() * a.sin(), e.sin()]
}

/// (elevation, azimuth) in degrees of a direction.
fn angles(d: [f32; 3]) -> (f32, f32) {
	let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
	((d[2] / n).clamp(-1.0, 1.0).asin().to_degrees(), d[1].atan2(d[0]).to_degrees().rem_euclid(360.0))
}

/// A ground sample: offset position, normal (faces turned up), baked luma (0x80 = 1).
struct Pt {
	p: [f32; 3],
	n: [f32; 3],
	y: f32,
}

/// The level's terrain vertices with a baked colour, at most `max` of them (every k-th), normals from their faces (each face turned
/// to face up first: the strips' winding is not known).
fn samples(terrain: &[Mesh], max: usize) -> Vec<Pt> {
	let mut out = Vec::new();
	for m in terrain.iter().filter(|m| m.colours.len() == m.positions.len()) {
		let mut nrm = vec![[0.0f32; 3]; m.positions.len()];
		for (_, f) in &m.faces {
			let [a, b, c] = f.map(|k| m.positions[k as usize]);
			let (e1, e2) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
			let mut n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
			if n[2] < 0.0 {
				n = n.map(|x| -x);
			}
			for k in f {
				for j in 0..3 {
					nrm[*k as usize][j] += n[j];
				}
			}
		}
		for (k, (p, c)) in m.positions.iter().zip(&m.colours).enumerate() {
			let l = (nrm[k][0] * nrm[k][0] + nrm[k][1] * nrm[k][1] + nrm[k][2] * nrm[k][2]).sqrt();
			let n = if l > 1e-9 { nrm[k].map(|x| x / l) } else { [0.0, 0.0, 1.0] };
			let y = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 128.0;
			out.push(Pt { p: [p[0] + n[0] * 0.2, p[1] + n[1] * 0.2, p[2] + n[2] * 0.2 + 0.25], n, y });
		}
	}
	let stride = (out.len() / max).max(1);
	out.into_iter().step_by(stride).collect()
}

/// Per point, per direction of `dirs`: blocked (one bool per direction, point-major).
fn visibility(scene: &Scene, pts: &[Pt], dirs: &[[f32; 3]]) -> Vec<bool> {
	let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(12);
	let per = pts.len().div_ceil(threads).max(1);
	let mut out = vec![false; pts.len() * dirs.len()];
	std::thread::scope(|sc| {
		for (pc, oc) in pts.chunks(per).zip(out.chunks_mut(per * dirs.len())) {
			sc.spawn(move || {
				let mut stamp = vec![0u32; scene.chunks.len()];
				let mut mark = 0u32;
				for (i, p) in pc.iter().enumerate() {
					for (k, d) in dirs.iter().enumerate() {
						mark += 1;
						oc[i * dirs.len() + k] = scene.blocked(p.p, *d, &mut stamp, mark);
					}
				}
			});
		}
	});
	out
}

/// The two antisymmetric scores of direction index `a` against `b` (its mirror): (shadow asym, Welch t, n blocked-a-only,
/// n blocked-b-only, Lambert corr).
fn score(pts: &[Pt], vis: &[bool], nd: usize, dirs: &[[f32; 3]], a: usize, b: usize) -> (f32, f32, usize, usize, f32) {
	let (mut s1, mut q1, mut n1, mut s2, mut q2, mut n2) = (0.0f64, 0.0f64, 0usize, 0.0f64, 0.0f64, 0usize);
	let (mut sx, mut sy, mut sxx, mut syy, mut sxy, mut ng) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0usize);
	for (i, p) in pts.iter().enumerate() {
		let (ba, bb) = (vis[i * nd + a], vis[i * nd + b]);
		let y = p.y as f64;
		if ba && !bb {
			s1 += y;
			q1 += y * y;
			n1 += 1;
		} else if bb && !ba {
			s2 += y;
			q2 += y * y;
			n2 += 1;
		}
		if p.n[2] >= 0.5 {
			let lit = |k: usize, blk: bool| if blk { 0.0 } else { (p.n[0] * dirs[k][0] + p.n[1] * dirs[k][1] + p.n[2] * dirs[k][2]).max(0.0) as f64 };
			let x = lit(a, ba) - lit(b, bb);
			sx += x;
			sy += y;
			sxx += x * x;
			syy += y * y;
			sxy += x * y;
			ng += 1;
		}
	}
	let stats = |s: f64, q: f64, n: usize| {
		let m = s / n.max(1) as f64;
		(m, (q / n.max(1) as f64 - m * m).max(0.0))
	};
	let ((m1, v1), (m2, v2)) = (stats(s1, q1, n1), stats(s2, q2, n2));
	let ok = n1 >= 20 && n2 >= 20;
	let asym = if ok { ((m2 - m1) / m2.max(1e-3)) as f32 } else { 0.0 };
	let t = if ok { ((m2 - m1) / (v1 / n1 as f64 + v2 / n2 as f64).sqrt().max(1e-9)) as f32 } else { 0.0 };
	let g = ng.max(1) as f64;
	let cov = sxy / g - (sx / g) * (sy / g);
	let vx = sxx / g - (sx / g).powi(2);
	let vy = syy / g - (sy / g).powi(2);
	let corr = if ng >= 50 && vx > 1e-12 && vy > 1e-12 { (cov / (vx * vy).sqrt()) as f32 } else { 0.0 };
	(asym, t, n1, n2, corr)
}

/// First harmonic of a curve over equally spaced azimuths (an antisymmetric curve has no even part): (azimuth of its peak,
/// amplitude, share of the curve's power it holds; 1 = one clean direction, near 0 = noise or several directions).
fn harmonic(v: &[f32]) -> (f32, f32, f32) {
	let n = v.len().max(1) as f32;
	let (mut a, mut b, mut p) = (0.0f32, 0.0f32, 0.0f32);
	for (k, x) in v.iter().enumerate() {
		let az = (k as f32 * 360.0 / n).to_radians();
		a += x * az.cos();
		b += x * az.sin();
		p += x * x;
	}
	let amp = 2.0 * (a * a + b * b).sqrt() / n;
	let share = if p > 1e-12 { amp * amp * n * 0.5 / p } else { 0.0 };
	(b.atan2(a).to_degrees().rem_euclid(360.0), amp, share)
}

/// The rule a painted sun must pass (planet_sun.rs): at an elevation >= `MIN_EL` the shadow test's curve peaks at t >= `MIN_T`, both
/// curves (t and corr) are one clean direction (first harmonic >= `MIN_SHARE` of their power), the Lambert curve's swing is
/// >= `MIN_CORR`, and the two directions lie within `MAX_APART` degrees. Returns (el, az of the t curve, az of the corr curve).
const MIN_EL: f32 = 35.0;
const MIN_T: f32 = 6.0;
const MIN_SHARE: f32 = 0.7;
const MIN_CORR: f32 = 0.06;
const MAX_APART: f32 = 30.0;

/// The slab check of direction index `k`: (share of the points it blocks, their mean luma, the open points' mean luma). World
/// shadows from `k` darken every blocked point (roofed ones too, which the antisymmetric scores leave out): the painting must
/// already hold them darker than the open ground, else the casters lay one slab over ground it paints lit (wave 2A).
fn slab(pts: &[Pt], vis: &[bool], nd: usize, k: usize) -> (f32, f32, f32) {
	let (mut sb, mut nb, mut so, mut no) = (0.0f64, 0usize, 0.0f64, 0usize);
	for (i, p) in pts.iter().enumerate() {
		if vis[i * nd + k] {
			sb += p.y as f64;
			nb += 1;
		} else {
			so += p.y as f64;
			no += 1;
		}
	}
	(nb as f32 / pts.len().max(1) as f32, (sb / nb.max(1) as f64) as f32, (so / no.max(1) as f64) as f32)
}

fn apart(a: f32, b: f32) -> f32 {
	let d = (a - b).rem_euclid(360.0);
	d.min(360.0 - d)
}

#[test]
fn harmonic_finds_one_direction() {
	let v: Vec<f32> = (0..24).map(|k| 3.0 * ((k as f32 * 15.0 - 90.0).to_radians()).cos()).collect();
	let (az, amp, share) = harmonic(&v);
	assert!((az - 90.0).abs() < 0.01 && (amp - 3.0).abs() < 0.01 && (share - 1.0).abs() < 0.01, "{az} {amp} {share}");
	assert!((apart(350.0, 10.0) - 20.0).abs() < 1e-4 && (apart(90.0, 270.0) - 180.0).abs() < 1e-4);
}

#[test]
#[ignore = "reads the R&C2 disc (RAC2_ISO); writes b86/e/sun_fit.txt; RAC2_FIT_LEVELS = a comma list (default all)"]
fn painted_sun_fit() {
	let iso = std::env::var("RAC2_ISO").expect("RAC2_ISO");
	let only: Option<Vec<usize>> = std::env::var("RAC2_FIT_LEVELS").ok().map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect());
	const ELS: [f32; 7] = [15.0, 25.0, 35.0, 45.0, 55.0, 65.0, 75.0];
	const AZS: usize = 24;
	let mut out = String::from("# build 86 E: painted sun fit per level (sun_fit.rs). asym/t = shadow asymmetry, corr = Lambert correlation; az from +x to +y\n");
	for level in 0..27usize {
		if only.as_ref().is_some_and(|o| !o.contains(&level)) {
			continue;
		}
		let Ok(w) = crate::world::World::load(&iso, level, None) else { continue };
		let Ok(lv) = rac_formats::rc2::level::load_level(&iso, level) else { continue };
		let lights = rac_formats::rc2::gameplay::lights(&lv.gameplay).unwrap_or_default();
		// The disc's own vertex colours (the painting), not `World`'s terrain with the key light's Lambert baked in on top.
		// R&C2 terrain colour = the record's RGBA5551 base (the painting) + the level lights' Lambert (formats terrain.rs
		// `fragment_colours`, gameplay.rs `baked_raw`): dark lights leave the base alone (plain `terrain` has no colours at all).
		let dark = vec![rac_formats::gameplay::DirLight { colour: [[0.0; 3]; 2], dir: [[0.0, 0.0, -1.0]; 2], wrap: [0.0; 2] }; 256];
		let unlit = lv.terrain_block().ok().and_then(|b| rac_formats::terrain::terrain_lit(b, 0, Some(&dark)).ok()).filter(|u| u.len() == w.terrain.len());
		let luma = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
		let key = lights.first().and_then(|li| (0..2).filter(|&k| li.dir[k].iter().map(|x| x * x).sum::<f32>() > 1e-6).max_by(|&a, &b| luma(li.colour[a]).total_cmp(&luma(li.colour[b]))).map(|k| li.dir[k].map(|x| -x)));
		let mut meshes: Vec<&Mesh> = w.terrain.iter().collect();
		meshes.extend(w.ties.iter().map(|t| &t.lods[0]));
		meshes.extend(w.shrubs.iter().map(|s| &s.mesh));
		let scene = Scene::new(&meshes, &w.textures);
		let pts = samples(unlit.as_deref().unwrap_or(&w.terrain), 4000);
		let mean_y = pts.iter().map(|p| p.y).sum::<f32>() / pts.len().max(1) as f32;
		let src = if unlit.is_some() { "disc colours" } else { "LIT colours" };
		let mut dirs: Vec<[f32; 3]> = Vec::new();
		for el in ELS {
			for k in 0..AZS {
				dirs.push(dir_of(el, k as f32 * 360.0 / AZS as f32));
			}
		}
		let up = dirs.len();
		dirs.push([0.0, 0.0, 1.0]);
		let (kel, kaz) = key.map(angles).unwrap_or((0.0, 0.0));
		let has_key = key.is_some() && kel > 1.0;
		if has_key {
			dirs.push(dir_of(kel, kaz));
			dirs.push(dir_of(kel, kaz + 180.0));
		}
		let t0 = std::time::Instant::now();
		let vis = visibility(&scene, &pts, &dirs);
		let nd = dirs.len();
		let open = pts.len().max(1) as f32;
		let _ = writeln!(out, "\nlevel {level}: {} points ({src}, mean luma {mean_y:.3}), {} chunks, key light el {kel:.0} az {kaz:.0}, {:.1} s", pts.len(), scene.chunks.len(), t0.elapsed().as_secs_f32());
		let roofed = (0..pts.len()).filter(|&i| vis[i * nd + up]).count() as f32 / open;
		let (_, yr, yu) = slab(&pts, &vis, nd, up);
		let _ = writeln!(out, "  blocked straight up {roofed:.2} (luma roofed {yr:.3}, open {yu:.3})");
		let mut rows = Vec::new();
		for (e, el) in ELS.iter().enumerate() {
			for k in 0..AZS {
				let (a, b) = (e * AZS + k, e * AZS + (k + AZS / 2) % AZS);
				let (asym, t, n1, n2, corr) = score(&pts, &vis, nd, &dirs, a, b);
				let blk = (0..pts.len()).filter(|&i| vis[i * nd + a]).count() as f32 / open;
				rows.push((*el, k as f32 * 360.0 / AZS as f32, asym, t, n1, n2, corr, blk));
			}
		}
		let line = |r: &(f32, f32, f32, f32, usize, usize, f32, f32)| format!("el {:2.0} az {:3.0}: asym {:+.3} t {:+6.1} (n {} / {}) corr {:+.3} blocked {:.2}", r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7);
		let mut by_t = rows.clone();
		by_t.sort_by(|a, b| b.3.total_cmp(&a.3));
		for r in by_t.iter().take(5) {
			let _ = writeln!(out, "  best t    {}", line(r));
		}
		let mut by_c = rows.clone();
		by_c.sort_by(|a, b| b.6.total_cmp(&a.6));
		for r in by_c.iter().take(3) {
			let _ = writeln!(out, "  best corr {}", line(r));
		}
		let be = by_t[0].0;
		let curve: Vec<String> = rows.iter().filter(|r| r.0 == be).map(|r| format!("{:.0}:{:+.0}/{:+.2}", r.1, r.3, r.6)).collect();
		let _ = writeln!(out, "  curve el {be:.0} (az:t/corr) {}", curve.join(" "));
		let mut pick: Option<(f32, f32, f32, f32)> = None;
		for el in ELS {
			let at: Vec<&(f32, f32, f32, f32, usize, usize, f32, f32)> = rows.iter().filter(|r| r.0 == el).collect();
			let (az_t, amp_t, sh_t) = harmonic(&at.iter().map(|r| r.3).collect::<Vec<_>>());
			let (az_c, amp_c, sh_c) = harmonic(&at.iter().map(|r| r.6).collect::<Vec<_>>());
			let peak = at.iter().map(|r| r.3).fold(f32::MIN, f32::max);
			let ok = el >= MIN_EL && peak >= MIN_T && sh_t >= MIN_SHARE && sh_c >= MIN_SHARE && amp_c >= MIN_CORR && apart(az_t, az_c) <= MAX_APART;
			let e = ELS.iter().position(|x| *x == el).unwrap_or(0);
			let (sb, yb, yo) = slab(&pts, &vis, nd, e * AZS + (az_t / (360.0 / AZS as f32)).round() as usize % AZS);
			let _ = writeln!(out, "  fit el {el:2.0}: t az {az_t:3.0} amp {amp_t:4.1} share {sh_t:.2} peak {peak:+5.1} | corr az {az_c:3.0} amp {amp_c:.3} share {sh_c:.2} | apart {:3.0} | slab {sb:.2} blocked luma {yb:.3} open {yo:.3}{}", apart(az_t, az_c), if ok { "  PASS" } else { "" });
			if ok && pick.map_or(true, |p| amp_t > p.3) {
				pick = Some((el, az_t, az_c, amp_t));
			}
		}
		match pick {
			Some((el, az_t, az_c, _)) => {
				let _ = writeln!(out, "  verdict SUN el {el:.0} az {az_t:.0} (corr az {az_c:.0})");
			}
			None => {
				let _ = writeln!(out, "  verdict none");
			}
		}
		if has_key {
			let (asym, t, n1, n2, corr) = score(&pts, &vis, nd, &dirs, nd - 2, nd - 1);
			let _ = writeln!(out, "  key light   {}", line(&(kel, kaz, asym, t, n1, n2, corr, 0.0)));
		}
		eprint!("{}", out.rsplit("\nlevel ").next().unwrap_or(""));
	}
	let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../b86/e"));
	std::fs::create_dir_all(&dir).unwrap();
	let name = if only.is_some() { "sun_fit_some.txt" } else { "sun_fit.txt" };
	std::fs::write(dir.join(name), &out).unwrap();
}

/// [b103 W] Tie sizes per level (record world sphere radius, formats ties.rs `TieCull::radius`): the data behind
/// planet_sun.rs `SMALL_TIE`. Writes b103/w/tie_sizes.txt.
#[test]
#[ignore = "reads the R&C2 disc (RAC2_ISO); writes b103/w/tie_sizes.txt"]
fn tie_sizes() {
	let iso = std::env::var("RAC2_ISO").expect("RAC2_ISO");
	const BINS: [f32; 10] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 20.0, 40.0, f32::INFINITY];
	let mut out = String::from("# b103 W: tie world-sphere radius per level: count (sum r^2) per bin; bins are upper edges in m\n");
	for level in 0..27usize {
		let Ok(w) = crate::world::World::load(&iso, level, None) else { continue };
		let mut n = [0usize; 10];
		let mut a = [0f32; 10];
		for t in &w.ties {
			let r = t.cull.radius;
			let b = BINS.iter().position(|&e| r < e).unwrap_or(9);
			n[b] += 1;
			a[b] += r * r;
		}
		out += &format!("level {level:2} ties {:5}:", w.ties.len());
		for b in 0..10 {
			out += &format!(" <{}:{}({:.0})", BINS[b], n[b], a[b]);
		}
		out += "\n";
	}
	let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../b103/w"));
	std::fs::create_dir_all(&dir).unwrap();
	std::fs::write(dir.join("tie_sizes.txt"), &out).unwrap();
}
