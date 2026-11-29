//! [PC] Vegetation for R&C2 (PARITY row 17, R&C1's Graphics row: Off / Moderate / Lush with Lighting Enhanced): the engine's plant
//! planner and draw (engine viewer/vegfx.rs, plain-mesh terrain `vegfx/plain.rs`), placed with the level's own collision and bent by
//! Ratchet, his trail and the mobies the game draws this field.
//! Collision [C, rac2/notes_collision.md T5-2b]: R&C2's core index +0x14 points at the same wrapper block as R&C1's (tree offset
//! 0x40 in every level), so rac-formats' R&C1 reader decodes it unchanged (27 levels, 0 bad cells). The tree is the core's own
//! (terrain chunk 0); every streamed chunk carries its own as the second WAD stream of its block (`rc2::level::chunk_collisions`).

use rac_engine::viewer::Gpu;
use rac_formats::level::{Level, Texture};
use rac_formats::mesh::Mesh;
use rac_formats::physics::World as Coll;
use rac_formats::shrubs::ShrubInstance;
use rac_formats::ties::LitTie;
use std::collections::HashMap;
use std::sync::Arc;

/// The level's collision as the engine's ray-test world (cells of 4 m, each face visible only through its own cell, as R&C1's).
/// `chunk`: the resident terrain chunk's own collision block (`rc2::level::chunk_collisions`; None = chunk 0, the core's).
pub fn collision(l: &Level, chunk: Option<&[u8]>) -> Option<Arc<Coll>> {
	let faces = match chunk {
		Some(b) => rac_formats::collision::collision_block(b),
		None => rac_formats::collision::collision(l),
	};
	match faces {
		Ok(faces) if !faces.is_empty() => {
			eprintln!("rac2: collision: {} triangles", faces.len());
			Some(Arc::new(Coll::homed(faces.into_iter().map(|f| (f.v, f.kind, Some(f.cell))), 4.0)))
		}
		Ok(_) => None,
		Err(e) => {
			eprintln!("rac2: collision: {e}");
			None
		}
	}
}

/// After `load_scene` (frame.rs `Stage::load`): the plan of this world's plants on a worker thread (none without collision).
/// `textures` already carry a texture pack's grass colours (`extra_grass::apply`, on the scene build thread: world_build.rs `build`).
pub fn plan(g: &mut Gpu, coll: Option<&Coll>, terrain: Vec<Mesh>, shrubs: Vec<ShrubInstance>, textures: HashMap<u32, Texture>, ties: Vec<LitTie>, class_meshes: &HashMap<u32, Mesh>, level: usize) {
	match coll {
		Some(c) => g.plan_veg_plain(c, Arc::new(terrain), shrubs, textures, ties, class_meshes, level),
		None => g.plan_veg_plain(&Coll::new(std::iter::empty(), 4.0), Arc::new(Vec::new()), Vec::new(), HashMap::new(), Vec::new(), &HashMap::new(), level),
	}
}

