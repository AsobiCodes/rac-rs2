//! [PC] b137 R (ledger R75): R&C2's rain for the engine's Enhanced rain (engine `viewer/rainfx`). Retail draws its rain as untextured
//! lines of the effect program (VU1 program 2, mode < 0 other than -2: a Gouraud line P -> Q, ALPHA 0x44; rac2/notes_fx_prog2.md),
//! which the GS layer capture turns into two thin world triangles per line (engine `gsfull/gs_layers.rs fx_line`: corners a0 a1 b0,
//! a1 b0 b1 with the line's two world points). Each field the lines are handed to the engine as segments: it finds the rain among
//! them (amount, slant, colour) and, while its own rain draws, says which to hold back. Facts: rac2/notes_rain.md.

use rac_engine::gsfull::fx_native::WVert;
use rac_engine::gsfull::layer_tris::LayerTri;
use rac_engine::viewer::gpu::layer_fx::WorldTri;
use rac_engine::viewer::rainfx::{self, detect::Seg};

/// The world segment of a line triangle (two of its three corners share a world point) and whether it is the first of its pair.
fn line_of(untextured: bool, world: Option<&[WVert; 3]>) -> Option<([f32; 3], [f32; 3], bool)> {
	if !untextured {
		return None;
	}
	let w = world?;
	let (p0, p1, p2) = (w[0].p, w[1].p, w[2].p);
	match (p0 == p1, p1 == p2) {
		(true, false) => Some((p0, p2, true)),
		(false, true) => Some((p0, p1, false)),
		_ => None,
	}
}

/// The field's world triangles `(w, src)` (ov_layers.rs `world_src` of `tris`) with the rain lines taken out while the engine's
/// Enhanced rain draws; every field's lines feed the engine's rain either way.
pub(super) fn take(tris: &[LayerTri], (w, src): (Vec<WorldTri>, Vec<usize>), eye: [f32; 3]) -> (Vec<WorldTri>, Vec<usize>) {
	// Per line (its first triangle): the segment and the colour of its first corner; per world triangle: its line's index.
	let mut segs: Vec<Seg> = Vec::new();
	let mut of: Vec<Option<usize>> = Vec::with_capacity(w.len());
	let mut first_at: Option<usize> = None;
	for (k, &i) in src.iter().enumerate() {
		let line = tris.get(i).and_then(|t| line_of(t.untextured, t.world.as_ref()));
		of.push(match line {
			// The placed world corners (the record's points are not the world's: ov_layers.rs `place`): a0 a1 b0.
			Some((_, _, true)) => {
				segs.push(Seg { a: w[k].pos[0], b: w[k].pos[2], rgba: w[k].col[0] });
				first_at = Some(segs.len() - 1);
				first_at
			}
			// The pair's second triangle follows its first (gs_layers.rs captures them back to back).
			Some((_, _, false)) => first_at.take(),
			None => None,
		});
	}
	if rainfx::log_on() { // [b138 RN] RV137 n6: read once (the engine caches it)
		let un = src.iter().filter(|&&i| tris.get(i).is_some_and(|t| t.untextured)).count();
		let unw = src.iter().filter(|&&i| tris.get(i).is_some_and(|t| t.untextured && t.world.is_some())).count();
		let all_un = tris.iter().filter(|t| t.untextured).count();
		eprintln!("rain2: {} world tris, {un} untextured ({unw} with a record), {} lines; layer tris {} untextured {all_un}", w.len(), segs.len(), tris.len());
		steep_log(&w);
	}
	let drops = rainfx::take(rainfx::SRC_PACK, &segs, eye);
	let fade = rainfx::splash_fade();
	let hide = debug_hide();
	let sheets = rainfx::hides();
	if drops.is_none() && fade.is_none() && hide.is_empty() && !sheets {
		return (w, src);
	}
	let keep: Vec<bool> = of.iter().zip(&w).map(|(l, t)| !hide.contains(&t.id) && !(sheets && STREAK_IDS.contains(&t.id)) && !l.is_some_and(|l| drops.as_ref().is_some_and(|d| d.get(l).copied().unwrap_or(false)))).collect();
	let src = src.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(s, _)| s).collect();
	let mut w: Vec<WorldTri> = w.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(t, _)| t).collect();
	if let Some(f) = fade {
		rings_fade(&mut w, eye, f);
	}
	(w, src)
}


/// [b137 R2] Find-out switch `RAC_RAIN_HIDE=id,id` (hex layer texture ids): those world triangles are left out (which draw is what).
fn debug_hide() -> &'static [u64] {
	static IDS: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
	IDS.get_or_init(|| std::env::var("RAC_RAIN_HIDE").map_or(Vec::new(), |v| v.split(',').filter_map(|s| u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok()).collect()))
}
/// [b137 R2] Retail's rain streaks on Oozla: textured layer quads (2..4 m tall, grey, faint), two texture ids; held back while the
/// Enhanced rain draws [C: b137 R2 runs c41 / c41h, RAC_RAIN_HIDE: the streaks go, nothing else changes].
const STREAK_IDS: [u64; 2] = [0x6131_dc76_644f_ef05, 0x34a3_739c_ab4f_ef05];

