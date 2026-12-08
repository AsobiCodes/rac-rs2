//! [b58 R] Reticle aiming: the point under the circle at the screen centre (port of R&C1's `retail/aim.rs` aim point, R&C2 addresses;
//! notes `DEVTREE\rac2\notes_aim.md`). One ray per field along the render camera's forward axis (`Addrs::basis` column 2, the eye at
//! +0x30 / 1024: the picture the player sees, so the circle and the ray agree), started at the point of that ray level with the hero
//! (nothing between the camera and him blocks it), cast with retail's own segment test (`modcam_probe::RetailProbe`, undone bit for
//! bit) in pieces of `CHUNK` m up to `RANGE` m; the contact (terrain or a moby) is the aim point, else the point `RANGE` out.
//! Cached per field: every shot of one field aims at the same point. Called only from the shot hooks while `aim_shot::active`.

use crate::addrs::Addrs;
use crate::modcam_pose::{Probe, V3};
use crate::modcam_probe::{RetailProbe, SegCache, Wall};
use ee_oracle::cpu::Cpu;
use std::sync::Mutex;

/// Retail's segment test finds nothing on a very long segment (R&C1: about 40 units), so the ray is cast in pieces (R&C1's numbers).
pub const CHUNK: f32 = 38.0;
pub const RANGE: f32 = 190.0;

