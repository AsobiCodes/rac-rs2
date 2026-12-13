//! [PC] perf (b124 R, Tabora > 100 fps): the CPU skinning of the drawn mobies' poses (`props.rs` `Classes::frame`), R&C1's
//! `fx_skin.rs` for R&C2. A render-thread profile of Tabora 0342 at 1440p (b124\fps\prof\tabora_syms.txt) put 40 % of the redraw
//! in `anim::skin`, one moby after the other. Skinning is a pure function of the class and the joint matrices (`anim::skin_all`),
//! so a slot whose class (the same `Arc`, held here so its address is never another class's) and matrices are, bit for bit, last
//! redraw's keeps last redraw's pose, and the others are skinned on the frame worker pool. The poses are the same values as the
//! serial path's: only where they are made changes.
use rac_engine::viewer::Posed;
use rac_formats::mobies::MobyClass;
use std::collections::HashMap;
use std::sync::Arc;

/// One slot's last skinning: what it was made from, and the pose.
struct Kept {
	class: Arc<MobyClass>,
	mats: Arc<Vec<[f32; 12]>>,
	posed: Arc<Posed>,
}

/// The last redraw's skinnings by prop slot.
#[derive(Default)]
pub struct PoseSkins {
	kept: HashMap<usize, Kept>,
}

/// One slot to pose this redraw: (slot, class, joint matrices).
pub type Job = (usize, Arc<MobyClass>, Arc<Vec<[f32; 12]>>);

/// The matrices as bytes: equal bit for bit (a `-0.0` or a NaN payload is not the same pose input).
fn same_mats(a: &[[f32; 12]], b: &[[f32; 12]]) -> bool {
	a.len() == b.len() && bytemuck::cast_slice::<_, u8>(a) == bytemuck::cast_slice::<_, u8>(b)
}

/// The pose of one job: the LOD vertices, then the metal-packet vertices (`anim::skin_all` = `skin` + `skin_metal`).
fn skin(c: &MobyClass, mats: &[[f32; 12]]) -> Posed {
	rac_formats::anim::skin_all(c, mats)
}

/// Below this many fresh poses the pool's hand-over costs more than it saves (R&C1's rule).
const PAR_MIN: usize = 3;

