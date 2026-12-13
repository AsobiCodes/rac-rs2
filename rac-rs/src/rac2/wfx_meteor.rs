//! [PC] [b126 L1] R&C2 Meteor Gun / Lava Gun weapon effects: the rows for the engine's weapon-effect kit (engine viewer/wfx; the looks
//! in viewer/wfx/look_meteor.rs) and R&C2's ONE point feed of the kit (every pack's points of a field go out in one `feed::push`: a
//! second push for the same field replaces the first; the Lancer's points join here, `SOURCES`).
//! Retail facts [C b126 run_meteor / run_lava, scratch_rc2_b42\wfx\INVENTORY_RC2.md]: the Meteor Gun (held class 0xc59) fires lobbed
//! blobs, moby class 0xb2e (6 alive at once, 22..76 fields each); each field of a blob's flight the game draws its body as effect-pool
//! puffs, type 23 tex 0x0a (dark orange 4 2 1 x 32, life 3; hot 7 4 2 / 7 7 7 x 32, life 1); at the hit flame wisps (type 25), burn marks
//! (type 106) and fire puffs (type 4) that stay retail. The Lava Gun has no shot moby: its stream class 0x5c9 holds the stream's end
//! (ground_src.rs `lava_streams`). Type 89 tex 0x41 and 59 tex 0x32 are NOT the blob's [C b126 B1a census of 25 weapon runs: the same
//! counts in every run = scene glows + the held weapon's glow], so they stay retail.
//! Hiding: the type 23 tex 0x0a puffs within `wfx_met_hide_r` m of a blob's last fields' path are given engine types 0xe1 / 0xe2
//! (`Near::retype`, host/ov_fire.rs) that only the kit's rows take (the other weapons' muzzle smoke, also type 23, stays retail).
use crate::scene::Moby;
use rac_engine::viewer::wfx::feed::{self, WfxPoint};
use rac_engine::viewer::wfx::look_meteor::looks;
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

/// The Meteor Gun's blob [C].
pub const BLOB: u16 = 0xb2e;
/// Point tags of this file (0x10..0x1f).
pub const T_BLOB: u8 = 0x10;
pub const T_STREAM: u8 = 0x11;
pub const T_STREAM_END: u8 = 0x12;
/// Engine effect types of the blob's own pool sprites (no R&C2 pool type reaches 0x80; fx_rows.rs `BLAST_11` = 0xf0).
pub const TY_HOT: u8 = 0xe1;
pub const TY_SMOKE: u8 = 0xe2;

fn knob(name: &str, v: f32) -> f32 {
	rac_engine::devtune::f32(name, v)
}

/// The rows (`wfx_rows.rs` joins them): `wfx_met_on=0` / `wfx_lava_on=0` drop a weapon's rows.
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let l = looks();
		let sprite = |ty| Src::Sprite { ty, tex: None, hue: Hue::Any };
		let mut v = Vec::new();
		if knob("wfx_met_on", 1.0) != 0.0 {
			v.push(WfxRow { src: Src::Point(T_BLOB), look: &l.shot, hide: false });
			v.push(WfxRow { src: sprite(TY_HOT), look: &l.puff_hot, hide: true });
			v.push(WfxRow { src: sprite(TY_SMOKE), look: &l.puff_smoke, hide: true });
		}
		if knob("wfx_lava_on", 1.0) != 0.0 {
			v.push(WfxRow { src: Src::Point(T_STREAM), look: &l.stream, hide: false });
			v.push(WfxRow { src: Src::Point(T_STREAM_END), look: &l.stream_end, hide: false });
		}
		v
	})
}

