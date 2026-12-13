//! [PC] b133 WB: R&C2's gun / beam weapon effects for the engine kit (looks: engine viewer/wfx/look_energy.rs). This file joins the rows
//! of wfx_pulse / wfx_plasma / wfx_tesla / wfx_blitz / wfx_sheep (`rows`, named once in wfx_rows.rs), is the game-thread source of
//! their points (`points`, called by wfx_meteor.rs `note` after its own gather, so every point of a field still goes out in ONE push),
//! and holds their shared helpers (held weapon, spawned shot records, pool slot ages, jagged arc chains).
//! Facts [C unless marked, wfx\INVENTORY_RC2.md (b126 B1a runs)]: held classes Pulse Rifle 0x5cb / Vaporizer 0xc04, Plasma Coil 0xc4a /
//! Plasma Storm 0x5ca, Tesla Claw 0xb1, Blitz Gun 0x5d1 / Blitz Cannon 0xaf1, Sheepinator 0xa5d; the held weapon is a moby of the
//! scene list (as the Lava Gun's 0x5c9, ground_src.rs `lava_streams`). Point tags 0x50..0x5f.
use crate::fx_pool::Slot;
use crate::scene::Moby;
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy;
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const T_PULSE_BEAM: u8 = 0x50;
pub const T_PULSE_HIT: u8 = 0x51;
pub const T_PLASMA_ORB: u8 = 0x52;
pub const T_PLASMA_ARC: u8 = 0x53;
pub const T_TESLA_ARC: u8 = 0x54;
pub const T_TESLA_HIT: u8 = 0x55;
pub const T_STRAND: u8 = 0x56;
pub const T_BRANCH: u8 = 0x57;

pub fn arc_tint(t: look_energy::EnergyTint) -> rac_engine::viewer::wfx::look_arc::ArcTint {
	rac_engine::viewer::wfx::look_arc::ArcTint { core: t.core, glow: t.glow, spark: t.spark }
}

/// The energy sparkle type the Plasma Coil's path, the Tesla Claw's target, the Blitz Cannon's hit and the Pulse Rifle's hit share
/// (type 53, texture 0x32; colours 333 / 227 / 113 / 070 / 777 x 32).
pub const SPARKLE: u8 = 53;
pub const SPARKLE_TEX: u8 = 0x32;

pub fn knob(name: &str, v: f32) -> f32 {
	rac_engine::devtune::f32(name, v)
}