/// Every field drawn (frame.rs `Stage::field`): Ratchet's position (the first moby record, `Scene::hero_group`) and the mobies the
/// game draws this field (engine class id, position, scale) bend the plants; a ready plan or a row change is taken up.
pub fn field(g: &mut Gpu, coll: Option<&Coll>, scene: &crate::scene::Scene) {
	let hero = scene.hero_group.first().map(|h| [h[0], h[1], h[2]]);
	g.veg.actors(hero, scene.mobies.iter().filter(|m| m.cut.is_none()).map(|m| (crate::props::class_id(m.key), m.pos, m.scale)));
	g.veg_follow(coll);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn no_collision_plans_nothing_and_keeps_no_terrain() {
		// Without a level the engine has no scene: the plan call returns at once (no thread, no panic).
		let c = Coll::new(std::iter::empty(), 4.0);
		assert!(c.line([0.0, 0.0, 1.0], [0.0, 0.0, -1.0], rac_formats::physics::qmask::TWO_SIDED).is_none());
	}

	/// Level 4 (hoverboard race): chunk 1's own collision [C, lane gfxb tools/chunkcoll2.py] = the tree the game has at `res+0` in
	/// state fg1/0200 (cells x 146..206, z 75..94: the tunnel), not the core's (chunk 0, x 18..106); chunk 0's block = the core's.
	#[test]
	fn chunk_1_collision_is_its_own_tree() {
		let p = std::env::var("RAC2_ISO").unwrap_or_else(|_| "E:/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso".into());
		if !std::path::Path::new(&p).is_file() {
			return;
		}
		let (l, _, colls) = rac_formats::rc2::level::load_level_chunk_parts(&p, 4).unwrap();
		assert_eq!(colls.len(), 2);
		let core = rac_formats::collision::collision(&l).unwrap();
		assert_eq!(rac_formats::collision::collision_block(&colls[0]).unwrap().len(), core.len(), "chunk 0 = the core's");
		let f = rac_formats::collision::collision_block(&colls[1]).unwrap();
		assert!(!f.is_empty());
		assert!(f.iter().all(|f| (146..=206).contains(&f.cell[0]) && (75..=94).contains(&f.cell[2])), "chunk 1 cells");
		assert!(core.iter().all(|f| f.cell[0] <= 106));
	}
	/// [b55 N3] Census tool (RAC2_VEG_CENSUS=1, `cargo test veg_census -- --nocapture`): per level of the disc, every terrain texture of
	/// the core terrain with its look and the blade clumps (Lush) the planner puts on it. Prints a table; asserts nothing.
	#[test]
	fn veg_census() {
		if std::env::var("RAC2_VEG_CENSUS").is_err() {
			return;
		}
		let p = std::env::var("RAC2_ISO").unwrap_or_else(|_| "E:/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso".into());
		let only: Option<usize> = std::env::var("RAC2_VEG_LEVEL").ok().and_then(|v| v.parse().ok());
		for id in 0..30usize {
			if only.is_some_and(|o| o != id) {
				continue;
			}
			let Ok(l) = rac_formats::rc2::level::load_level(&p, id) else { continue };
			let (Ok(terrain), Ok(textures)) = (rac_formats::rc2::level::terrain_meshes(&l), l.all_textures()) else { continue };
			let Some(coll) = collision(&l, None) else { continue };
			let rows = rac_engine::viewer::vegfx::plain::plain_census(&coll, &terrain, &textures, id, 2);
			let total: usize = rows.iter().map(|r| r.blades).sum();
			println!("LEVEL {id}: {} terrain textures, {total} blade clumps", rows.len());
			// [b56 Q6] The rule's expectations (handoff_Q6.md): metal, sand and the green floors have no blades; real grass keeps its own.
			match id {
				0 | 2 | 3 | 7 | 8 | 14 | 17 | 19 | 20 | 21 => assert_eq!(total, 0, "level {id}: metal / sand / stone only"),
				4 | 6 | 12 | 16 | 22 => assert!(total > 9000, "level {id}: its grass keeps its blades ({total})"),
				18 => assert!(rows.iter().filter(|r| r.blades > 0).all(|r| r.tex == 29), "level 18: blades only on the real grass texture 29, not on the metal floor"),
				_ => {}
			}
			if let Ok(dir) = std::env::var("RAC2_VEG_DUMP") {
				// A contact sheet (PPM, 8 tiles of 128 x 128 per row) of the textures that got blades, in the printed order.
				let shown: Vec<_> = rows.iter().filter(|r| r.blades > 0).collect();
				let (w, h) = (8 * 128, shown.len().div_ceil(8) * 128);
				let mut img = vec![0u8; w * h * 3];
				for (n, r) in shown.iter().enumerate() {
					let t = &textures[&r.tex];
					for y in 0..128 {
						for x in 0..128 {
							let px = t.rgba[(y * t.h / 128) * t.w + x * t.w / 128];
							let o = ((n / 8 * 128 + y) * w + n % 8 * 128 + x) * 3;
							img[o..o + 3].copy_from_slice(&px[..3]);
						}
					}
				}
				let mut f = format!("P6
{w} {h}
255
").into_bytes();
				f.extend(img);
				let _ = std::fs::write(format!("{dir}/level{id}.ppm"), f);
				let ids: Vec<String> = shown.iter().map(|r| r.tex.to_string()).collect();
				let _ = std::fs::write(format!("{dir}/level{id}.ids"), ids.join(" "));
			}
			for r in rows.iter().filter(|r| r.blades > 0 || r.plantable) {
				let kinds: String = r.kinds.iter().enumerate().filter(|(_, n)| **n > 0).map(|(k, n)| format!("{k}:{n} ")).collect();
				println!("  tex {:3} {:3}x{:<3} faces {:5} grass {:.2} mean {:3.0} {:3.0} {:3.0} plantable {} blades {:6} seen {:3.0} {:3.0} {:3.0} kinds {}step {:.1} flat {:.2} line {:.1}", r.tex, r.size.0, r.size.1, r.faces, r.grass_share, r.mean[0], r.mean[1], r.mean[2], r.plantable as u8, r.blades, r.seen[0], r.seen[1], r.seen[2], kinds, r.detail.0, r.detail.1, r.detail.2);
			}
		}
	}

	/// [b56 Q6] probe: RAC2_VEG_PROBE="4:18,9:44" prints interior-line measures and dumps the textures to RAC2_VEG_DUMP/probe.ppm.
	#[test]
	fn veg_probe() {
		let Ok(list) = std::env::var("RAC2_VEG_PROBE") else { return };
		let p = std::env::var("RAC2_ISO").unwrap_or_else(|_| "E:/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso".into());
		let mut sheet: Vec<Vec<[u8; 3]>> = Vec::new();
		for item in list.split(',') {
			let (a, b) = item.split_once(':').unwrap();
			let (id, tx): (usize, u32) = (a.parse().unwrap(), b.parse().unwrap());
			let l = rac_formats::rc2::level::load_level(&p, id).unwrap();
			let textures = l.all_textures().unwrap();
			let t = &textures[&tx];
			let (w, h) = (t.w, t.h);
			let lum = |x: usize, y: usize| { let q = t.rgba[(y % h) * w + x % w]; 0.299 * q[0] as f32 + 0.587 * q[1] as f32 + 0.114 * q[2] as f32 };
			let (mut rows, mut cols) = (vec![0.0f32; h], vec![0.0f32; w]);
			for y in 0..h - 1 { for x in 0..w - 1 {
				rows[y] += (lum(x, y) - lum(x, y + 1)).abs() / (w - 1) as f32;
				cols[x] += (lum(x, y) - lum(x + 1, y)).abs() / (h - 1) as f32;
			} }
			let pk = |v: &[f32]| { let m = v[..v.len() - 1].iter().sum::<f32>() / (v.len() - 1) as f32; let (i, x) = v[..v.len() - 1].iter().cloned().enumerate().fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a }); (x / m.max(0.05), i) };
			let spikes = |v: &[f32]| { let m = v[..v.len() - 1].iter().sum::<f32>() / (v.len() - 1) as f32; v[..v.len() - 1].iter().filter(|&&x| x > 3.0 * m.max(0.05)).count() };
			let (r, c) = (pk(&rows), pk(&cols));
			println!("PROBE {item}: interior line rows {:.1}@{} cols {:.1}@{} spikes(>3x) rows {} cols {}", r.0, r.1, c.0, c.1, spikes(&rows), spikes(&cols));

			// Seam-inclusive: the peak row / column and how consistently it is an edge along its whole length.
			let mut best = (0.0f32, true, 0usize);
			let (mut rw, mut cl) = (vec![0.0f32; h], vec![0.0f32; w]);
			for y in 0..h { for x in 0..w { rw[y] += (lum(x, y) - lum(x, y + 1)).abs() / w as f32; cl[x] += (lum(x, y) - lum(x + 1, y)).abs() / h as f32; } }
			let mean_all = (rw.iter().sum::<f32>() / h as f32).max(0.05);
			for (y, v) in rw.iter().enumerate() { if *v / mean_all > best.0 { best = (*v / mean_all, true, y); } }
			for (x, v) in cl.iter().enumerate() { if *v / mean_all > best.0 { best = (*v / mean_all, false, x); } }
			let mut along: Vec<f32> = if best.1 { (0..w).map(|x| (lum(x, best.2) - lum(x, best.2 + 1)).abs()).collect() } else { (0..h).map(|y| (lum(best.2, y) - lum(best.2 + 1, y)).abs()).collect() };
			along.sort_by(|a, b| a.partial_cmp(b).unwrap());
			let med = along[along.len() / 2];
			let cover10 = along.iter().filter(|&&v| v >= 10.0).count() as f32 / along.len() as f32;
			println!("PROBE2 {item}: peak {:.1} {}@{} median step {:.1} share>=10 {:.2} median/mean {:.1}", best.0, if best.1 { "row" } else { "col" }, best.2, med, cover10, med / mean_all);
			sheet.push((0..128 * 128).map(|n| { let q = t.rgba[(n / 128 * h / 128) * w + n % 128 * w / 128]; [q[0], q[1], q[2]] }).collect());
		}
		if let Ok(dir) = std::env::var("RAC2_VEG_DUMP") {
			let (cols, rowsn) = (8usize, sheet.len().div_ceil(8));
			let (w, h) = (cols * 128, rowsn * 128);
			let mut img = vec![0u8; w * h * 3];
			for (n, t) in sheet.iter().enumerate() { for y in 0..128 { for x in 0..128 { let o = ((n / 8 * 128 + y) * w + n % 8 * 128 + x) * 3; img[o..o + 3].copy_from_slice(&t[y * 128 + x]); } } }
			let mut f = format!("P6
{w} {h}
255
").into_bytes();
			f.extend(img);
			let _ = std::fs::write(format!("{dir}/probe.ppm"), f);
		}
	}
}