fn class_of(ram: &[u8], addr: u32) -> u16 {
	let a = (addr & 0x01ff_ffff) as usize + 0xaa;
	ram.get(a..a + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

/// This file's points of a field: the blobs (id = record) and the Lava Gun streams (from the gun to the end, and the end).
pub fn points(ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	let pt = |tag, id, pos, to| WfxPoint { tag, id, pos, to, rgb: None, normal: None };
	for m in mobies.iter().filter(|m| m.pos.iter().all(|v| v.is_finite()) && class_of(ram, m.addr) == BLOB) {
		out.push(pt(T_BLOB, m.addr, m.pos, None));
	}
	let streams = crate::ground_src::lava_streams(ram, mobies.iter().map(|m| (m.addr, class_of(ram, m.addr), m.pos)));
	for (i, (gun, end)) in streams.into_iter().enumerate() {
		out.push(pt(T_STREAM, i as u32, gun, Some(end)));
		out.push(pt(T_STREAM_END, i as u32, end, None));
	}
}

/// Every source of R&C2 points (one push per redraw holds them all).
fn gather(ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	points(ram, mobies, out);
	crate::wfx_lancer::points(ram, out); // [b126 L2]
	crate::wfx_shells::points(ram, out); // [b133 WA] the explosives
}

/// [b135 W2] (field, points, the world offset of that field).
type Kept = (u64, Arc<Vec<WfxPoint>>, u32);
static FIELDS: Mutex<VecDeque<Kept>> = Mutex::new(VecDeque::new());
const KEEP: usize = 8;
/// [b135 W2] The last field `shown` handed to the kit.
static SHOWN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The fields a redraw sequence skipped between two `shown` calls (render slower than the game; at most 3, forward only): their
/// one-field points (drips, splashes, muzzle flashes) still reach the kit [b136 W4: the engine feed keeps each field it was given
/// until a read has handed it over once, `feed.rs Feed::take`; build 135's two-field pair overwrote them].
fn skipped(last: u64, now: u64) -> std::ops::Range<u64> {
	if last == 0 || now <= last + 2 { return 0..0; }
	(last + 1).max(now.saturating_sub(3))..now - 1
}

/// [b134 F2] A swapped world (F9 quick load, death respawn, level change): the kit tells a Death by a point that stops being fed, so
/// every explosive record that goes at once with the old world would blast. `WORLD` is added to the counter handed to the kit
/// (`shown`): a jump of `WORLD_STEP` is past the kit's `MAX_FORWARD`, so it starts over with no events.
static WORLD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LAST: Mutex<Option<(u64, Option<[f32; 3]>)>> = Mutex::new(None);
const WORLD_STEP: u32 = 100_000;
/// The hero moving this far (m) between two fields is a respawn / load, not a step.
const JUMP: f32 = 40.0;

/// The counter went back or far forward, the hero was not found and now is, or it jumped.
fn is_reset(last: Option<(u64, Option<[f32; 3]>)>, field: u64, hero: Option<[f32; 3]>) -> bool {
	let Some((lf, lh)) = last else { return false };
	if field < lf || field - lf > 64 {
		return true;
	}
	match (lh, hero) {
		(None, Some(_)) => true,
		(Some(a), Some(b)) => (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>() > JUMP * JUMP,
		_ => false,
	}
}

fn hero_place(ram: &[u8]) -> Option<[f32; 3]> {
	let h = crate::omni_dyn::hero(ram)?;
	let rd = |o: u32| ram.get((h + o) as usize..(h + o) as usize + 4).map(|b| f32::from_bits(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
	let p = [rd(0x10)?, rd(0x14)?, rd(0x18)?];
	p.iter().all(|v| v.is_finite()).then_some(p)
}

/// After a field (host/game.rs, game thread): keeps this field's points while the kit wants points.
pub fn note(field: u64, ram: &[u8], mobies: &[Moby]) {
	if !feed::wanted() || crate::options::graphics().lighting == 0 {	// [b128 M] nothing is shown under Lighting Classic (ov_fire gate)
		crate::wfx_shells::forget(); // [b135 W2]
		return;
	}
	{
		let hero = hero_place(ram);
		let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
		if is_reset(*last, field, hero) {
			WORLD.fetch_add(WORLD_STEP, std::sync::atomic::Ordering::Relaxed);
			crate::wfx_guns::reset();
			crate::wfx_more::reset(); // [b134 W3]
		}
		*last = Some((field, hero));
		crate::wfx_shells::hide::tick(field, crate::modern_screen::pause_up(ram)); // [b135 W2] the blast spots count fields ([b136 W4] not the paused ones)
	}
	let mut v = Vec::new();
	gather(ram, mobies, &mut v);
	crate::wfx_guns::points(field, ram, mobies, &mut v); // [b133 WB] the guns / beams (they read the pool of this field)
	crate::wfx_more::points(field, ram, mobies, &mut v); // [b134 W3] units, Blitz Gun T0, Lava Gun polish
	let mut q = FIELDS.lock().unwrap_or_else(|e| e.into_inner());
	q.retain(|e| e.0 < field);
	q.push_back((field, Arc::new(v), WORLD.load(std::sync::atomic::Ordering::Relaxed)));
	while q.len() > KEEP {
		q.pop_front();
	}
}

fn pick_kept(q: &VecDeque<Kept>, field: u64) -> Option<&Kept> {
	q.iter().rev().find(|e| e.0 <= field && field - e.0 <= KEEP as u64)
}

fn pick(q: &VecDeque<Kept>, field: u64) -> Arc<Vec<WfxPoint>> {
	pick_kept(q, field).map(|e| e.1.clone()).unwrap_or_default()
}

/// [b135 W2] The counter handed to the kit for a drawn field: the offset belongs to the field's own entry (the drawn scene trails the
/// game thread under GS sync, so the newest `WORLD` would put a new offset on a field of the old world); no entry: the newest.
fn kit_counter(q: &VecDeque<Kept>, field: u64, shown: u32) -> u32 {
	let w = pick_kept(q, field).map_or_else(|| WORLD.load(std::sync::atomic::Ordering::Relaxed), |e| e.2);
	shown.wrapping_add(w)
}

/// The blobs' paths near the shown field (newest first per blob), for the sprite retyping.
#[derive(Default)]
pub struct Near {
	paths: Vec<Vec<[f32; 3]>>,
	r2: f32,
}

/// Every redraw (host/ov_fire.rs `step`, before the sprite walk): hands the kit the points of the shown field `frames` and the one
/// before it (so the smoothing blends between them), and returns the blobs' paths over the last 4 fields.
pub fn shown(frames: u32, arcs: &[WfxPoint]) -> Near {
	if !feed::wanted() {
		return Near::default();
	}
	let q = FIELDS.lock().unwrap_or_else(|e| e.into_inner());
	let f = frames as u64;
	let mut cur = pick(&q, f);
	if !arcs.is_empty() {
		// The strips are already placed at the current redraw. Only append to this
		// snapshot, so a held field or a quick load never accumulates old beams.
		Arc::make_mut(&mut cur).extend_from_slice(arcs);
	}
	let prev = f.saturating_sub(1);
	for k in skipped(SHOWN.swap(f, std::sync::atomic::Ordering::Relaxed), f) {
		feed::push(kit_counter(&q, k, k as u32), &pick(&q, k));
	}
	feed::push(kit_counter(&q, prev, frames.wrapping_sub(1)), &pick(&q, prev));
	feed::push(kit_counter(&q, f, frames), &cur);
	let mut near = Near { paths: Vec::new(), r2: knob("wfx_met_hide_r", 1.5).powi(2) };
	for p in cur.iter().filter(|p| p.tag == T_BLOB) {
		let mut path = vec![p.pos];
		for back in 1..4 {
			if let Some(o) = pick(&q, f.saturating_sub(back)).iter().find(|o| o.tag == T_BLOB && o.id == p.id) {
				path.push(o.pos);
			}
		}
		near.paths.push(path);
	}
	near
}

fn d2_seg(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
	let ab: [f32; 3] = std::array::from_fn(|k| b[k] - a[k]);
	let l2: f32 = ab.iter().map(|v| v * v).sum();
	let t = if l2 > 1e-8 { ((0..3).map(|k| (p[k] - a[k]) * ab[k]).sum::<f32>() / l2).clamp(0.0, 1.0) } else { 0.0 };
	(0..3).map(|k| (p[k] - a[k] - ab[k] * t).powi(2)).sum()
}

impl Near {
	fn near(&self, pos: [f32; 3]) -> bool {
		self.paths.iter().any(|path| match path.len() {
			1 => d2_seg(pos, path[0], path[0]) <= self.r2,
			_ => path.windows(2).any(|w| d2_seg(pos, w[0], w[1]) <= self.r2),
		})
	}

	/// The engine type of a pool sprite (`ty` = fx_rows.rs `sprite_type`): the blob's own puffs and glows near a blob's path get this
	/// file's types, everything else keeps `ty`.
	pub fn retype(&self, ty: u8, tex: u8, rgba: u32, pos: [f32; 3]) -> u8 {
		if self.paths.is_empty() {
			return ty;
		}
		let own = match (ty, tex) {
			(23, 0x0a) => {
				let [r, g, _, _] = rgba.to_le_bytes();
				if r.max(g) >= 0xb0 { TY_HOT } else { TY_SMOKE }
			}
			_ => return ty,
		};
		if self.near(pos) { own } else { ty }
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn rows_name_the_blob_its_puffs_and_the_stream() {
		let r = rows();
		let tags: Vec<_> = r.iter().filter_map(|w| if let Src::Point(t) = w.src { Some(t) } else { None }).collect();
		assert_eq!(tags, vec![T_BLOB, T_STREAM, T_STREAM_END]);
		assert_eq!(r.iter().filter(|w| w.hide).count(), 2, "only the blob's own puffs are taken out");
	}

	#[test]
	fn only_the_blobs_own_sprites_near_its_path_are_retyped() {
		let n = Near { paths: vec![vec![[10.0, 0.0, 0.0], [6.0, 0.0, 0.0], [2.0, 0.0, 0.0]]], r2: 1.5 * 1.5 };
		let dark = u32::from_le_bytes([0x80, 0x40, 0x20, 0x80]);
		let hot = u32::from_le_bytes([0xe0, 0x80, 0x40, 0x80]);
		assert_eq!(n.retype(23, 0x0a, dark, [4.0, 1.0, 0.0]), TY_SMOKE, "on the path between two fields");
		assert_eq!(n.retype(23, 0x0a, hot, [10.5, 0.0, 0.0]), TY_HOT);
		assert_eq!((n.retype(89, 0x41, hot, [2.0, 0.0, 1.0]), n.retype(59, 0x32, hot, [2.0, 0.0, 1.0])), (89, 59), "scene / held glows stay retail");
		assert_eq!(n.retype(23, 0x0a, dark, [4.0, 3.0, 0.0]), 23, "too far: the Lancer's muzzle smoke stays");
		assert_eq!(n.retype(15, 0x11, hot, [10.0, 0.0, 0.0]), 15, "embers stay with Fire");
		assert_eq!(n.retype(23, 0x0b, dark, [10.0, 0.0, 0.0]), 23, "another texture");
		assert_eq!(Near::default().retype(23, 0x0a, dark, [0.0; 3]), 23, "no blob: nothing changes");
	}

	/// [b134 F2] A load / respawn / level change gives the kit a new world (no Death events); a step or a fade does not.
	#[test]
	fn a_swapped_world_is_told_by_the_counter_or_the_hero() {
		let h = Some([0.0; 3]);
		assert!(!is_reset(None, 10, h));
		assert!(!is_reset(Some((10, h)), 11, Some([1.0, 0.0, 0.0])));
		assert!(is_reset(Some((500, h)), 3, h), "F9: the counter went back");
		assert!(is_reset(Some((10, h)), 200, h), "the counter jumped");
		assert!(is_reset(Some((10, h)), 11, Some([100.0, 0.0, 0.0])), "a respawn far away");
		assert!(is_reset(Some((10, None)), 11, h));
		assert!(!is_reset(Some((10, h)), 11, None));
		assert!(WORLD_STEP > 90, "past the kit's MAX_FORWARD");
	}

	/// [b135 W2] After a world swap at field 11 the still-drawn field 10 keeps the old offset, field 11 gets the new one.
	#[test]
	fn a_drawn_field_keeps_its_own_world_offset() {
		let mut q: VecDeque<Kept> = VecDeque::new();
		q.push_back((10, Arc::new(Vec::new()), 0));
		q.push_back((11, Arc::new(Vec::new()), WORLD_STEP));
		assert_eq!(kit_counter(&q, 10, 10), 10, "the old world's field keeps its offset");
		assert_eq!(kit_counter(&q, 11, 11), 11 + WORLD_STEP);
		assert_eq!(kit_counter(&q, 10, 9), 9);
	}

	#[test]
	fn a_field_not_noted_takes_the_newest_before_it() {
		let mut q = VecDeque::new();
		q.push_back((10, Arc::new(vec![WfxPoint { tag: T_BLOB, id: 1, pos: [1.0; 3], to: None, rgb: None, normal: None }]), 0));
		assert_eq!(pick(&q, 12).len(), 1);
		assert!(pick(&q, 9).is_empty());
		assert!(pick(&q, 10 + KEEP as u64 + 1).is_empty());
	}
}

#[cfg(test)]
mod skip_tests {
	use super::*;

	/// [b135 W2] A redraw that skips fields still hands them to the kit (the one before the previous is pushed by `shown` itself).
	#[test]
	fn skipped_fields_are_found() {
		assert_eq!(skipped(10, 11), 0..0);
		assert_eq!(skipped(10, 12), 0..0, "10, then 12: 11 is the 'previous' push");
		assert_eq!(skipped(10, 14).collect::<Vec<_>>(), vec![11, 12]);
		assert_eq!(skipped(10, 100).collect::<Vec<_>>(), vec![97, 98], "capped");
		assert_eq!(skipped(100, 50), 0..0, "backwards: nothing");
		assert_eq!(skipped(0, 50), 0..0);
	}
}