impl PoseSkins {
	/// Poses `jobs` into `out` (slot -> pose): a job equal to last redraw's takes its pose again, the others are skinned on the
	/// worker pool. Slots not in `jobs` are forgotten (their classes released).
	pub fn skin(&mut self, jobs: Vec<Job>, out: &mut HashMap<usize, Arc<Posed>>) {
		use rayon::prelude::*;
		let mut old = std::mem::take(&mut self.kept);
		let mut kept = HashMap::with_capacity(jobs.len());
		let mut fresh = Vec::new();
		for (si, class, mats) in jobs {
			match old.remove(&si) {
				Some(k) if Arc::ptr_eq(&k.class, &class) && (Arc::ptr_eq(&k.mats, &mats) || same_mats(&k.mats, &mats)) => {
					out.insert(si, k.posed.clone());
					kept.insert(si, k);
				}
				_ => fresh.push((si, class, mats)),
			}
		}
		let make = |(si, class, mats): Job| {
			let posed = Arc::new(skin(&class, &mats));
			(si, Kept { class, mats, posed })
		};
		let done: Vec<(usize, Kept)> = if fresh.len() < PAR_MIN { fresh.into_iter().map(make).collect() } else { fresh.into_par_iter().map(make).collect() };
		for (si, k) in done {
			out.insert(si, k.posed.clone());
			kept.insert(si, k);
		}
		self.kept = kept;
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_formats::mesh::Mesh;
	use rac_formats::mobies::Skin;

	/// A class of `n` vertices, each on joint `i % 2` with full weight (the last on two joints), no metal packets.
	fn class(n: usize) -> Arc<MobyClass> {
		let mut mesh = Mesh::new("t".into());
		mesh.positions = (0..n).map(|i| [i as f32, 1.0, -2.0]).collect();
		let mut skin: Vec<Skin> = (0..n).map(|i| Skin { joints: [(i % 2) as u8, 0, 0], weights: [1.0, 0.0, 0.0] }).collect();
		skin[n - 1] = Skin { joints: [0, 1, 0], weights: [0.25, 0.75, 0.0] };
		Arc::new(MobyClass { mesh, scale: 1.0, skin, normals: vec![[0.0, 0.6, 0.8]; n], flat: Vec::new(), bsphere: [0.0; 4], colour_start: 0, joints: 2, tint_start: 0, tint_end: 0, glow: 0, collision: None, metal: Vec::new(), kind: 0, shadow_prims: Vec::new() })
	}

	fn mats(k: f32) -> Arc<Vec<[f32; 12]>> {
		Arc::new(vec![[1.0, 0.0, 0.0, k, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, k, 0.0, 0.0, 1.0, 0.5]])
	}

	#[test]
	fn the_poses_equal_the_serial_skinning() {
		let mut s = PoseSkins::default();
		let jobs: Vec<Job> = (0..9).map(|i| (i * 3, class(5 + i), mats(i as f32 * 0.25))).collect();
		let want: HashMap<usize, Posed> = jobs.iter().map(|(si, c, m)| (*si, rac_formats::anim::skin_all(c, m))).collect();
		let mut out = HashMap::new();
		s.skin(jobs.clone(), &mut out);
		assert_eq!(out.len(), want.len());
		for (si, p) in &want {
			assert_eq!(&*out[si], p, "slot {si}");
		}
		// The same jobs again (new Arcs, same bits): every pose is the kept one, the values the same.
		let again: Vec<Job> = jobs.iter().map(|(si, c, m)| (*si, c.clone(), Arc::new((**m).clone()))).collect();
		let mut out2 = HashMap::new();
		s.skin(again, &mut out2);
		for (si, p) in &out {
			assert!(Arc::ptr_eq(p, &out2[si]), "slot {si} kept");
		}
	}

	#[test]
	fn a_changed_input_is_skinned_again() {
		let mut s = PoseSkins::default();
		let c = class(4);
		let mut out = HashMap::new();
		s.skin(vec![(1, c.clone(), mats(1.0))], &mut out);
		let first = out[&1].clone();
		// Other matrices.
		let mut out2 = HashMap::new();
		s.skin(vec![(1, c.clone(), mats(2.0))], &mut out2);
		assert!(!Arc::ptr_eq(&first, &out2[&1]));
		assert_eq!(*out2[&1], rac_formats::anim::skin_all(&c, &mats(2.0)));
		// The same values in another class (a re-decoded class is a new Arc).
		let c2 = Arc::new((*c).clone());
		let mut out3 = HashMap::new();
		s.skin(vec![(1, c2, mats(2.0))], &mut out3);
		assert!(!Arc::ptr_eq(&out2[&1], &out3[&1]));
		// -0.0 is another bit pattern.
		let mut z = (*mats(0.0)).clone();
		let mut out4 = HashMap::new();
		s.skin(vec![(2, c.clone(), Arc::new(z.clone()))], &mut out4);
		z[0][3] = -0.0;
		let mut out5 = HashMap::new();
		s.skin(vec![(2, c.clone(), Arc::new(z))], &mut out5);
		assert!(!Arc::ptr_eq(&out4[&2], &out5[&2]));
		assert!(!out5.contains_key(&1) && s.kept.len() == 1, "slots not in the jobs are forgotten");
	}

	#[test]
	fn mats_compare_bit_for_bit() {
		let nan = [[f32::NAN; 12]];
		assert!(same_mats(&nan, &nan));
		assert!(!same_mats(&[[0.5; 12]], &[[0.5; 12], [0.5; 12]]));
	}
}
