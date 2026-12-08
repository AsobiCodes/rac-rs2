//! [PC] Sand-crater collision of R&C2 (build 88 D4f): the game glue of `rac_formats::coll_drive`. Once per field, before the game's
//! field: the craters the sources made (`ground_src::take_new`, always drained), the switch (`ground_tune` "cratercoll" under the
//! main snow row), the level key (the level word through `disc_usa`), the res address (the word that holds the collision tree:
//! the segment test's `lui $t7 / addiu $t7` pair, found by code with `modcam_probe::SegCache`, so PAL and USA alike; the PAL
//! values per level are column res_addr of `rac2\collision_offsets.tsv`) and the hero's position. The driver rewrites the tree in
//! RAM (a fixed `coll_ram::DELAY` fields after a crater, the cells built on a worker); the picture shows the collided craters
//! (`set_live`) or, when the collision did not take one, the sources' own list (`clear_live`, `coll_drive::Picture`).
//! Off (`RAC_CRATERCOLL=0`, the Game row, snow Off or craters Off): no RAM written; a table a savestate carried is restored.

use crate::{disc_usa, ground_src, modcam_probe::SegCache, modcam_who};
use rac_engine::ground_crater::{self, Crater};
use rac_engine::{ground_tune, snow_option};
use rac_formats::coll_drive::{Driver, Facts, Picture, Show};
use rac_formats::coll_ram::{self as cr, Dent};
use std::sync::Mutex;

#[derive(Default)]
struct St {
	drv: Driver,
	seg: SegCache,
	pic: Picture,
}

static ST: Mutex<Option<St>> = Mutex::new(None);

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	rac_formats::bytes::u32_at(ram, (a & 0x01ff_ffff) as usize).ok()
}

/// The ground offset of `ds` at (x, y): the engine's crater profile (no allocation: the worker calls it per cell vertex).
pub fn profile(ds: &[Dent], x: f32, y: f32) -> f32 {
	let mut c = [Crater { at: [0.0; 3], r: 0.0, d: 0.0 }; cr::MAX];
	for (o, d) in c.iter_mut().zip(ds) {
		*o = Crater { at: d.at, r: d.r, d: d.d };
	}
	ground_crater::dz(&c[..ds.len().min(cr::MAX)], x, y)
}

/// The res address while its word holds a tree (or our region): None = not yet (new craters wait in the driver). Every field of
/// default play: `tree_reads` (the same answer as a whole `tree_hash`, without its copy and hash; review 90 m3).
fn res_of(st: &mut St, ram: &[u8], key: u32) -> Option<u32> {
	let res = st.seg.get(ram, key)?.res;
	let tree = rd32(ram, res)?;
	(tree == cr::REGION || cr::tree_reads(ram, tree)).then_some(res)
}

