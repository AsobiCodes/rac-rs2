//! [b70 U2] The R&C2 disc translation: every PAL (SCES-51607) RAM / code address of the pack goes through `va` (the overlay
//! now in RAM) or `va_level` (a given level's overlay). PAL returns every address unchanged, so the PAL game's behaviour and
//! RAM hashes do not move. USA (SCUS-97268 v2.00, `ee_oracle::ver::rc2_usa`) reads the generated table `disc_usa_map.rs`
//! (b70/u2/gen_disc_usa.py from rac2/usa/out: the address rows the pack uses, the per-level rows, the PAL -> USA delta runs
//! per scope, and the verdicts on literals that are not addresses). R&C1's layer (rac1/retail/disc.rs) has the same shape.
//! Hook specs (masked reloc hashes) carry masks proven on both discs (b70/u2/relocs.py); a hook that cannot bind on USA is
//! logged once per session (`hook_missing`).
use super::disc_jp_map as jmap;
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

/// [J2D] The R&C2 JAPAN disc (SCPS-15056) runs: USA's build line, its own addresses (`disc_jp_map`).
#[inline]
pub fn jp() -> bool {
	#[cfg(test)]
	if tests::FORCE_JP.with(|f| f.get()) {
		return true;
	}
	ee_oracle::ver::rc2_jp()
}

/// [J2D] An NTSC disc of USA's build line runs (USA or JP): 208-row half screen, 29.97 fps movies, NTSC timing.
#[inline]
pub fn ntsc_line() -> bool {
	usa() || jp()
}

/// [J2D] The disc that runs keeps its addresses elsewhere than PAL (USA or JP): `va` translates.
#[inline]
pub fn moved() -> bool {
	usa() || jp()
}

pub use rac_engine::disc_map::Addr;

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
#[path = "disc_jp_sig.rs"]
mod sig_jp;

/// USA: names the overlay that IS in RAM as the scope of `va` (called before and after every field; PAL: nothing).
/// [b74 A, b71 handoff A M3] Not the level word: retail writes it when a load BEGINS, while the departed level's image keeps
/// running through the whole ship flight (3-4 segments of ~180 fields) and the loader replaces the overlay only at its end.
/// The overlay is told by its code signature (`scope_of`); RAC2_LOG prints each change with the field and the level word.
pub fn rescope(ram: &[u8]) {
	if !moved() {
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
			let disc = if jp() { "jp" } else { "usa" }; // [J2W] REVIEW_B n2
			eprintln!("rac2 {disc}: address scope {cur} -> {sc} at field {field} (level word {})", level as i32);
		}
	}
}

