//! [b70 U2] The R&C2 disc translation: every PAL (SCES-51607) RAM / code address of the pack goes through `va` (the overlay
//! now in RAM) or `va_level` (a given level's overlay). PAL returns every address unchanged, so the PAL game's behaviour and
//! RAM hashes do not move. USA (SCUS-97268 v2.00, `ee_oracle::ver::rc2_usa`) reads the generated table `disc_usa_map.rs`
//! (b70/u2/gen_disc_usa.py from rac2/usa/out: the address rows the pack uses, the per-level rows, the PAL -> USA delta runs
//! per scope, and the verdicts on literals that are not addresses). R&C1's layer (rac1/retail/disc.rs) has the same shape.
//! Hook specs (masked reloc hashes) carry masks proven on both discs (b70/u2/relocs.py); a hook that cannot bind on USA is
//! logged once per session (`hook_missing`).
use super::disc_usa_map as map;
use std::panic::Location;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

/// The R&C2 USA disc runs.
#[inline]
pub fn usa() -> bool {
	#[cfg(test)]
	if tests::FORCE_USA.with(|f| f.get()) {
		return true;
	}
	ee_oracle::ver::rc2_usa()
}

/// An integer that holds a retail address (the pack keeps them as u32, usize, u64 or i32).
pub trait Addr: Copy {
	fn to_u32(self) -> u32;
	fn with_u32(self, v: u32) -> Self;
}
macro_rules! addr_ints {
	($($t:ty),*) => {$(
		impl Addr for $t {
			#[inline]
			fn to_u32(self) -> u32 {
				self as u32
			}
			#[inline]
			fn with_u32(self, v: u32) -> Self {
				v as $t
			}
		}
	)*};
}
addr_ints!(u32, usize, u64, i32, i64);

/// Scope of the boot ELF alone (no level overlay known yet); 0..26 = that level's overlay is in RAM.
pub const SCOPE_BOOT: u8 = map::NSCOPES as u8;
static SCOPE: AtomicU8 = AtomicU8::new(SCOPE_BOOT);

/// The overlay now in RAM (`SCOPE_BOOT` before the first level).
#[inline]
pub fn scope() -> u8 {
	SCOPE.load(Ordering::Relaxed)
}

#[path = "disc_usa_sig.rs"]
mod sig;

/// USA: names the overlay that IS in RAM as the scope of `va` (called before and after every field; PAL: nothing).
/// [b74 A, b71 handoff A M3] Not the level word: retail writes it when a load BEGINS, while the departed level's image keeps
/// running through the whole ship flight (3-4 segments of ~180 fields) and the loader replaces the overlay only at its end.
/// The overlay is told by its code signature (`scope_of`); RAC2_LOG prints each change with the field and the level word.
pub fn rescope(ram: &[u8]) {
	if !usa() {
		return;
	}
	let a = map_in(SCOPE_BOOT, LEVEL_PAL) as usize;
	let Some(b) = ram.get(a..a + 4) else { return };
	let level = u32::from_le_bytes(b.try_into().unwrap());
	let cur = scope();
	let sc = scope_of(ram, level, cur);
	if sc != cur {
		SCOPE.store(sc, Ordering::Relaxed);
		static LOG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
		if *LOG.get_or_init(|| std::env::var_os("RAC2_LOG").is_some()) {
			let field = ee_oracle::cold::FIELD.load(Ordering::Relaxed);
			eprintln!("rac2 usa: address scope {cur} -> {sc} at field {field} (level word {})", level as i32);
		}
	}
}