/// One game field (host\game.rs, right before `m.frame()`).
pub fn field(ram: &mut [u8], field: u32) {
	let new: Vec<Dent> = ground_src::take_new().into_iter().map(|c| Dent { at: c.at, r: c.r, d: c.d }).collect();
	let tune = ground_tune::get();
	let active = tune.crater_coll_active(snow_option::level());
	let Ok(mut g) = ST.lock() else { return };
	let st = g.get_or_insert_with(St::default);
	let key = disc_usa::level_key(rd32(ram, disc_usa::va(disc_usa::LEVEL_PAL)).unwrap_or(u32::MAX));
	let res = if active { res_of(st, ram, key) } else { None };
	let hero = rd32(ram, disc_usa::va(modcam_who::HERO_MOBY)).and_then(|p| modcam_who::at(ram, p)).map(|w| w.pos);
	let fields_per_s = 1.0 / rac_engine::field::field_dt().max(1e-3);
	let k = Facts { active, key, res, hero, fields_per_s, settle_s: tune.crater_settle_s as f32 };
	let mut out = st.drv.field(ram, &k, new, profile);
	match st.pic.show(key, &mut out) {
		Show::Same => {}
		Show::Clear => ground_src::clear_live(),
		Show::Set(l) => ground_src::set_live(&l.iter().map(|d| Crater { at: d.at, r: d.r, d: d.d }).collect::<Vec<_>>()),
	}
	for l in &out.lines {
		eprintln!("rac2 crater coll: field {field}: {l}");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The engine's profile as `rac_formats::coll_dent_tests` PINNED it (the collision cells and the picture must agree).
	const PIN: [(f32, f32); 6] = [(0.0, -0.624), (0.6, -0.23293073), (1.1, 0.042820144), (2.3, 0.025853323), (3.0, -0.416), (3.38, -0.1713544)];

	#[test]
	fn crater_coll_engine_profile_pinned() {
		let cs = [Crater { at: [0.0; 3], r: 1.2, d: 0.624 }, Crater { at: [3.0, 0.0, 0.0], r: 0.8, d: 0.416 }];
		let ds: Vec<Dent> = cs.iter().map(|c| Dent { at: c.at, r: c.r, d: c.d }).collect();
		for (x, want) in PIN {
			let e = ground_crater::dz(&cs, x, 0.0);
			assert!((e - want).abs() <= 2e-5, "engine dz({x}) = {e}, pinned {want}");
			let p = profile(&ds, x, 0.0);
			assert!((p - want).abs() <= 2e-5, "pack profile({x}) = {p}, pinned {want}");
		}
		assert_eq!(profile(&[], 0.0, 0.0), 0.0);
	}

	/// Review 90 m3 on real RAM (Barlow, fg1/0188, res 0x1bfb80): `res_of`'s per-field "a tree is in the res word" answers as the
	/// whole `tree_hash` of build 90; mean us of each over 64 calls (printed; `--nocapture`).
	#[test]
	fn crater_coll_res_check_cost() {
		let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
		let ram = ["../../../../rac2", "../../../rac2"].iter().find_map(|o| std::fs::read(base.join(o).join("states/fg1/0188/eeMemory.bin")).ok());
		let Some(ram) = ram.filter(|r| r.len() >= 0x200_0000) else {
			eprintln!("skipped: savestate rac2/states/fg1/0188 not found");
			return;
		};
		let tree = rd32(&ram, 0x1b_fb80).expect("tree");
		let time = |f: &dyn Fn() -> bool| {
			let t0 = std::time::Instant::now();
			let all = (0..64).all(|_| std::hint::black_box(f()));
			(all, t0.elapsed().as_secs_f64() * 1e6 / 64.0)
		};
		let (old, old_us) = time(&|| cr::tree_hash(&ram, tree).is_some());
		let (new, new_us) = time(&|| cr::tree_reads(&ram, tree));
		eprintln!("RES CHECK Barlow tree {tree:#x}: tree_hash {old_us:.1} us -> tree_reads {new_us:.2} us per field");
		assert!(old && new);
		for a in [0, 0x100_0000, tree + 2, 0x1ff_fffe, 0x200_0000] {
			assert_eq!(cr::tree_reads(&ram, a), cr::tree_hash(&ram, a).is_some(), "{a:#x}");
		}
	}

	/// The Barlow crater of the D4f proof (fg1/0188, r 2 at the hero, res 0x1bfb80) built offline: every rebuilt cell keeps the
	/// game's face limit (R&C2 reads the face count's low byte too: `lbu $t6, 0($s7)` at 0x2ff8e0 / 0x300810 / 0x301508 on Barlow).
	#[test]
	fn crater_coll_barlow_cells_fit() {
		use rac_formats::{coll_cells as cc, coll_dent as cd, coll_job as cj};
		let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
		let ram = ["../../../../rac2", "../../../rac2"].iter().find_map(|o| std::fs::read(base.join(o).join("states/fg1/0188/eeMemory.bin")).ok());
		let Some(ram) = ram.filter(|r| r.len() >= 0x200_0000) else {
			eprintln!("skipped: savestate rac2/states/fg1/0188 not found");
			return;
		};
		let tree = rd32(&ram, 0x1b_fb80).expect("tree") as usize;
		let len = cj::tree_len(&ram[tree..]).expect("tree len");
		let (x, y) = (271.2, 322.95);
		eprintln!("ground before: {:?}", cd::probe_down(&ram, 0, tree as u32, x, y, 53.0, 50.0));
		let e = cr::Entry { at: [x, y, 52.05], r: 2.0, full: 0.4, age: 0, applied: 0.4, kind: 0 };
		let out = cj::build_list(&ram[tree..tree + len], tree as u32, vec![e], 1, profile);
		eprintln!("cells {} dropped {} err {:?} region {}", out.cells, out.dropped, out.err, out.region.len());
		let mut m = ram.clone();
		cr::install(&mut m, tree as u32, &out.region);
		for (i, w) in cc::read_index(&m[cr::REGION as usize..]).expect("index") {
			let a = cr::REGION as usize + (w >> 8) as usize;
			if a < cr::END as usize {
				let c = cc::Cell::decode(&m[a..]).expect("cell");
				eprintln!("cell {i:?}: vc {} fc {} qc {} qwc {}", c.verts.len(), c.faces.len(), c.quads(), c.qwc());
				assert!(c.faces.len() <= cc::MAX_FACES && c.qwc() == (w & 0xff) as usize, "{i:?}");
			}
		}
		assert_eq!((out.cells > 0, out.dropped), (true, 0));
		let z = cd::probe_down(&m, 0, cr::REGION, x, y, 53.0, 50.0).map(|p| p.0);
		eprintln!("bowl floor under the hero: {z:?}");
		assert!(z.is_some_and(|z| (z - 51.65).abs() < 0.05), "{z:?}");
	}
}
