//! [b59 O] `omni.raycast` for R&C2: a script's line test through retail's own segment test (`modcam_probe::RetailProbe`, the one the Modern
//! camera and the reticle use, undone bit for bit after every call). The pack hands `cast` to the host (`game_ext::set_cast`, `mods_omni::init`).
//! Retail's test finds nothing on a long segment, so a segment longer than `aim_point::CHUNK` is cast in pieces of that length (nearest hit wins).
//! A hit is the contact point; the normal answers (0, 0, 0): the result record's normal is not read for R&C2 [?]. The moby the test ignores is
//! the controlled character (`modcam_who`). Anything longer than `MAX_LEN` m is cut there (a script asking further sees "no hit" past it).

use crate::modcam_pose::{Probe, V3};
use crate::modcam_probe::{RetailProbe, SegCache, Wall};
use ee_oracle::cpu::Cpu;
use std::sync::Mutex;

pub const MAX_LEN: f32 = 400.0;
/// [b60 O] (review R8) Most casts one game field answers (R&C1 has no limit; a mod that casts in a loop would stall the field). More: "cannot test"
/// (None), which the loader hands the script as nil.
pub const MAX_PER_FIELD: u32 = 64;

/// Counts the casts of one field: (field, casts so far).
#[derive(Default)]
struct Budget(u64, u32);

impl Budget {
	/// Whether one more cast is allowed in `field`.
	fn take(&mut self, field: u64) -> bool {
		if self.0 != field {
			(self.0, self.1) = (field, 0);
		}
		self.1 += 1;
		self.1 <= MAX_PER_FIELD
	}
}

static BUDGET: Mutex<Budget> = Mutex::new(Budget(0, 0));

struct St {
	seg: SegCache,
	wall: Wall,
}

static ST: Mutex<Option<St>> = Mutex::new(None);

/// The pieces of a segment of length `len`: (start, end) distances along it.
pub fn pieces(len: f32) -> Vec<(f32, f32)> {
	let len = len.min(MAX_LEN);
	let mut v = Vec::new();
	let mut d = 0.0;
	while d < len {
		let e = (d + crate::aim_point::CHUNK).min(len);
		v.push((d, e));
		d = e;
	}
	v
}

/// The first contact of `p` along from -> to in pieces (None = no hit).
pub fn cast_pieces(p: &mut dyn Probe, from: V3, to: V3) -> Option<V3> {
	let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
	let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
	if !(len.is_finite() && len > 1e-6) {
		return None;
	}
	let at = |t: f32| [from[0] + d[0] / len * t, from[1] + d[1] / len * t, from[2] + d[2] / len * t];
	pieces(len).into_iter().find_map(|(a, b)| p.seg(at(a), at(b)))
}

/// The host's line test: Some(None) no hit, Some(Some(six floats)) a hit, None = cannot test now (no level, no segment test found).
pub fn cast(c: &mut Cpu, from: [f32; 3], to: [f32; 3]) -> Option<Option<[f32; 6]>> {
	if from.iter().chain(&to).any(|x| !x.is_finite()) {
		return None;
	}
	if !BUDGET.lock().unwrap_or_else(|e| e.into_inner()).take(rac_engine::omni::tick_no()) {
		return None;
	}
	let a = crate::aim_point::addrs(&c.mem.ram)?;
	let level = c.mem.rd32(ee_oracle::rc2::level_addr());
	let who = crate::modcam_who::find(&c.mem.ram, a.moby)?;
	let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
	let st = g.get_or_insert_with(|| St { seg: SegCache::default(), wall: Wall::default() });
	let seg = st.seg.get(&c.mem.ram, level)?;
	let mut wall = std::mem::take(&mut st.wall);
	let hit = RetailProbe::try_new(c, seg, &mut wall, a.moby).map(|p| p.ignoring(who.moby)).map(|mut probe| cast_pieces(&mut probe, from, to));
	st.wall = wall;
	Some(hit?.map(|h| [h[0], h[1], h[2], 0.0, 0.0, 0.0]))
}

#[cfg(test)]
mod tests {
	use super::*;

	struct Wall1(f32);
	impl Probe for Wall1 {
		fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
			((a[0] - self.0) * (b[0] - self.0) <= 0.0 && a[0] != b[0]).then(|| [self.0, a[1], a[2]])
		}
	}

	#[test]
	fn a_long_segment_is_cast_in_pieces_and_the_nearest_hit_wins() {
		assert_eq!(pieces(10.0), vec![(0.0, 10.0)]);
		let p = pieces(100.0);
		assert_eq!(p.len(), 3);
		assert_eq!(p[2].1, 100.0);
		assert_eq!(pieces(10_000.0).last().unwrap().1, MAX_LEN);
		assert_eq!(cast_pieces(&mut Wall1(75.0), [0.0; 3], [100.0, 0.0, 0.0]), Some([75.0, 0.0, 0.0]));
		assert_eq!(cast_pieces(&mut Wall1(150.0), [0.0; 3], [100.0, 0.0, 0.0]), None);
		assert_eq!(cast_pieces(&mut Wall1(1.0), [0.0; 3], [0.0; 3]), None, "a zero segment");
	}

	#[test]
	fn a_field_answers_at_most_the_cap_and_the_next_field_starts_again() {
		let mut b = Budget::default();
		assert!((0..MAX_PER_FIELD).all(|_| b.take(7)));
		assert!(!b.take(7) && !b.take(7), "over the cap: cannot test");
		assert!(b.take(8), "a new field starts at zero");
	}
}