/// Every gun row (built once). The per-weapon rows come first; the shared sparkle crackle last (first match wins).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v: Vec<WfxRow> = Vec::new();
		v.extend_from_slice(crate::wfx_pulse::rows());
		v.extend_from_slice(crate::wfx_plasma::rows());
		v.extend_from_slice(crate::wfx_tesla::rows());
		for (tag, name) in [(T_STRAND, "electric strand"), (T_BRANCH, "electric branch")] {
			let look = rac_engine::viewer::wfx::look_arc::strand("strand", name, tag == T_STRAND);
			v.push(WfxRow { src: Src::Point(tag), look, hide: false });
		}
		v.extend_from_slice(crate::wfx_blitz::rows());
		v.extend_from_slice(crate::wfx_sheep::rows());
		if knob("wfx_crackle_on", 1.0) != 0.0 {
			v.push(WfxRow { src: Src::Sprite { ty: SPARKLE, tex: Some(SPARKLE_TEX), hue: Hue::Any }, look: look_energy::crackle("wfx_crackle", "energy sparkle crackle"), hide: false });
		}
		v
	})
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	ram.get(a as usize..a as usize + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub fn class_of(ram: &[u8], addr: u32) -> u16 {
	let a = (addr & 0x01ff_ffff) as usize + 0xaa;
	ram.get(a..a + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

fn finite(p: &[f32; 3]) -> bool {
	p.iter().all(|x| x.is_finite() && x.abs() < 1.0e6)
}

/// The place of the first scene moby of `classes` (the held weapon).
pub fn held(ram: &[u8], mobies: &[Moby], classes: &[u16]) -> Option<[f32; 3]> {
	mobies.iter().find(|m| finite(&m.pos) && classes.contains(&class_of(ram, m.addr))).map(|m| m.pos)
}

/// The live records of `classes`: the scene list and the moby table's spawned records (shots with zero basis rows are not in the
/// scene list; the walk is wfx_lancer.rs `points`'), each once: (record, place).
pub fn shots(ram: &[u8], mobies: &[Moby], classes: &[u16]) -> Vec<(u32, [f32; 3])> {
	let mut out: Vec<(u32, [f32; 3])> = mobies.iter().filter(|m| finite(&m.pos) && classes.contains(&class_of(ram, m.addr))).map(|m| (m.addr & 0x01ff_ffff, m.pos)).collect();
	let walk = crate::omni_dyn::pool_cells(ram).and_then(|c| Some((rd32(ram, c + 4)? & 0x01ff_ffff, rd32(ram, c + 8)? & 0x01ff_ffff)));
	if let Some((mut a, end)) = walk.filter(|(a, e)| e >= a && e - a <= 0x20_0000) {
		while a < end {
			let slot = ram.get(a as usize + 0x20).copied().unwrap_or(0xff);
			if slot == 0xff {
				break;
			}
			if slot < 0xfd && classes.contains(&class_of(ram, a)) && !out.iter().any(|o| o.0 == a) {
				let p = [rd32(ram, a + 0x10), rd32(ram, a + 0x14), rd32(ram, a + 0x18)];
				if let [Some(x), Some(y), Some(z)] = p {
					let pos = [f32::from_bits(x), f32::from_bits(y), f32::from_bits(z)];
					if finite(&pos) {
						out.push((a, pos));
					}
				}
			}
			a += crate::addrs::MOBY_SIZE;
		}
	}
	out
}

/// The field each live pool slot was first seen (slot index -> (field, type, texture)); a slot reused by another type starts again.
#[derive(Default)]
pub struct Ages {
	first: HashMap<u16, (u64, u8, u8)>,
}

impl Ages {
	pub fn update(&mut self, field: u64, slots: &[Slot]) {
		let mut next = HashMap::with_capacity(slots.len());
		for s in slots {
			let born = match self.first.get(&s.index) {
				Some(&(f, ty, tex)) if ty == s.ty && tex == s.tex && f <= field => f,
				_ => field,
			};
			next.insert(s.index, (born, s.ty, s.tex));
		}
		self.first = next;
	}

	/// The field slot `s` was first seen (`field` when unknown).
	pub fn born(&self, s: &Slot, field: u64) -> u64 {
		self.first.get(&s.index).map_or(field, |e| e.0)
	}
}

/// 0..1 from a seed and an index (the kit's hash idea, here for the pack's arcs).
pub fn hash01(seed: u32, i: u32) -> f32 {
	let mut x = seed.wrapping_mul(0x9e37_79b9) ^ i.wrapping_mul(0x85eb_ca6b).rotate_left(13);
	x ^= x >> 16;
	x = x.wrapping_mul(0x7feb_352d);
	x ^= x >> 15;
	x = x.wrapping_mul(0x846c_a68b);
	x ^= x >> 16;
	(x >> 8) as f32 / (1u32 << 24) as f32
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
	[a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(a: [f32; 3]) -> f32 {
	(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// A jagged chain from `a` to `b` in `n` segments: the middle points pushed sideways (any direction) by up to `jit` x the length,
/// the ends fixed. Seeded: the pack re-seeds it every field, so the arc crackles.
pub fn chain(a: [f32; 3], b: [f32; 3], n: usize, jit: f32, seed: u32) -> Vec<([f32; 3], [f32; 3])> {
	let n = n.max(1);
	let l = len(sub(b, a));
	let mut pts = Vec::with_capacity(n + 1);
	for i in 0..=n {
		let t = i as f32 / n as f32;
		let mut p: [f32; 3] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
		if i > 0 && i < n {
			let env = (std::f32::consts::PI * t).sin();
			for k in 0..3 {
				p[k] += (hash01(seed, 3 * i as u32 + k as u32) * 2.0 - 1.0) * jit * l * env;
			}
		}
		pts.push(p);
	}
	pts.windows(2).map(|w| (w[0], w[1])).collect()
}

/// A unit direction from a seed (for arcs round a ball).
pub fn dir(seed: u32, i: u32) -> [f32; 3] {
	let z = hash01(seed, 2 * i) * 2.0 - 1.0;
	let phi = hash01(seed, 2 * i + 1) * std::f32::consts::TAU;
	let r = (1.0 - z * z).max(0.0).sqrt();
	[r * phi.cos(), r * phi.sin(), z]
}

/// The centroid of `pts` (None when empty).
pub fn centroid(pts: impl Iterator<Item = [f32; 3]>) -> Option<[f32; 3]> {
	let (mut s, mut n) = ([0.0f32; 3], 0usize);
	for p in pts {
		for k in 0..3 {
			s[k] += p[k];
		}
		n += 1;
	}
	(n > 0).then(|| s.map(|v| v / n as f32))
}

pub fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
	len(sub(a, b))
}

/// [b135 W2] The field a sparkle gun was last seen (0 = never); cleared by `reset`.
static SPARK_LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

static AGES: Mutex<Option<Ages>> = Mutex::new(None);

/// [b134 F2] A swapped world (wfx_meteor.rs `note`): the old level's slot ages are forgotten.
pub fn reset() {
	*AGES.lock().unwrap_or_else(|e| e.into_inner()) = None;
	SPARK_LAST.store(0, std::sync::atomic::Ordering::Relaxed); // [b135 W2] the crackle gate closes with the old world
}

/// Game thread, once a field (wfx_meteor.rs `note`, after fx_pool.rs `note` of the same field): the gun points of this field.
/// [b134 EN] Held weapons whose shots make the shared energy sparkle (Pulse Rifle / Vaporizer, Plasma Storm / Coil, Tesla Claw, Blitz Gun / Cannon).
const SPARK_GUNS: [u16; 7] = [0x5cb, 0xc04, 0xc4a, 0x5ca, 0xb1, 0x5d1, 0xaf1];
/// Fields the sparkle crackle stays open after the last such gun was seen held (the shot outlives a weapon switch).
const SPARK_HOLD: u64 = 90;

/// The crackle row catches the sparkle (type 53, texture 0x32) of any user, so it is open only while a gun that makes it is held / was
/// held lately, or a young blue Blitz flash is in the pool (the Blitz Cannon's impact outlives its weapon). [I, default of the other game: no gate]
fn sparkle_gate(field: u64, ram: &[u8], mobies: &[Moby], slots: &[Slot]) {
	use std::sync::atomic::Ordering::Relaxed;
	let blitz = slots.iter().any(|s| s.ty == crate::wfx_blitz::FLASH && s.tex == crate::wfx_blitz::FLASH_TEX);
	if blitz || held(ram, mobies, &SPARK_GUNS).is_some() {
		SPARK_LAST.store(field.max(1), Relaxed);
	}
	let last = SPARK_LAST.load(Relaxed);
	let open = last != 0 && (field.saturating_sub(last) <= SPARK_HOLD);
	rac_engine::viewer::wfx::rows::set_sprite_gate(SPARKLE, Some(SPARKLE_TEX), open);
}

pub fn points(field: u64, ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	let slots = crate::fx_pool::of_field(field).unwrap_or_default();
	sparkle_gate(field, ram, mobies, &slots);
	let mut g = AGES.lock().unwrap_or_else(|e| e.into_inner());
	let ages = g.get_or_insert_with(Ages::default);
	ages.update(field, &slots);
	crate::wfx_pulse::points(field, ram, mobies, &slots, ages, out);
	crate::wfx_plasma::points(field, ram, mobies, out);
	crate::wfx_tesla::points(field, ram, mobies, &slots, ages, out);
}

#[cfg(test)]
mod tests {
	use super::*;

	fn slot(index: u16, ty: u8) -> Slot {
		Slot { index, ty, tex: SPARKLE_TEX, alpha_op: 0x48, rot: 0, b9: 0, rgba: 0x8080_8080, size: 1.0, pos: [0.0; 3] }
	}

	#[test]
	fn slot_ages_follow_reuse() {
		let mut a = Ages::default();
		a.update(10, &[slot(1, 53), slot(2, 60)]);
		a.update(12, &[slot(1, 53), slot(2, 15), slot(3, 53)]);
		assert_eq!(a.born(&slot(1, 53), 12), 10, "the same slot lives on");
		assert_eq!(a.born(&slot(2, 15), 12), 12, "reused by another type: born again");
		assert_eq!(a.born(&slot(3, 53), 12), 12);
		a.update(13, &[]);
		assert_eq!(a.born(&slot(1, 53), 13), 13, "gone: forgotten");
	}

	#[test]
	fn chains_keep_their_ends_and_stay_near_the_line() {
		let c = chain([0.0; 3], [10.0, 0.0, 0.0], 5, 0.12, 7);
		assert_eq!(c.len(), 5);
		assert_eq!(c[0].0, [0.0; 3]);
		assert_eq!(c[4].1, [10.0, 0.0, 0.0]);
		for w in c.windows(2) {
			assert_eq!(w[0].1, w[1].0, "joined");
		}
		for (p, _) in &c {
			assert!(p[1].abs() <= 1.2 + 1e-4 && p[2].abs() <= 1.2 + 1e-4);
		}
		assert_ne!(chain([0.0; 3], [10.0, 0.0, 0.0], 5, 0.12, 8)[1].0, c[1].0, "another seed, another shape");
		let d = dir(3, 1);
		assert!((len(d) - 1.0).abs() < 1e-4);
		assert_eq!(centroid([[0.0, 0.0, 0.0], [2.0, 4.0, 6.0]].into_iter()), Some([1.0, 2.0, 3.0]));
		assert_eq!(centroid(std::iter::empty()), None);
	}

	/// Nothing retail is hidden and the point tags stay in this file's range (that every sprite type reaches the kit is fx_rows.rs's
	/// `weapon_effect_types_are_handed_only_while_enhanced`, over every R&C2 row).
	#[test]
	fn gun_rows_hide_nothing_and_keep_their_tags() {
		let r = rows();
		assert!(!r.is_empty());
		assert!(r.iter().all(|w| !w.hide), "every gun look draws over the game's own effect");
		for w in r {
			if let Src::Point(t) = w.src {
				assert!((0x50..0x60).contains(&t), "tag {t:#x} outside this file's range");
			}
		}
	}
}

#[cfg(test)]
mod reset_tests {
	use super::*;

	/// [b135 W2] A world swap closes the crackle gate (F9 to an older save must not keep it open).
	#[test]
	fn reset_closes_the_sparkle_gate() {
		SPARK_LAST.store(5000, std::sync::atomic::Ordering::Relaxed);
		reset();
		assert_eq!(SPARK_LAST.load(std::sync::atomic::Ordering::Relaxed), 0);
	}
}