pub fn add(a: V3, b: V3) -> V3 {
	[a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
	[a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, s: f32) -> V3 {
	a.map(|x| x * s)
}
pub fn dot(a: V3, b: V3) -> f32 {
	a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// `a` scaled to length 1; None for a (near) zero or non-finite vector.
pub fn unit(a: V3) -> Option<V3> {
	let l = dot(a, a).sqrt();
	(l.is_finite() && l > 1e-6).then(|| mul(a, 1.0 / l))
}

/// [b59 R] Contacts nearer than this beyond the hero's depth are skipped (R&C1 `aim.rs ACTOR_MIN_T`: the hero's own held weapon,
/// Clank, a crate at his feet): build 58 caught objects 1-2 m in front of him and the bolts climbed steeply to them.
pub const NEAR: f32 = 2.5;

/// Where the ray starts: the eye moved along `fwd` (unit) to the hero's depth (the eye itself when he is behind it), then `NEAR` on.
pub fn ray_start(eye: V3, fwd: V3, hero: V3) -> V3 {
	add(eye, mul(fwd, dot(sub(hero, eye), fwd).max(0.0) + NEAR))
}

/// The aim point along the ray from `a` in direction `fwd` (unit): the first contact of the pieces, else the point `RANGE` out.
pub fn cast(p: &mut dyn Probe, a: V3, fwd: V3) -> V3 {
	let mut d = 0.0;
	while d < RANGE {
		let e = (d + CHUNK).min(RANGE);
		if let Some(hit) = p.seg(add(a, mul(fwd, d)), add(a, mul(fwd, e))) {
			return hit;
		}
		d = e;
	}
	add(a, mul(fwd, RANGE))
}

/// The render camera of this field: eye (m) and forward (unit); None while the render state is not plausible.
pub fn view(ram: &[u8], a: &Addrs) -> Option<(V3, V3)> {
	let f = |o: u32| rac_formats::bytes::f32_at(ram, (a.basis + o) as usize).ok();
	if f(0x3c)? != 1024.0 {
		return None;
	}
	let eye = [f(0x30)? / 1024.0, f(0x34)? / 1024.0, f(0x38)? / 1024.0];
	let fwd = unit([f(0x08)?, f(0x18)?, f(0x28)?])?;
	eye.iter().all(|x| x.is_finite()).then_some((eye, fwd))
}

/// [b76 A, review A-m3; b77 K2] Game fields between two re-checks of a LIVE cached `Addrs` against a fresh `Addrs::find` (about one second).
pub const RECHECK_EVERY: u64 = 60;

/// [b76 A, review A-m3] Whether the cached render state still looks like a live one: the Resolver's test (`scene.rs Resolver::get`:
/// basis + 0x3c == 1024.0) and the half screen width at basis - 0x80. Cheap (two words), every use.
pub fn live(ram: &[u8], a: &Addrs) -> bool {
	let f = |o: u32| rac_formats::bytes::f32_at(ram, o as usize).ok();
	f(a.basis + 0x3c) == Some(1024.0) && f(a.basis.wrapping_sub(0x80)) == Some(256.0)
}

/// [b76 A] Whether the moby table word at `a.moby` still starts with the hero's record (class id +0xaa = 0, `Addrs::find`'s rule).
fn hero_table(ram: &[u8], a: &Addrs) -> bool {
	let s = rac_formats::bytes::u32_at(ram, a.moby as usize).map_or(0, |w| w & 0x01ff_ffff);
	s != 0 && s % 16 == 0 && rac_formats::bytes::u16_at(ram, s as usize + 0xaa).ok() == Some(0)
}

/// [b76 A, review A-m3; b77 K2 review m2] Which `Addrs` to keep after a re-find. `cached_ok` = the cached block is live (`live`) AND
/// its moby table still starts with the hero. A block that passes both is never replaced (the scene Resolver never re-finds either:
/// `Addrs::find` takes the LAST matching block, so a second render-state-shaped block higher in RAM must not steal a live one). A
/// block that fails one is proven gone (a new level image overwrote it, or its table lost the hero): the find's answer replaces it.
pub fn pick(cached: Addrs, found: Option<Addrs>, cached_ok: bool) -> Addrs {
	match found {
		Some(n) if !cached_ok => n,
		_ => cached,
	}
}

/// [b76 A, review A-m3] Per-level `Addrs` cache that re-validates (shared by `aim_point::addrs` and `modcam_sticks::current_record`).
/// Build 75 keyed it by `disc_usa::level_key` and never looked again: at the flip field (USA: the scope; PAL: the level word, which
/// names the next level for the whole flight) the departed image's render-state block may still be intact, so the first find could
/// keep stale addresses for the whole level. Now: every use the cached block must pass `live` (the scene Resolver's test; else a find
/// at once and every `RETRY_EVERY` uses, its block taken when it names one), and every `RECHECK_EVERY` uses a fresh `Addrs::find`
/// replaces it when the camera block moved or the cached moby table lost the hero (`pick`). Within one level image `Addrs::find`
/// returns the same block, so a level without a trip keeps exactly the cached addresses.
/// [b77 K2, review m1] Counted in GAME FIELDS, not calls: a dead or missing block gets a find at once, then one per `RETRY_EVERY`
/// fields; a live one one re-check per `RECHECK_EVERY` fields; never two finds in one field, however many calls come in.
#[derive(Default)]
pub struct LevelAddrs {
	key: Option<u32>,
	addrs: Option<Addrs>,
	/// The field of the last `Addrs::find` on this key.
	last_find: Option<u64>,
	/// The cached block was dead at the last use (a find is due at once when it turns dead).
	was_dead: bool,
	/// The replacement line was printed on this key (once per level key).
	logged: bool,
}

/// [b77 K2] Whether a find is due. Never twice in one field; no block: at once, then every `RETRY_EVERY` fields; a dead block: at
/// once when it turned dead, then every `RETRY_EVERY` fields; a live one every `RECHECK_EVERY` fields. Pure.
pub fn find_due(last: Option<u64>, field: u64, cached: bool, dead: bool, was_dead: bool) -> bool {
	let Some(l) = last else { return true };
	if l == field {
		return false;
	}
	let gap = field.wrapping_sub(l);
	let retry = crate::modcam_probe::RETRY_EVERY as u64;
	if !cached {
		gap >= retry
	} else if dead {
		!was_dead || gap >= retry
	} else {
		gap >= RECHECK_EVERY
	}
}

impl LevelAddrs {
	pub const fn new() -> LevelAddrs {
		LevelAddrs { key: None, addrs: None, last_find: None, was_dead: false, logged: false }
	}

	/// The render state for the level `key` (`disc_usa::level_key`); `name` = the scan-timing name. Returns (answer, whether the key
	/// changed or the answer was replaced this call: the caller drops what it derived from the old one).
	pub fn get(&mut self, ram: &[u8], key: u32, name: &'static str) -> (Option<Addrs>, bool) {
		let field = ee_oracle::cold::FIELD.load(std::sync::atomic::Ordering::Relaxed);
		self.get_at(ram, key, name, field, |r| crate::scan_timing::timed(name, || Addrs::find(r)))
	}

	/// `get` with the game field and the finder given (the unit tests).
	pub fn get_at(&mut self, ram: &[u8], key: u32, name: &'static str, field: u64, mut find: impl FnMut(&[u8]) -> Option<Addrs>) -> (Option<Addrs>, bool) {
		let mut reset = false;
		if self.key != Some(key) {
			*self = LevelAddrs { key: Some(key), ..LevelAddrs::new() };
			reset = true;
		}
		// [b76 A, as package T's scene Resolver gate] USA with the boot scope: no level image is in yet (level 8: the word is 8 from
		// field ~1000, the overlay only at 1621), so a render-state-shaped block is a stale one (b76\a\usa_trip2: camera 1b9240).
		if crate::disc_usa::usa() && crate::disc_usa::scope() == crate::disc_usa::SCOPE_BOOT {
			return (None, reset);
		}
		let dead = self.addrs.is_some_and(|a| !live(ram, &a));
		if find_due(self.last_find, field, self.addrs.is_some(), dead, self.was_dead) {
			self.last_find = Some(field);
			let found = find(ram);
			match self.addrs {
				// A block that fails `live` is never `Addrs::find`'s answer, so a find now either names another block (taken) or none
				// (the cached one stays, as in build 75: a load in progress, the caller's own plausibility tests decide).
				Some(a) => {
					let n = pick(a, found, !dead && hero_table(ram, &a));
					if n != a {
						if !self.logged {
							self.logged = true;
							eprintln!("rac2: {name}: camera {:x} -> {:x}, moby table {:x} -> {:x} ({}; logged once per level key)", a.basis, n.basis, a.moby, n.moby, if dead { "the cached block is no longer live" } else { "its moby table lost the hero" });
						}
						(self.addrs, reset) = (Some(n), true);
					}
				}
				None => {
					self.addrs = found;
					if let Some(a) = found {
						eprintln!("rac2: {name}: key {key:x} camera {:x}, moby table {:x}", a.basis, a.moby);
					}
				}
			}
		}
		self.was_dead = dead;
		(self.addrs, reset)
	}
}

struct St {
	cache: LevelAddrs,
	seg: SegCache,
	wall: Wall,
	/// (field, aim point) of the last cast.
	last: Option<(u32, V3)>,
	/// [b103 A] (field, point) of the last `line_point` cast.
	last_line: Option<(u32, V3)>,
}

static ST: Mutex<Option<St>> = Mutex::new(None);

impl St {
	fn addrs(&mut self, ram: &[u8], level: u32) -> Option<Addrs> {
		let (a, reset) = self.cache.get(ram, level, "aim_addrs");
		if reset {
			self.last = None;
			self.last_line = None;
		}
		a
	}
}

/// The run-time addresses of this level (cached per level key and re-validated, `LevelAddrs`; shared with the circle's gate).
pub fn addrs(ram: &[u8]) -> Option<Addrs> {
	// [b75 A, review A-m5] USA: the key follows the image in RAM (the level word names the next level for the whole ship flight,
	// while `Addrs::find` still finds the departed image's addresses). PAL: the level word, unchanged. [b76 A, review A-m3] Both:
	// `LevelAddrs` re-validates, so an address found on the departed image is replaced once the new one is in.
	let level = crate::disc_usa::level_key(rac_formats::bytes::u32_at(ram, ee_oracle::rc2::level_addr() as usize).ok()?);
	let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
	g.get_or_insert_with(|| St { cache: LevelAddrs::new(), seg: SegCache::default(), wall: Wall::default(), last: None, last_line: None }).addrs(ram, level)
}

/// The point under the circle for the field `field` (one cast per field); None when the camera, the hero or the segment test is not
/// there (the caller then leaves retail's aim alone).
pub fn point(c: &mut Cpu, field: u32) -> Option<V3> {
	let a = addrs(&c.mem.ram)?;
	let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
	let st = g.as_mut()?;
	if let Some((f, p)) = st.last {
		if f == field {
			return Some(p);
		}
	}
	let (eye, fwd) = view(&c.mem.ram, &a)?;
	let who = crate::modcam_who::find(&c.mem.ram, a.moby)?;
	let start = ray_start(eye, fwd, who.pos);
	let p = st.cast_from(c, a.moby, who.moby, start, fwd)?;
	st.last = Some((field, p));
	Some(p)
}

impl St {
	/// One cast with retail's segment test (undone bit for bit), the hero's own record skipped.
	fn cast_from(&mut self, c: &mut Cpu, table: u32, hero: u32, start: V3, dir: V3) -> Option<V3> {
		let level = c.mem.rd32(ee_oracle::rc2::level_addr());
		let seg = self.seg.get(&c.mem.ram, level)?;
		let mut wall = std::mem::take(&mut self.wall);
		let p = RetailProbe::try_new(c, seg, &mut wall, table).map(|p| p.ignoring(hero)).map(|mut probe| cast(&mut probe, start, dir));
		self.wall = wall;
		p
	}
}

/// [b103 A] Where a straight line from `from` along `dir` (unit; a weapon's own retail aim, `aim_line`) first meets the world (terrain
/// or a moby other than the hero), else the point `RANGE` out; the cast starts `LINE_SKIP` m along the line (the held weapon itself).
/// One cast per field (cached). None when the camera, the hero or the segment test is not there.
pub fn line_point(c: &mut Cpu, field: u32, from: V3, dir: V3) -> Option<V3> {
	let a = addrs(&c.mem.ram)?;
	let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
	let st = g.as_mut()?;
	if let Some((f, p)) = st.last_line {
		if f == field {
			return Some(p);
		}
	}
	let who = crate::modcam_who::find(&c.mem.ram, a.moby)?;
	let p = st.cast_from(c, a.moby, who.moby, add(from, mul(dir, LINE_SKIP)), dir)?;
	st.last_line = Some((field, p));
	Some(p)
}

/// [b103 A] Metres of a weapon's line skipped before the cast (the gun itself) [I: the muzzle is about this far ahead of the hands].
pub const LINE_SKIP: f32 = 0.8;

#[cfg(test)]
mod tests {
	use super::*;

	struct Floor(f32, u32);
	impl Probe for Floor {
		fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
			self.1 += 1;
			// A wall at x = self.0.
			((a[0] - self.0) * (b[0] - self.0) <= 0.0 && a[0] != b[0]).then(|| {
				let t = (self.0 - a[0]) / (b[0] - a[0]);
				add(a, mul(sub(b, a), t))
			})
		}
	}

	#[test]
	fn the_ray_starts_level_with_the_hero_and_never_behind_the_eye() {
		let (eye, fwd) = ([0.0, 0.0, 2.0], [1.0, 0.0, 0.0]);
		assert_eq!(ray_start(eye, fwd, [7.0, 3.0, 0.0]), [7.0 + NEAR, 0.0, 2.0]);
		assert_eq!(ray_start(eye, fwd, [-4.0, 0.0, 0.0]), [NEAR, 0.0, 2.0], "hero behind the eye: start NEAR past the eye");
	}

	#[test]
	fn the_cast_finds_a_wall_in_a_later_piece_and_reaches_the_range_without_one() {
		let mut p = Floor(100.0, 0);
		let hit = cast(&mut p, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
		assert!((hit[0] - 100.0).abs() < 1e-4);
		assert_eq!(p.1, 3, "pieces 0..38, 38..76, 76..114");
		let mut q = Floor(500.0, 0);
		assert_eq!(cast(&mut q, [1.0, 2.0, 3.0], [0.0, 1.0, 0.0]), [1.0, 192.0, 3.0]);
		assert_eq!(q.1, 5, "190 m in pieces of 38");
	}

	fn sample() -> Addrs {
		Addrs { basis: 0x1bd4c0, proj: 0x1bd300, half: 0x1bd440, core: 0x1bf0d8, moby: 0x1b1e1c, shadow: None }
	}

	// [b77 K2, review m2] A live cached block (live + hero table) is never replaced by a re-find; a failed one is.
	#[test]
	fn a_live_block_is_never_replaced_by_a_recheck() {
		let a = sample();
		let moved = Addrs { basis: 0x1bdc40, moby: 0x1b255c, ..a };
		let other_table = Addrs { moby: 0x1b2000, ..a };
		assert_eq!(pick(a, None, false), a, "nothing found: keep");
		assert_eq!(pick(a, Some(moved), true), a, "live and table ok: another block does not steal it");
		assert_eq!(pick(a, Some(other_table), true), a);
		assert_eq!(pick(a, Some(moved), false), moved, "dead or its table lost the hero: take the new one");
	}

	// [b77 K2, review m1] Many calls in one field = one find; a live block is re-checked once per RECHECK_EVERY fields.
	#[test]
	fn many_calls_in_one_field_run_one_find() {
		let a = sample();
		let moved = Addrs { basis: 0x1bdc40, moby: 0x1b255c, ..a };
		let mut ram = vec![0u8; 0x1c0000];
		ram[(a.basis + 0x3c) as usize..][..4].copy_from_slice(&1024.0f32.to_le_bytes());
		ram[(a.basis - 0x80) as usize..][..4].copy_from_slice(&256.0f32.to_le_bytes());
		ram[a.moby as usize..][..4].copy_from_slice(&0x100000u32.to_le_bytes()); // the hero record (class id 0 at +0xaa)
		let (finds, mut g) = (std::cell::Cell::new(0u32), LevelAddrs::new());
		let run = |g: &mut LevelAddrs, field: u64, n: u32, ans: Addrs| {
			for _ in 0..n {
				g.get_at(&ram, 1, "t", field, |_| {
					finds.set(finds.get() + 1);
					Some(ans)
				});
			}
		};
		run(&mut g, 100, 50, a);
		assert_eq!(finds.get(), 1, "50 calls in field 100: the first find only");
		run(&mut g, 101, 50, a);
		run(&mut g, 159, 50, a);
		assert_eq!(finds.get(), 1, "live: no re-check before RECHECK_EVERY fields");
		run(&mut g, 160, 50, moved);
		assert_eq!(finds.get(), 2, "one re-check at field 160, 50 calls");
		assert_eq!(g.get_at(&ram, 1, "t", 160, |_| None).0, Some(a), "the live block kept (not replaced by `moved`)");
	}

	#[test]
	fn a_dead_block_retries_once_then_every_retry_fields() {
		let a = sample();
		let ram = vec![0u8; 0x1c0000];
		assert!(find_due(None, 5, false, false, false));
		assert!(!find_due(Some(5), 5, false, false, false), "same field");
		assert!(!find_due(Some(5), 5 + crate::modcam_probe::RETRY_EVERY as u64 - 1, false, false, false));
		assert!(find_due(Some(5), 5 + crate::modcam_probe::RETRY_EVERY as u64, false, false, false));
		assert!(find_due(Some(5), 6, true, true, false), "just turned dead: at once");
		assert!(!find_due(Some(6), 7, true, true, true), "still dead: wait");
		let mut g = LevelAddrs::new();
		g.get_at(&ram, 1, "t", 10, |_| Some(a));
		assert_eq!(g.get_at(&ram, 1, "t", 11, |_| None).0, Some(a), "dead block kept when the find names none");
	}

	#[test]
	fn a_block_is_live_while_its_w_and_half_screen_hold() {
		let a = Addrs { basis: 0x1000, proj: 0xe40, half: 0xf80, core: 0x2c18, moby: 0x800, shadow: None };
		let mut ram = vec![0u8; 0x2000];
		assert!(!live(&ram, &a));
		ram[0x103c..0x1040].copy_from_slice(&1024.0f32.to_le_bytes());
		ram[0xf80..0xf84].copy_from_slice(&256.0f32.to_le_bytes());
		assert!(live(&ram, &a));
		ram[0x103c..0x1040].copy_from_slice(&0.0f32.to_le_bytes());
		assert!(!live(&ram, &a), "overwritten by the new level");
		let mut g = LevelAddrs::new();
		assert_eq!(g.get(&[], 1, "t"), (None, true), "no RAM: nothing found, the key is new");
		assert_eq!(g.get(&[], 1, "t"), (None, false));
	}

	#[test]
	fn unit_rejects_zero_and_scales_others() {
		assert!(unit([0.0; 3]).is_none());
		assert!(unit([f32::NAN, 0.0, 0.0]).is_none());
		assert_eq!(unit([0.0, 3.0, 4.0]), Some([0.0, 0.6, 0.8]));
	}
}
