//! [PC] R&C2's snow and sand terrain textures (engine `Pack::ground`, viewer/groundfx): footprints and kicked-up puffs on them. By
//! texture identity (engine `viewer::metal_texture_hash` of the original decoded texture), picked by eye from the level contact sheets
//! of lane snow (near-LOD terrain textures with walkable area). One table for every level: an identity names the same image anywhere.
use rac_engine::ground_rows::{row, GroundKind::{Dirt, Sand, Snow}, GroundRow};

pub static ROWS: &[GroundRow] = &[
	// Barlow (level 4) sand
	row(0x4a6262076cd0a790, Sand),
	row(0x901279b441756616, Sand),
	row(0x14f060954a6ab621, Sand),
	row(0x522959f331bfdfcf, Sand),
	row(0x448240a2a0317cec, Sand),
	// USA disc (SCUS-97268): level 4 was re-quantised, so the biggest sand (0x4a6262076cd0a790, terrain slot 20) has this hash there (build 89 G; same slot + size,
	// the PAL disc never has it)
	row(0x1b1549bd1687b8f0, Sand),
	// Tabora (level 8) dunes
	row(0xca7617589e302b61, Sand),
	// Siberius (level 7) snow (the blue frost ice 0x8624c69b0e3332ce is left out)
	row(0x268e2e8adb1595c3, Snow),
	row(0x6be54d1b36951b5c, Snow),
	row(0x2ebf830edfbb19d5, Snow),
	row(0x6b56ec70a1e5414f, Snow),
	row(0xc9f2e598be2f792c, Snow),
	row(0xa4417628699466b1, Snow),
	// Grelbin (level 19) snow
	row(0x715b4aac22385d6b, Snow),
	row(0x7d7d45350ebcedb7, Snow),
	row(0x9a7c259ecac81ae2, Snow),
	row(0x194375709aa5ad62, Snow),
	row(0xc12363fc2d4e66a1, Snow),
	row(0xb10d01d0fbd4dfd8, Snow),
	row(0x6ac4a9ec8ac84df3, Snow),
	row(0xa71f3beeaa56db62, Snow),
	row(0xdadda8724875ba67, Snow),
	row(0x04e56f3b20763513, Snow),
	row(0x68b3bae51a431bc3, Snow),
	row(0x9da50a67ea9c89d0, Snow),
	row(0xe50bf4b210208dd8, Snow),
	row(0xe6f7993a0c7a3ae4, Snow),
	row(0xdbbe60f13231b80e, Snow),
	row(0x721d5898eb42b50e, Snow),
	// build 89 (R33): 11 more snow textures the first pass missed (area 5100..5700, rows 16..26 of the level 19 sheet); the blue ice 0x9d8a96c57174fbaa / 0x0348b10851867df6 and frost 0xedf087b9f299c136 stay out
	row(0xaff236070ae9df45, Snow),
	row(0x8f1d245db79a2dc2, Snow),
	row(0x8ba3068ce1a0fb35, Snow),
	row(0x09035c910988fd98, Snow),
	row(0x9eb119c6dba076eb, Snow),
	row(0x7e5bc5ed97ed7462, Snow),
	row(0x00954b0234b242d1, Snow),
	row(0x9b98f79b5a3f4de9, Snow),
	row(0x5b595567604efab9, Snow),
	row(0x95b40b9c6c5f1f4f, Snow),
	row(0x22a46a97807690ca, Snow),
	// Oozla (level 1) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x23f8ea39912889df, Dirt),
	row(0xfa3d70214d52ceb1, Dirt),
	row(0xb972e27753c635d1, Dirt),
	row(0xea12e0abfb8f54b7, Dirt),
	row(0x01974a505b41b5b9, Dirt),
	row(0xd103a4f047cc60af, Dirt),
	row(0x66983c7296e118a0, Dirt),
	row(0x5e29402aba870587, Dirt),
	row(0x67a3b088e22b5b59, Dirt),
	row(0x62430cdfce4f18c9, Dirt),
	row(0x6215a4678c3a86cc, Dirt),
	row(0x531e8b21f03554bf, Dirt),
	// Barlow (level 4) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x8092a3ece5efd63a, Dirt),
	row(0xcdcc9aa689c91686, Dirt),
	row(0x4d6968617c3d98db, Dirt),
	row(0xa06b998814a9bd2e, Dirt),
	row(0x06f025b139512fae, Dirt),
	row(0xe61fd18a1ecc4865, Dirt),
	row(0x7c070432da6051d2, Dirt),
	row(0x378e43fa5faa240d, Dirt),
	row(0x44fa9334b0cc34c7, Dirt),
	row(0x068c2991ed465712, Dirt),
	// Tabora (level 8) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x4d878c7e18c1fc2e, Dirt),
	row(0x627161463218d060, Dirt),
	// Todano (level 12) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x4bd61142445c5119, Dirt),
	row(0xc8aeb9b7f4a352bf, Dirt),
	row(0x86c6b3e15afacb0e, Dirt),
	row(0x935a943ba8af0715, Dirt),
	row(0x84f90e269fecd4ed, Dirt),
	// Snivelak (level 16) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0xbb5841d0cae2a494, Dirt),
	row(0x4131c9da68927c58, Dirt),
	row(0x7c10ab10c2c556f6, Dirt),
	row(0x1c79029750e26da0, Dirt),
	row(0x0b71ae1c37613a14, Dirt),
	row(0xc1de67f9e6ff573c, Dirt),
	row(0x7486981eee18bb5b, Dirt),
	// Damosel (level 18) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x2c67ff4c48d2b600, Dirt),
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_texture_is_listed_once() {
		let mut t: Vec<u64> = ROWS.iter().map(|r| r.tex).collect();
		t.sort_unstable();
		t.dedup();
		assert_eq!(t.len(), ROWS.len());
		assert!(ROWS.iter().any(|r| r.kind == Snow) && ROWS.iter().any(|r| r.kind == Sand) && ROWS.iter().any(|r| r.kind == Dirt));
	}

	#[test]
	fn dirt_rows_answer_dirt() {
		// [b103] R56: Oozla mud and Barlow's dirt (PAL and its USA twin) are Dirt; a Barlow sand row stays Sand.
		use rac_engine::ground_rows::{kind_of, GroundKind};
		for t in [0x23f8ea39912889df, 0x7c070432da6051d2, 0x378e43fa5faa240d, 0x44fa9334b0cc34c7, 0x068c2991ed465712] {
			assert_eq!(kind_of(ROWS, t), Some(GroundKind::Dirt), "{t:#x}");
		}
		assert_eq!(kind_of(ROWS, 0x4a6262076cd0a790), Some(GroundKind::Sand));
	}

	/// [b132 PFD] Per unlisted texture, the area (m2) of its up faces whose centre lies 0..0.10 m above a listed face (`listed(tex)`):
	/// overlays the PS2 draws over listed ground (Snivelak's path decal t12 over the mud t0), which the crater surface does not see.
	fn overlays(terrain: &[rac_formats::mesh::Mesh], listed: impl Fn(u32) -> bool) -> Vec<(u32, f64)> {
		let up = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
			let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
			let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
			let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
			(n[2].abs() > 0.7 * len).then_some(len as f64 / 2.0)
		};
		let cell = |x: f32, y: f32| ((x / 2.0).floor() as i32, (y / 2.0).floor() as i32);
		let mut grid: std::collections::HashMap<(i32, i32), Vec<[[f32; 3]; 3]>> = Default::default();
		let mut others: Vec<(u32, [[f32; 3]; 3], f64)> = Vec::new();
		for m in terrain {
			for &(key, f) in &m.faces {
				let [Some(a), Some(b), Some(c)] = f.map(|i| m.positions.get(i as usize).copied()) else { continue };
				let Some(area) = up(a, b, c) else { continue };
				if listed(key & 0xff) {
					let (lo, hi) = (cell(a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1])), cell(a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])));
					if (hi.0 - lo.0) * (hi.1 - lo.1) > 400 {
						continue;
					}
					for x in lo.0..=hi.0 {
						for y in lo.1..=hi.1 {
							grid.entry((x, y)).or_default().push([a, b, c]);
						}
					}
				} else {
					others.push((key & 0xff, [a, b, c], area));
				}
			}
		}
		let mut out: std::collections::BTreeMap<u32, f64> = Default::default();
		for (t, [a, b, c], area) in others {
			let q: [f32; 3] = std::array::from_fn(|j| (a[j] + b[j] + c[j]) / 3.0);
			let over = grid.get(&cell(q[0], q[1])).is_some_and(|v| {
				v.iter().any(|[a, b, c]| {
					let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
					if det.abs() < 1e-9 {
						return false;
					}
					let l0 = ((b[1] - c[1]) * (q[0] - c[0]) + (c[0] - b[0]) * (q[1] - c[1])) / det;
					let l1 = ((c[1] - a[1]) * (q[0] - c[0]) + (a[0] - c[0]) * (q[1] - c[1])) / det;
					let z = l0 * a[2] + l1 * b[2] + (1.0 - l0 - l1) * c[2];
					l0 >= 0.0 && l1 >= 0.0 && l0 + l1 <= 1.0 && q[2] - z >= 0.0 && q[2] - z <= 0.10
				})
			});
			if over {
				*out.entry(t).or_default() += area;
			}
		}
		out.into_iter().collect()
	}

	/// [b131 PFC] Census (RAC2_GROUND_CENSUS=<dir>, `cargo test ground_census -- --nocapture`): per level of the disc, every core-terrain
	/// texture with its identity, its up-facing area (m2), its mean colour and the kind this table gives it, to `<dir>/levelN.tsv`
	/// and a contact sheet `<dir>/levelN.ppm` (8 tiles per row, the largest unlisted ground-like areas). Asserts nothing.
	#[test]
	fn ground_census() {
		let Ok(dir) = std::env::var("RAC2_GROUND_CENSUS") else { return };
		let p = std::env::var("RAC2_ISO").unwrap_or_else(|_| "./Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso".into());
		for id in 0..27usize {
			let Ok(l) = rac_formats::rc2::level::load_level(&p, id) else { continue };
			let (Ok(terrain), Ok(textures)) = (rac_formats::rc2::level::terrain_meshes(&l), l.all_textures()) else { continue };
			let mut area: std::collections::BTreeMap<u32, (f64, f64)> = Default::default();
			// [b132 PFD] RAC2_GROUND_NEAR=L:x,y,z;..: per texture the up-facing face centre nearest that point (where to look for it).
			let near: Option<[f32; 3]> = std::env::var("RAC2_GROUND_NEAR").ok().and_then(|v| {
				v.split(';').find_map(|e| {
					let (l, p) = e.split_once(':')?;
					let q: Vec<f32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
					(l.trim().parse::<usize>().ok()? == id && q.len() == 3).then(|| [q[0], q[1], q[2]])
				})
			});
			let mut best: std::collections::BTreeMap<u32, (f32, [f32; 3])> = Default::default();
			let mut over: Vec<(u32, f32)> = Vec::new();
			for m in &terrain {
				for &(key, f) in &m.faces {
					let [Some(a), Some(b), Some(c)] = f.map(|i| m.positions.get(i as usize).copied()) else { continue };
					let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
					let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
					let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() as f64;
					let e = area.entry(key & 0xff).or_default();
					e.0 += len / 2.0;
					if (n[2].abs() as f64) > 0.7 * len {
						e.1 += len / 2.0;
						if let Some(q) = near {
							// Every face over / under the point (xy inside the triangle): its texture and height there (layered ground).
							let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
							if det.abs() > 1e-9 {
								let l0 = ((b[1] - c[1]) * (q[0] - c[0]) + (c[0] - b[0]) * (q[1] - c[1])) / det;
								let l1 = ((c[1] - a[1]) * (q[0] - c[0]) + (a[0] - c[0]) * (q[1] - c[1])) / det;
								if l0 >= 0.0 && l1 >= 0.0 && l0 + l1 <= 1.0 {
									over.push((key & 0xff, l0 * a[2] + l1 * b[2] + (1.0 - l0 - l1) * c[2]));
								}
							}
							let c: [f32; 3] = std::array::from_fn(|j| (a[j] + b[j] + c[j]) / 3.0);
							let d = (0..3).map(|j| (c[j] - q[j]) * (c[j] - q[j])).sum::<f32>().sqrt();
							let e = best.entry(key & 0xff).or_insert((f32::INFINITY, c));
							if d < e.0 {
								*e = (d, c);
							}
						}
					}
				}
			}
			let mut rows: Vec<(u32, f64, f64, u64, [f32; 3], Option<rac_engine::ground_rows::GroundKind>, usize)> = Vec::new();
			for (t, (all, up)) in &area {
				let Some(tx) = textures.get(t).filter(|x| !x.rgba.is_empty()) else { continue };
				let h = rac_engine::viewer::metal_texture_hash(tx);
				let n = tx.rgba.len() as f32;
				let m = std::array::from_fn(|j| tx.rgba.iter().map(|q| q[j] as f32).sum::<f32>() / n);
				rows.push((*t, *all, *up, h, m, rac_engine::ground_rows::kind_of(ROWS, h), tx.w));
			}
			rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
			let mut tsv = String::from("tex	area_all	area_up	hash	r	g	b	kind	w
");
			for r in &rows {
				tsv += &format!("{}	{:.0}	{:.0}	{:#018x}	{:.0}	{:.0}	{:.0}	{:?}	{}
", r.0, r.1, r.2, r.3, r.4[0], r.4[1], r.4[2], r.5, r.6);
			}
			let _ = std::fs::write(format!("{dir}/level{id}.tsv"), tsv);
			// [b132 PFD] Overlays: unlisted up faces lying 0..0.10 m over a listed face (a decal / path drawn on the ground).
			let mut ov = String::new();
			for (t, a) in overlays(&terrain, |t| rows.iter().find(|r| r.0 == t).and_then(|r| r.5).is_some()) {
				let r = rows.iter().find(|r| r.0 == t);
				ov += &format!("{id}	{t}	{:#018x}	{a:.0}
", r.map_or(0, |r| r.3));
			}
			let _ = std::fs::write(format!("{dir}/overlay{id}.tsv"), ov);
			if near.is_some() {
				let mut t = String::from("tex	hash	kind	dist	x	y	z
");
				for r in &rows {
					if let Some((d, c)) = best.get(&r.0) {
						t += &format!("{}	{:#018x}	{:?}	{:.1}	{:.1}	{:.1}	{:.1}
", r.0, r.3, r.5, d, c[0], c[1], c[2]);
					}
				}
				for (k, z) in &over {
					t += &format!("over	{k}	z	{z:.2}
");
				}
				let _ = std::fs::write(format!("{dir}/near{id}.tsv"), t);
			}
			let shown: Vec<_> = rows.iter().filter(|r| r.2 > 20.0).take(64).collect();
			let (w, h) = (8 * 128, shown.len().div_ceil(8).max(1) * 128);
			let mut img = vec![0u8; w * h * 3];
			for (n, r) in shown.iter().enumerate() {
				let t = &textures[&r.0];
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
			println!("LEVEL {id}: {} textures, {} on the sheet", rows.len(), shown.len());
		}
	}
}