/// [b137 R2] The swamp's ripple rings (effect-program ground quads, one texture; rac2/notes_rain.md) [C: b137 R run d41].
const RING_ID: u64 = 0x1407_85ca_8faa_b002;

/// [b137 R2] Where the Enhanced splashes draw (`rainfx::splash_fade`: they fade out from `r0` to `r1` m round the eye), the game's
/// rings fade in the other way: the two never stack and the swamp keeps its rings beyond the splash area.
fn rings_fade(w: &mut [WorldTri], eye: [f32; 3], (r0, r1): (f32, f32)) {
	for t in w.iter_mut().filter(|t| t.id == RING_ID) {
		let c = [0, 1].map(|k| (t.pos[0][k] + t.pos[1][k] + t.pos[2][k]) / 3.0 - eye[k]);
		let d = (c[0] * c[0] + c[1] * c[1]).sqrt();
		let x = ((d - r0) / (r1 - r0).max(1e-3)).clamp(0.0, 1.0);
		let k = x * x * (3.0 - 2.0 * x);
		t.col.iter_mut().for_each(|c| c[3] *= k);
	}
}

/// [b137 R2] Find-out log (RAC_RAIN_LOG=2): per texture, how many world triangles have a long steep edge (a falling streak's shape).
fn steep_log(w: &[WorldTri]) {
	static LEVEL2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	if !*LEVEL2.get_or_init(|| std::env::var("RAC_RAIN_LOG").is_ok_and(|v| v == "2")) {
		return;
	}
	let mut by: std::collections::BTreeMap<u64, (usize, usize, f32, f32, [f32; 4])> = Default::default();
	for t in w {
		let e = by.entry(t.id).or_insert((0, 0, 0.0, 0.0, [0.0; 4]));
		e.0 += 1;
		let (mut best, mut dz) = (0.0f32, 0.0f32);
		for (a, b) in [(0, 1), (1, 2), (2, 0)] {
			let d = [0, 1, 2].map(|k| t.pos[b][k] - t.pos[a][k]);
			let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
			if l > best {
				(best, dz) = (l, d[2].abs());
			}
		}
		if best > 0.08 && dz > 0.6 * best {
			e.1 += 1;
			e.2 += best;
		}
		let s = [0, 1, 2].map(|k| ((t.pos[0][k] - t.pos[1][k]).abs()).max((t.pos[1][k] - t.pos[2][k]).abs()));
		e.3 += (s[0] * s[0] + s[1] * s[1]).sqrt().min(s[2].max(1e-4)) / s[2].max(1e-4);
		e.4 = t.col[0];
	}
	let rows: Vec<String> = by.iter().filter(|(_, e)| e.1 >= 4).map(|(id, e)| format!("{id:016x} n {} steep {} len {:.2} thin {:.2} add {} col {:.2?}", e.0, e.1, e.2 / e.1 as f32, e.3 / e.0 as f32, w.iter().find(|t| t.id == *id).is_some_and(|t| t.additive), e.4)).collect();
	eprintln!("rain2 steep: {} textures | {}", by.len(), rows.join(" | "));
}

#[cfg(test)]
mod tests {
	use super::*;

	fn line_tris(a: [f32; 3], b: [f32; 3]) -> [Option<[WVert; 3]>; 2] {
		let v = |p: [f32; 3], s: f32| WVert { p, off: [0.5 * s, 0.0] };
		[Some([v(a, 1.0), v(a, -1.0), v(b, 1.0)]), Some([v(a, -1.0), v(b, 1.0), v(b, -1.0)])]
	}

	/// Both triangles of a captured line give its segment once (first, then second); a sprite corner set gives none.
	#[test]
	fn line_triangles_give_their_segment() {
		let [t0, t1] = line_tris([1.0, 2.0, 9.0], [1.2, 2.0, 8.0]);
		assert_eq!(line_of(true, t0.as_ref()), Some(([1.0, 2.0, 9.0], [1.2, 2.0, 8.0], true)));
		assert_eq!(line_of(true, t1.as_ref()), Some(([1.0, 2.0, 9.0], [1.2, 2.0, 8.0], false)));
		let quad = WVert { p: [0.0; 3], off: [0.0; 2] };
		let sprite = [quad, WVert { p: [1.0, 0.0, 0.0], ..quad }, WVert { p: [0.0, 1.0, 0.0], ..quad }];
		assert_eq!(line_of(true, Some(&sprite)), None);
		assert_eq!(line_of(false, t0.as_ref()), None);
		assert_eq!(line_of(true, None), None);
	}
}