/// The scope of the overlay in `ram`: the image whose signature window (`sig::SIG_AT`, 8 code words) is there (a level, or
/// `SCOPE_BOOT` for the boot ELF and the front end after Quit Game). No image (a load writing the window): the current scope
/// `cur` stays, unless the level word `level` names no level (the title's -1) - then the boot ELF's scope.
pub(crate) fn scope_of(ram: &[u8], level: u32, cur: u8) -> u8 {
	let a = sig::SIG_AT as usize;
	let hit = ram.get(a..a + 32).and_then(|w| {
		let h = w.chunks_exact(4).fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ u32::from_le_bytes(c.try_into().unwrap()) as u64).wrapping_mul(0x100_0000_01b3));
		sig::SIGS.iter().find(|r| r.1 == h)
	});
	match hit {
		Some(&(sc, _)) => sc,
		None if (level as usize) >= map::NSCOPES => SCOPE_BOOT,
		None => cur,
	}
}

/// [b75 A, review A-m5] The key of a per-level cache of RAM addresses found by shape (`Addrs::find`): PAL = the level word
/// unchanged; USA = the level word with the scope (the image in RAM) in the top byte. Retail writes the level word when a load
/// BEGINS and the departed image runs the whole ship flight, where `Addrs::find` finds the OLD image's addresses [C: b74 trip,
/// level 1 render state at Aranos' camera 1bd4c0 from the warp field 3190 to the scope change at 4956]; keyed by the word alone,
/// such a cache kept them for the whole next level.
pub fn level_key(level: u32) -> u32 {
	if !usa() {
		return level;
	}
	level_key_in(level, scope())
}

pub(crate) fn level_key_in(level: u32, sc: u8) -> u32 {
	(level & 0x00ff_ffff) | (sc as u32) << 24
}

/// The signature table's rows (scope, window hash) and its window address, for the tests.
#[cfg(test)]
pub(crate) fn sig_rows() -> (u32, &'static [(u8, u64)]) {
	(sig::SIG_AT, sig::SIGS)
}

/// The PAL level word (boot data; `addrs::LEVEL` users read it through `va`).
pub const LEVEL_PAL: u32 = 0x1a7a78;

/// `pal` on the disc that runs, in the overlay now in RAM. PAL: `pal` unchanged.
#[inline]
#[track_caller]
pub fn va<T: Addr>(pal: T) -> T {
	if !usa() {
		return pal;
	}
	pal.with_u32(traced(scope(), pal.to_u32(), Location::caller()))
}

/// `pal` on the disc that runs, in level `level`'s overlay (whatever is in RAM now). PAL: `pal` unchanged.
#[inline]
#[track_caller]
pub fn va_level(level: usize, pal: u32) -> u32 {
	if !usa() {
		return pal;
	}
	let sc = if level < map::NSCOPES { level as u8 } else { SCOPE_BOOT };
	traced(sc, pal, Location::caller())
}

/// The table of the disc that runs: `pal` or its USA twin.
#[inline]
pub fn pick<T: ?Sized>(pal: &'static T, usa_twin: &'static T) -> &'static T {
	if usa() { usa_twin } else { pal }
}

fn traced(sc: u8, pal: u32, at: &'static Location<'static>) -> u32 {
	let (u, known) = lookup(sc, pal);
	if !known {
		miss_once(sc, pal, at);
	}
	u
}

/// USA address of `pal` in scope `sc` (no log): point rows first, then the per-level rows, then the delta runs.
pub fn map_in(sc: u8, pal: u32) -> u32 {
	lookup(sc, pal).0
}