/// The scope of the overlay in `ram`: the image whose signature window (`sig::SIG_AT`, 8 code words) is there (a level, or
/// `SCOPE_BOOT` for the boot ELF and the front end after Quit Game). No image (a load writing the window): the current scope
/// `cur` stays, unless the level word `level` names no level (the title's -1) - then the boot ELF's scope.
pub(crate) fn scope_of(ram: &[u8], level: u32, cur: u8) -> u8 {
	let (at, sigs) = if jp() { (sig_jp::SIG_AT, sig_jp::SIGS) } else { (sig::SIG_AT, sig::SIGS) };
	let hit = rac_engine::disc_map::signature(ram, at).and_then(|h| sigs.iter().find(|r| r.1 == h));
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
	if !moved() {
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
	rac_engine::disc_map::address(pal, moved(), |key, at| traced(scope(), key, at))
}

/// [J2W] REVIEW_B m1: `va` for a WRITE. None on JP where the JP map has no place for `pal` (`va` would give `DEAD_JP`, the EE
/// kernel area): the caller skips the write. PAL / USA: always `Some(va(pal))` (USA keeps `va`'s unchanged-address fallback).
#[inline]
#[track_caller]
pub fn va_known(pal: u32) -> Option<u32> {
	if !jp() {
		return Some(va(pal));
	}
	let sc = scope();
	let (a, known) = lookup(sc, pal);
	if !known {
		miss_once(sc, pal, Location::caller());
	}
	known.then_some(a)
}

/// `pal` on the disc that runs, in level `level`'s overlay (whatever is in RAM now). PAL: `pal` unchanged.
#[inline]
#[track_caller]
pub fn va_level(level: usize, pal: u32) -> u32 {
	if !moved() {
		return pal;
	}
	let sc = if level < map::NSCOPES { level as u8 } else { SCOPE_BOOT };
	traced(sc, pal, Location::caller())
}

/// [J2D] The table of the disc that runs: `pal`, its USA twin or its JAPAN twin.
#[inline]
pub fn pick3<T: ?Sized>(pal: &'static T, usa_twin: &'static T, jp_twin: &'static T) -> &'static T {
	if jp() { jp_twin } else if usa() { usa_twin } else { pal }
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

/// (address on the disc that runs, known): USA `known` is false where no row and no run covers `pal` (then `pal` is
/// returned); JP: `lookup_jp`.
pub fn lookup(sc: u8, pal: u32) -> (u32, bool) {
	if jp() { lookup_jp(sc, pal) } else { lookup_usa(sc, pal) }
}

/// [J2D] JP has no place for this PAL address: the feature that reads it is off on JP (never a game address [I]).
pub const DEAD_JP: u32 = 0;

/// [J2D] (JP address, known): JP point rows (PAL keys), the JP per-scope rows (refvote / matcher winners), else the USA
/// address moved by the USA -> JP runs (`jp_of_usa`: boot scope BOOT then RES; level scope the level's then RES). No place: `DEAD_JP`.
pub fn lookup_jp(sc: u8, pal: u32) -> (u32, bool) {
	let hi = pal & !0x01ff_ffff;
	let a = pal & 0x01ff_ffff;
	if a < 0x10_0000 {
		return (pal, true);
	}
	if let Ok(i) = jmap::POINTS.binary_search_by_key(&a, |r| r.0) {
		return (hi | jmap::POINTS[i].1, true);
	}
	let s = (sc as usize).min(map::NSCOPES);
	if let Ok(i) = jmap::PER.binary_search_by_key(&a, |r| r.0) {
		let v = jmap::PER[i].1[s];
		if v != 0 {
			return (hi | v, true);
		}
	}
	let (u, known) = lookup_usa(sc, a);
	if !known {
		return (hi | DEAD_JP, false);
	}
	match jp_of_usa(s, u) {
		Some(j) => (hi | j, true),
		None => (hi | DEAD_JP, false),
	}
}

/// [J2D] The JP address of USA address `u` in scope `s` (`SCOPE_BOOT` = `map::NSCOPES`) by the USA -> JP runs: boot scope = the
/// boot ELF's runs, then RES; level scope = [J2W] REVIEW_B M4: the level's OWN runs first, then RES (the delta most level scopes
/// agree on fills the gaps only: where a level's run disagrees with RES, e.g. the level records at 0x1b1600.. (L1 -0x80 where RES
/// says -0x40, L0 / L4 / L5 / L10 +0), the level's measured run is that level's layout; the USA lookup puts the level's runs first
/// for overlay addresses the same way). None = no run.
pub(crate) fn jp_of_usa(s: usize, u: u32) -> Option<u32> {
	if u < 0x10_0000 {
		return Some(u);
	}
	let order: [&[(u32, u32, i32)]; 2] = if s < map::NSCOPES { [jmap::LEVEL_SEGS[s], jmap::RES_SEGS] } else { [jmap::BOOT_SEGS, jmap::RES_SEGS] };
	order.into_iter().find_map(|segs| in_segs(segs, u))
}

/// (USA address, known): `known` is false where no row and no run covers `pal` (then `pal` is returned).
pub fn lookup_usa(sc: u8, pal: u32) -> (u32, bool) {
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
	if !moved() {
		return a;
	}
	unva_in(scope(), a)
}

/// [b71 A, review m1] The inverse of `map_in(sc, ..)`: a PAL address that `lookup` takes to `a` (point rows, the scope's
/// per-level rows, then the runs `lookup` uses: the scope's LEVEL_SEGS, RES_SEGS, BOOT_SEGS); each candidate is accepted only
/// if it maps back to `a`. `a` unchanged where none does.
pub fn unva_in(sc: u8, a: u32) -> u32 {
	if jp() {
		return unva_jp(sc, a);
	}
	unva_usa_in(sc, a)
}

/// [J2D] The inverse of `lookup_jp`: JP point / per-scope rows, else the USA address the JP runs (or no run) give, taken to
/// PAL by `unva_usa_in`; each candidate is accepted only if it maps back to `a`.
fn unva_jp(sc: u8, a: u32) -> u32 {
	let (hi, x) = (a & !0x01ff_ffff, a & 0x01ff_ffff);
	if x < 0x10_0000 {
		return a;
	}
	let s = (sc as usize).min(map::NSCOPES);
	let level: &[(u32, u32, i32)] = if s < map::NSCOPES { jmap::LEVEL_SEGS[s] } else { &[] };
	let points = jmap::POINTS.iter().filter(|r| r.1 == x).map(|r| r.0);
	let per = jmap::PER.iter().filter(|r| r.1[s] == x).map(|r| r.0);
	let usas = [level, jmap::RES_SEGS, jmap::BOOT_SEGS].into_iter().flatten().filter_map(|r| {
		let u = (x as i64 - r.2 as i64) as u32;
		(r.0..r.1).contains(&u).then_some(u)
	});
	let runs = usas.map(|u| unva_usa_in(sc, u));
	points.chain(per).chain(runs).find(|&p| lookup_jp(sc, p) == (x, true)).map_or(a, |p| hi | p)
}

fn unva_usa_in(sc: u8, a: u32) -> u32 {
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
	points.chain(per).chain(runs).find(|&p| lookup_usa(sc, p) == (x, true)).map_or(a, |p| hi | p)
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
	let (disc, then) = if jp() { ("JP", "dead (feature off)") } else { ("USA", "left as PAL") };
	eprintln!("rac2 {}: address {pal:#x} has no {disc} place in scope {sc} ({}:{}): {then}", disc.to_lowercase(), at.file(), at.line());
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
		pub(crate) static FORCE_JP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
	}
	/// [J2D] Runs `f` as if the JAPAN disc ran (this thread only).
	pub(crate) fn as_jp<R>(f: impl FnOnce() -> R) -> R {
		FORCE_JP.with(|c| c.set(true));
		let r = f();
		FORCE_JP.with(|c| c.set(false));
		r
	}

	/// [J2D] The JP tables are sorted; the level word is 0x1a79f8 on JP in every scope and maps back.
	#[test]
	fn jp_tables_and_level_word() {
		use super::jmap;
		assert!(jmap::POINTS.windows(2).all(|w| w[0].0 < w[1].0));
		assert!(jmap::PER.windows(2).all(|w| w[0].0 < w[1].0));
		for s in [jmap::BOOT_SEGS, jmap::RES_SEGS].into_iter().chain(jmap::LEVEL_SEGS.iter().copied()) {
			assert!(s.windows(2).all(|w| w[0].1 <= w[1].0) && s.iter().all(|r| r.0 < r.1));
		}
		as_jp(|| {
			assert!(super::jp() && super::moved() && super::ntsc_line() && !super::usa());
			for sc in 0..=super::map::NSCOPES as u8 {
				assert_eq!(super::map_in(sc, super::LEVEL_PAL), 0x1a79f8, "scope {sc}");
				assert_eq!(super::unva_in(sc, 0x1a79f8), super::LEVEL_PAL, "scope {sc}");
			}
			assert_eq!(super::va(0x2000_0000u32 | super::LEVEL_PAL), 0x2000_0000 | 0x1a79f8);
		});
	}

	/// [JP] The aim vector the JP aim producer writes: it builds the hero frame at 0x18a550 (`lui 0x19; addiu -0x5ab0`) and stores the
	/// aim 0x30 above it [C: JP copies of aim_hero_{a,b}_jp], = 0x18a580 as on USA; the slot word as USA too.
	#[test]
	fn jp_aim_vector_is_the_producers() {
		for sc in 0..=super::map::NSCOPES as u8 {
			assert_eq!(as_jp(|| super::lookup(sc, crate::aim_shot::AIM_VEC)), (0x18a580, true), "scope {sc}");
			assert_eq!(as_jp(|| super::lookup(sc, crate::aim_shot::ITEM)), (0x18c104, true), "scope {sc}");
		}
	}

	/// [ADDR3] JP cells the USA chain answered wrong (disc_usa_map is off there in that scope), now from the audit's PAL votes
	/// (rc2/out/audit/proof_final.tsv, rc2/handoff_ADDR3.md): PAL direct votes, else the PAL bracket (same delta both sides).
	#[test]
	fn jp_cells_from_the_pal_votes() {
		let b = super::SCOPE_BOOT;
		for (sc, pal, jp, why) in [
			(b, 0x1b1680u32, 0x1b1580u32, "next level word (PAL 20/20 votes; = oracle NEXT_LEVEL_JP)"),
			(b, 0x1a8b30, 0x1a8a80, "front-end word below the post-quit copy (PAL 1/1, -176)"),
			(b, 0x1a8b40, 0x1a8a90, "its neighbour (PAL bracket 0x1a8b38..0x1a8b50, -176)"),
			(b, 0x1b1504, 0x1b1404, "boot bank word (PAL 4/4)"),
			(b, 0x1b888c, 0x1b878c, "subtitle script pointer (PAL bracket 0x1b8874..0x1b8890, -256)"),
			(b, 0x1f2740, 0x1f6640, "title block (PAL bracket 0x1f26d0..0x1f2840, +0x3f00)"),
			(0, 0x1b1944, 0x1b18c4, "level 0 bank word (PAL 7/7)"),
			(1, 0x1b1584, 0x1b14e4, "level 1 (PAL bracket 0x1b1580..0x1b1598, -160)"),
			(4, 0x1b1d20, 0x1b1c70, "level 4 (PAL 1/1)"),
		] {
			assert_eq!(as_jp(|| super::lookup(sc, pal)).0, jp, "scope {sc} PAL {pal:#x}: {why}");
		}
	}

	/// [J2D] JP: every per-scope row and the ends of the JP runs map back through unva_in.
	#[test]
	fn jp_unva_round_trip() {
		use super::{jmap, lookup, unva_in};
		as_jp(|| {
			for sc in 0..=super::map::NSCOPES as u8 {
				for p in jmap::PER.iter().map(|r| r.0).chain(jmap::POINTS.iter().map(|r| r.0)) {
					let (j, known) = lookup(sc, p);
					if known && j >= 0x10_0000 {
						assert_eq!(lookup(sc, unva_in(sc, j)), (j, true), "scope {sc}: {p:#x} -> {j:#x}");
					}
				}
			}
		});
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

	/// [J2W] REVIEW_B M4: in a level scope the level's own USA -> JP runs win over RES where both cover an address (the review's
	/// examples at the level records 0x1b1600..0x1b1f00), RES fills the gaps; the boot scope keeps BOOT then RES.
	#[test]
	fn jp_level_runs_win_over_res() {
		use super::{in_segs, jmap, jp_of_usa, map};
		for (s, u) in [(1usize, 0x1b1e00u32), (0, 0x1b1700), (4, 0x1b1d80), (5, 0x1b1d00), (10, 0x1b1d00)] {
			let own = in_segs(jmap::LEVEL_SEGS[s], u).expect("the level has its own run there");
			assert_eq!(jp_of_usa(s, u), Some(own), "level {s} at {u:#x}");
			assert_ne!(in_segs(jmap::RES_SEGS, u), Some(own), "level {s} at {u:#x}: the review's conflict is in the table");
		}
		for s in 0..map::NSCOPES {
			for &(lo, hi, d) in jmap::LEVEL_SEGS[s] {
				for u in [lo, hi - 1].into_iter().filter(|&u| u >= 0x10_0000) {
					assert_eq!(jp_of_usa(s, u), Some((u as i64 + d as i64) as u32), "level {s} at {u:#x}");
				}
			}
			for &(lo, _, d) in jmap::RES_SEGS {
				if in_segs(jmap::LEVEL_SEGS[s], lo).is_none() && lo >= 0x10_0000 {
					assert_eq!(jp_of_usa(s, lo), Some((lo as i64 + d as i64) as u32), "RES fills level {s}'s gap at {lo:#x}");
				}
			}
		}
		for &(lo, _, d) in jmap::BOOT_SEGS.iter().filter(|r| r.0 >= 0x10_0000) {
			assert_eq!(jp_of_usa(map::NSCOPES, lo), Some((lo as i64 + d as i64) as u32), "boot scope at {lo:#x}");
		}
	}

	/// [J2W] REVIEW_B m1 / M3: the constants the pack WRITES (`va_known`: 16:9, Subtitles, the hero aim vector) and the movie's reads
	/// (language, screen height) have a JP place in every scope; an address with no JP place gives no write address. PAL: unchanged.
	#[test]
	fn jp_written_constants_have_a_place() {
		use crate::addrs::{LANG, SCREEN_H, SUBS_ON, WIDE};
		let all = [WIDE, SUBS_ON, crate::aim_shot::AIM_VEC, LANG, SCREEN_H];
		for a in all {
			assert_eq!(super::va_known(a), Some(a), "PAL {a:#x}");
		}
		as_jp(|| {
			for a in all {
				for sc in 0..=super::map::NSCOPES as u8 {
					let (j, known) = super::lookup(sc, a);
					assert!(known && j != super::DEAD_JP, "PAL {a:#x} has no JP place in scope {sc}");
				}
			}
			let dead = (0x1fe_0000u32..0x200_0000).step_by(0x100).find(|&a| (0..=super::map::NSCOPES as u8).all(|sc| !super::lookup(sc, a).1));
			if let Some(a) = dead {
				assert_eq!(super::va_known(a), None, "{a:#x}: no JP place, no write");
			}
		});
	}

	/// [J2W] REVIEW_B m2: on JP the post-Quit-Game front end's window names the boot scope, whatever the level word says.
	#[test]
	fn jp_quit_front_end_is_the_boot_scope() {
		let words: [u32; 8] = [0x3c06001a, 0x90c67a3a, 0x3c05001b, 0x0240202d, 0x0c04576a, 0x24a5e680, 0x8f91eaa0, 0x3c0200ff];
		let at = super::sig_jp::SIG_AT as usize;
		let mut ram = vec![0u8; at + 32];
		for (k, w) in words.iter().enumerate() {
			ram[at + 4 * k..at + 4 * k + 4].copy_from_slice(&w.to_le_bytes());
		}
		as_jp(|| {
			assert_eq!(super::scope_of(&ram, 3, 3), super::SCOPE_BOOT, "the departed level 3's scope does not stay");
			assert_eq!(super::scope_of(&ram, 0, 0), super::SCOPE_BOOT);
		});
		let rows = super::sig_jp::SIGS;
		assert!(rows.iter().enumerate().all(|(i, a)| rows[i + 1..].iter().all(|b| a.1 != b.1)), "pairwise different");
	}
}