/// (USA address, known): `known` is false where no row and no run covers `pal` (then `pal` is returned).
pub fn lookup(sc: u8, pal: u32) -> (u32, bool) {
	let hi = pal & !0x01ff_ffff;
	let a = pal & 0x01ff_ffff;
	if a < 0x10_0000 {
		return (pal, true); // kernel, scratchpad mirrors and the low RAM the game never moves
	}
	if let Ok(i) = map::POINTS.binary_search_by_key(&a, |r| r.0) {
		return (hi | map::POINTS[i].1, true);
	}
	if let Ok(i) = map::PER.binary_search_by_key(&a, |r| r.0) {
		let row = &map::PER[i].1;
		let v = row[(sc as usize).min(map::NSCOPES)];
		if v != 0 {
			return (hi | v, true);
		}
	}
	// (NOT_ADDR is the unit test's list of literals that are no address: never passed here, so not consulted.)
	// Below OVL_LO: RES_SEGS (the delta most levels agree on: one place per disc), then BOOT_SEGS (the boot ELF's coarse runs);
	// overlay addresses: the scope's LEVEL_SEGS (BOOT_SEGS in the boot scope). (corrected 2026-11-28: the comment said boot
	// addresses also try the level's own runs; the code never did.)
	let level = (sc as usize) < map::NSCOPES;
	let order: [&[(u32, u32, i32)]; 2] =
		if a >= map::OVL_LO { [if level { map::LEVEL_SEGS[sc as usize] } else { map::BOOT_SEGS }, &[]] } else { [map::RES_SEGS, map::BOOT_SEGS] };
	for segs in order {
		if let Some(u) = in_segs(segs, a) {
			return (hi | u, true);
		}
	}
	(pal, false)
}

fn in_segs(segs: &[(u32, u32, i32)], a: u32) -> Option<u32> {
	let i = segs.partition_point(|s| s.0 <= a);
	(i > 0 && a < segs[i - 1].1).then(|| (a as i64 + segs[i - 1].2 as i64) as u32)
}

/// The PAL address of `a`, an address on the disc that runs, in the overlay now in RAM (the inverse of `va`; for matching
/// RAM pointers against PAL constants). PAL: `a` unchanged.
pub fn unva(a: u32) -> u32 {
	if !usa() {
		return a;
	}
	unva_in(scope(), a)
}

/// [b71 A, review m1] The inverse of `map_in(sc, ..)`: a PAL address that `lookup` takes to `a` (point rows, the scope's
/// per-level rows, then the runs `lookup` uses: the scope's LEVEL_SEGS, RES_SEGS, BOOT_SEGS); each candidate is accepted only
/// if it maps back to `a`. `a` unchanged where none does.
pub fn unva_in(sc: u8, a: u32) -> u32 {
	let (hi, x) = (a & !0x01ff_ffff, a & 0x01ff_ffff);
	if x < 0x10_0000 {
		return a;
	}
	let s = (sc as usize).min(map::NSCOPES);
	let level: &[(u32, u32, i32)] = if s < map::NSCOPES { map::LEVEL_SEGS[s] } else { &[] };
	let points = map::POINTS.iter().filter(|r| r.1 == x).map(|r| r.0);
	let per = map::PER.iter().filter(|r| r.1[s] == x).map(|r| r.0);
	let runs = [level, map::RES_SEGS, map::BOOT_SEGS].into_iter().flatten().filter_map(|r| {
		let p = (x as i64 - r.2 as i64) as u32;
		(r.0..r.1).contains(&p).then_some(p)
	});
	points.chain(per).chain(runs).find(|&p| lookup(sc, p) == (x, true)).map_or(a, |p| hi | p)
}

fn miss_once(sc: u8, pal: u32, at: &'static Location<'static>) {
	// [b71 A, review m2] Repeat misses (a per-field read of an address without a USA place) are answered lock-free by an
	// open-addressing set of the logged keys; the mutex is taken only for a key not logged yet, never once 256 are logged.
	const SLOTS: usize = 512;
	static KEYS: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
	static FULL: AtomicBool = AtomicBool::new(false);
	static ADD: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
	let key = 1 << 63 | (sc as u64) << 32 | pal as u64;
	let start = (key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 55) as usize % SLOTS;
	// The slot of `key`, or the first empty slot of its probe run (None: the set is full and holds no `key`).
	let probe = || (0..SLOTS).map(|k| (start + k) % SLOTS).find(|&i| matches!(KEYS[i].load(Ordering::Acquire), 0) || KEYS[i].load(Ordering::Acquire) == key);
	let seen = |i: Option<usize>| i.is_none_or(|i| KEYS[i].load(Ordering::Acquire) == key);
	if FULL.load(Ordering::Relaxed) || seen(probe()) {
		return;
	}
	let mut n = ADD.lock().unwrap_or_else(|e| e.into_inner());
	let i = probe();
	if seen(i) || *n >= 256 {
		FULL.store(*n >= 256, Ordering::Relaxed);
		return;
	}
	KEYS[i.unwrap()].store(key, Ordering::Release);
	*n += 1;
	eprintln!("rac2 usa: address {pal:#x} has no USA place in scope {sc} ({}:{}): left as PAL", at.file(), at.line());
}

/// A hook / gate that could not bind on this disc: logged once per session and name (the only sign in a player's log).
pub fn hook_missing(name: &str) {
	static SEEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
	let mut s = SEEN.lock().unwrap_or_else(|e| e.into_inner());
	if !s.iter().any(|n| n == name) {
		s.push(name.to_string());
		eprintln!("rac2: hook {name} is not installed on {} (no matching code): its PC feature stays off", ee_oracle::ver::disc().serial());
	}
}

#[cfg(test)]
pub(crate) mod tests {
	thread_local! {
		pub(crate) static FORCE_USA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
	}
	/// Runs `f` as if the USA disc ran (this thread only).
	pub(crate) fn as_usa<R>(f: impl FnOnce() -> R) -> R {
		FORCE_USA.with(|c| c.set(true));
		let r = f();
		FORCE_USA.with(|c| c.set(false));
		r
	}

	#[test]
	fn pal_is_identity() {
		for a in [0x1a7a78u32, 0x26e780, 0x3e6400, 0x850000, 0x2000_0000 | 0x1a7a78] {
			assert_eq!(super::va(a), a);
			assert_eq!(super::va_level(5, a), a);
			assert_eq!(super::unva(a), a);
		}
	}

	/// [b71 A] unva_in gives a PAL address that maps back, for every point row and the ends of every run, in every scope.
	#[test]
	fn unva_round_trip() {
		use super::{lookup, map, unva_in};
		for sc in 0..=map::NSCOPES as u8 {
			let lv: &[(u32, u32, i32)] = if (sc as usize) < map::NSCOPES { map::LEVEL_SEGS[sc as usize] } else { &[] };
			let runs = [lv, map::RES_SEGS, map::BOOT_SEGS].into_iter().flatten().flat_map(|r| [r.0 & !3, (r.1 - 1) & !3]);
			for p in map::POINTS.iter().map(|r| r.0).chain(runs).filter(|&p| p >= 0x10_0000) {
				let (u, known) = lookup(sc, p);
				if known {
					assert_eq!(lookup(sc, unva_in(sc, u)), (u, true), "scope {sc}: {p:#x} -> {u:#x}");
				}
			}
		}
	}

	#[test]
	fn tables_are_sorted() {
		use super::map;
		assert!(map::POINTS.windows(2).all(|w| w[0].0 < w[1].0));
		assert!(map::PER.windows(2).all(|w| w[0].0 < w[1].0));
		assert!(map::NOT_ADDR.windows(2).all(|w| w[0] < w[1]));
		for s in [map::BOOT_SEGS, map::RES_SEGS].into_iter().chain(map::LEVEL_SEGS.iter().copied()) {
			assert!(s.windows(2).all(|w| w[0].1 <= w[1].0) && s.iter().all(|r| r.0 < r.1));
		}
	}

	#[test]
	fn usa_maps_the_level_word_and_keeps_mirror_bits() {
		as_usa(|| {
			let l = super::map_in(super::SCOPE_BOOT, super::LEVEL_PAL);
			assert_eq!(super::va(0x2000_0000u32 | super::LEVEL_PAL), 0x2000_0000 | l);
			assert_eq!(super::unva(l), super::LEVEL_PAL);
		});
	}
}
