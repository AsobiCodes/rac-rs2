//! [b105 AMR2] R&C2's side of the mod host call `omni.spawn_like` (ABI 1.8, engine `omni::spawn`): a full copy of a live enemy, made
//! by the level's own spawn function, for Arsenal Mastery 2016's "Enemies x2 / x4". Facts: `notes_omni_spawn.md`.
//!
//! Per level the moby engine is a twin of the boot ELF's (other addresses, same code shape), so nothing here holds an address: the
//! level's spawn function is found by its code words AND by the moby table cells it loads (`omni_dyn::pool_cells`), its init is the
//! `jal` inside it, init's class tables its `lui` / `addiu` pairs, the frame word and the free count are its own `lui` / `lw` pairs,
//! and the transform update + cell filing (boot FUN_002a1928) by its first ten code words, which hold no address. That shape was found
//! once per level on one bank state of each of the 17 levels the bank has (0..12, 22, 24, 25, 26; `b105\AMR2b\fnd.py`); the USA disc
//! runs the same compile (other globals).
//!
//! A copy (`spawn_like`):
//! - admitted: a live record of the table (state < 0x80), class header +0x46 == 5 (enemy), running its class's update function (+0x64
//!   == upd[map[class]], the tables read from init's code: `init_tables`; a death piece / part runs another one and deletes itself),
//!   group +0x21 0xff or a group the level loaded
//!   (`group_ok`; a squad member's copy keeps its group byte and is not added to the list: [b108 C4] `omni_spawn_chain` puts it on
//!   retail's per-frame update chain, which lists group members only from the list), +0xb1 & 0x80 clear (no set piece), not a
//!   copy, full health (damage record = word at the pvar, when +0x34 & 0x20; i16 +4) <= `BOSS_HP`, no live moby whose owner link
//!   +0xb8 names it (spawners, part owners) and its own +0xb8 not naming a live moby (wave managers, spawners, part owners; a dead
//!   owner is no tie), a pvar of known size (pool child 0x80; placed: the gap to the next placed pvar, they lie in moby order without
//!   gaps) of at most `MAX_K` pool pvars, and `KEEP_FREE` pool slots still free after the copy.
//! - made: a run of k free pool slots (k = pvar size / 0x80) is picked; the free slots before it are fenced (their free stamp +0xa0 set
//!   to the highest value, so spawn passes them; put back after) and the level's spawn(class) takes the first slot of the run; slots 2..k
//!   are held (state 0xfe, stamp `held_stamp(copy)`: never due, so spawn skips them, and it names the copy that holds them) so the
//!   copy's pvar can run over their pvar blocks, and taken off retail's free count; the tail marker moves after the run when the run
//!   reached it.
//! - filled: the original's record over the slot's EXCEPT the words the slot owns (+0x28 update link, +0x68 pvar, +0xa0 free stamp,
//!   +0xa4 cell key 0x80807f7f = in no cell, +0xa8 byte + class, +0xac index); +0xb0 = 0xff, +0xb2 = -1 (uid -1: the kill function
//!   returns at once, so no kill record and no reward; the hook point `rac2.omni.enemy.kill` still fires); the pvar copied with every
//!   word that points into the original's pvar or record moved to the copy's; the place (+0x10) when the mod gave one; then the level's
//!   transform update runs on the copy with init's +0x98 (`filing_word`), which computes its cell key and files it (a copy that took the
//!   original's key would never be filed: OpenRAC 1.25's copies never woke; one that took the original's +0x98 = 0 was not filed either:
//!   build 105), and the copy gets the original's +0x98 back.
//! `tick`: a held slot whose stamp names no live copy covering it (the copy was killed / deleted, or a quick load restored slots this
//! table never made) is given back (stamp 0, free count + 1). Before the first copy of the session it reads and writes nothing (the
//! RAM-hash rule).
//!
//! Known limits: copies drop no bolts (uid -1); held slots restored by a quick load made in an EARLIER session stay held until a death
//! or level load rebuilds the pool (the sweep starts with the first copy of a session); a copy of a pool child keeps its owner link
//! +0xb8 only when that owner is dead (a live owner counts its children's deaths: Maktar 0x400908 adds 1 to a per-class word of the
//! owner's pvar, so a copy would count as one more death; with the link cleared it would write through the word at RAM 0x68 [C]).

use ee_oracle::cpu::Cpu;
use rac_engine::omni::host::HostState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const REC: u32 = 0x100;
const PV: u32 = 0x80;
/// The largest pvar a copy takes, in pool pvar blocks (0x800 bytes).
const MAX_K: u32 = 16;
/// Pool slots left free after a copy (bolts, shots and sparks also come from the pool): retail's own low-pool line. [C boot SCES_516.07]
/// the kill function FUN_002a7650 sets its fewer-drops flag when the free count is `< 100`, and the debris spawner FUN_00313538 makes
/// 4 / 3 / 2 / 1 pieces at a free count >= 251 / 201 / 151 / > 100 and none at <= 100; so a copy never takes the pool below 100.
const KEEP_FREE: u32 = 100;
/// Full health above this = a boss (R&C2's enemies have 4..12, `drops.luau`).
const BOSS_HP: i16 = 60;
/// Code range scanned for the level's moby engine.
const CODE: std::ops::Range<u32> = 0x10_0000..0x60_0000;
/// The first ten words of the transform update + cell filing (boot FUN_002a1928; no address in them).
const XFORM: [u32; 10] = [0x8085_0020, 0x9488_0034, 0x04a0_003d, 0xcc80_00f0, 0x8c82_0024, 0x2099_0000, 0x3107_8000, 0x9324_0042, 0x3106_0100, 0x9325_0043];
/// The cell key of a moby in no cell (init's +0xa4..+0xa7).
const NO_CELL: u32 = 0x8080_7f7f;
const STAMP_MAX: u32 = u32::MAX;
/// A failed scan is asked again only after this long (the level's code may still be loading; no full scan per call: RV105 S2 m1).
const RETRY: Duration = Duration::from_secs(5);

/// The free stamp of a slot held by the copy at `copy`: 0xfe000000 | the copy's record address. Spawn takes a slot only when its u32
/// stamp <= the frame word (`sltu`, b105 AMR2b), so this is never due (2^32 - 2^25 frames = over two years at 60 per second); bits
/// 21..24 are 0, so it is never STAMP_MAX (the fence), and it names the copy (RV105 S2 m3, as R&C1's `held_stamp`). The address is kept
/// in 16-byte units: R&C2's records start at 0x..80 (Aranos 0x1964480), so a 0x100 mask named the record before (RV106 B1).
pub fn held_stamp(copy: u32) -> u32 {
	0xfe00_0000 | ((copy & 0x01ff_fff0) >> 4)
}

/// The copy a held stamp names.
pub fn stamp_owner(stamp: u32) -> Option<u32> {
	(stamp & 0xffe0_0000 == 0xfe00_0000).then_some((stamp & 0x001f_ffff) << 4)
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn rd8(ram: &[u8], a: u32) -> u8 {
	ram.get((a & 0x01ff_ffff) as usize).copied().unwrap_or(0)
}
fn wr32(ram: &mut [u8], a: u32, v: u32) {
	let a = (a & 0x01ff_ffff) as usize;
	if let Some(b) = ram.get_mut(a..a + 4) {
		b.copy_from_slice(&v.to_le_bytes());
	}
}
fn wr8(ram: &mut [u8], a: u32, v: u8) {
	if let Some(b) = ram.get_mut((a & 0x01ff_ffff) as usize) {
		*b = v;
	}
}

/// `lui r, hi` + `lw/addiu r, lo(r)` = hi << 16 + sign-extended lo.
fn hilo(lui: u32, lo: u32) -> u32 {
	((lui & 0xffff) << 16).wrapping_add(lo as u16 as i16 as i32 as u32)
}

/// The level's moby engine (RAM addresses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fns {
	pub spawn: u32,
	pub init: u32,
	pub xform: u32,
	/// The frame word spawn compares the free stamps with, and the free count it decrements.
	pub frame: u32,
	pub free: u32,
	/// Init's class tables (`init_tables`): class -> index bytes, index -> update function words.
	pub map: u32,
	pub upd: u32,
}

/// How far into init its class tables are looked for (Aranos: the `sw a0, 0x64(s1)` is word 72).
const INIT_WORDS: u32 = 0x80;

/// Retail init's class tables (map, upd): init sets the record's update function +0x64 = upd[map[class]]. map = the `lui v0` /
/// `addiu v0, v0, lo` pair followed by `addu v0, s0, v0` (s0 = class) and `lbu v1, 0(v0)`; upd = the last `addiu v0, v0, lo` (with
/// its `lui v0`) before `sw a0, 0x64(s1)`. None when init does not have that shape (then no copy is made on the level).
/// [C PAL Aranos init 0x3120a8: map 0x1da8a0, upd 0x1da300; USA level 17 init 0x311f18 (crate r2l17_07): the same words, map 0x1db460,
/// upd 0x1db0c0; the census of a quarter of the fg1 bank, b107 C4 `updcensus.py`: every placed live enemy runs upd[map[class]]]
pub fn init_tables(w: impl Fn(u32) -> Option<u32>, init: u32) -> Option<(u32, u32)> {
	let k = |i: u32| w(init + 4 * i);
	let is = |i: u32, hi16: u32| k(i).is_some_and(|v| v >> 16 == hi16);
	// the `lui v0` 1..=n words before word i, combined with word i's lo half
	let lui_before = |i: u32, n: u32| (1..=n.min(i)).map(|d| i - d).find(|&j| is(j, 0x3c02)).and_then(|j| Some(hilo(k(j)?, k(i)?)));
	let mut map = None;
	for i in 0..INIT_WORDS {
		let v = k(i)?;
		if map.is_none() && v >> 16 == 0x2442 && k(i + 2) == Some(0x0202_1021) && (3..=4).any(|d| k(i + d) == Some(0x9043_0000)) {
			map = lui_before(i, 3);
		}
		if v == 0xae24_0064 {
			let j = (1..=10.min(i)).map(|d| i - d).find(|&j| is(j, 0x2442))?;
			return Some((map?, lui_before(j, 5)?));
		}
	}
	None
}

/// The update function init gives `class`: upd[map[class]] [C].
pub fn class_update(ram: &[u8], map: u32, upd: u32, class: u16) -> Option<u32> {
	rd32(ram, upd + 4 * rd8(ram, map + class as u32) as u32)
}

/// The spawn function at `a` when its code has spawn's shape and loads the table cells at `cells` (+8 pool end, +4 pool start):
/// (frame word, init, free count). [C Aranos 0x311fb0, boot FUN_0029f968; the same words on all 17 bank levels]
pub fn spawn_at(w: impl Fn(u32) -> Option<u32>, a: u32, cells: u32) -> Option<(u32, u32, u32)> {
	let k = |i: u32| w(a + 4 * i);
	let op = |i: u32, hi16: u32| k(i).filter(|v| v >> 16 == hi16);
	(k(0)? == 0x27bd_fff0).then_some(())?;
	(hilo(op(1, 0x3c02)?, op(2, 0x8c42)?) == cells + 8).then_some(())?;
	(k(3)? == 0xffb0_0000 && k(4)? == 0x0080_302d).then_some(())?;
	(hilo(op(5, 0x3c10)?, op(6, 0x8e10)?) == cells + 4).then_some(())?;
	(k(7)? == 0x0040_282d && k(9)? >> 16 == 0x1040 && k(12)? == 0x9204_0020 && k(14)? == 0x2c82_00fe).then_some(())?;
	let frame = hilo(op(17, 0x3c02)?, op(18, 0x8c42)?);
	(k(19)? == 0x8e03_00a0).then_some(())?;
	let j = k(26)?;
	(j >> 26 == 3).then_some(())?;
	let init = (a & 0xf000_0000) | (j & 0x03ff_ffff) << 2;
	let free = hilo(op(41, 0x3c02)?, op(42, 0x8c42)?);
	(k(43)? >> 16 == 0x1040).then_some(())?;
	Some((frame, init, free))
}

/// The transform update starts at `a`.
pub fn xform_at(w: impl Fn(u32) -> Option<u32>, a: u32) -> bool {
	XFORM.iter().enumerate().all(|(i, &v)| w(a + 4 * i as u32) == Some(v))
}

/// Scans the level code for its spawn (loading `cells`) and its transform update; None unless each is found exactly once.
fn find(ram: &[u8], cells: u32) -> Option<Fns> {
	let w = |a: u32| rd32(ram, a);
	let (mut sp, mut xf) = (Vec::new(), Vec::new());
	for a in CODE.step_by(4) {
		let v = rd32(ram, a)?;
		if v == 0x27bd_fff0 {
			if let Some(s) = spawn_at(w, a, cells) {
				sp.push((a, s));
			}
		} else if v == XFORM[0] && xform_at(w, a) {
			xf.push(a);
		}
	}
	match (sp.as_slice(), xf.as_slice()) {
		([(spawn, (frame, init, free))], [xform]) => {
			let (map, upd) = init_tables(w, *init)?;
			Some(Fns { spawn: *spawn, init: *init, xform: *xform, frame: *frame, free: *free, map, upd })
		}
		_ => None,
	}
}

/// One pool slot as spawn sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
	/// state >= 0xfe and free stamp <= frame (before the tail marker): spawn may take it.
	Free,
	/// In use, or freed too recently.
	Busy,
	/// The tail marker (state 0xff) and every slot after it.
	Tail,
}

/// The first slot `i` of a run of `k` slots spawn can be made to take (`i` Free or the tail itself; the run's other slots Free or
/// past the tail; room for a tail marker after a run that reaches the tail: index <= `n`, the slot at the pool end), when at least
/// `keep` usable slots stay free after it. `slots` = the `n` usable slots.
pub fn pick_run(slots: &[Slot], k: usize, keep: usize) -> Option<usize> {
	let n = slots.len();
	let tail = slots.iter().position(|&s| s == Slot::Tail).unwrap_or(n);
	let free = slots.iter().filter(|&&s| s != Slot::Busy).count();
	if k == 0 || free < k + keep {
		return None;
	}
	(0..=tail.min(n.saturating_sub(1))).find(|&i| {
		// a run reaching the tail puts the new marker at index i + k <= n (the slot at the pool end)
		let run = i..i + k;
		run.end <= n && run.clone().all(|j| slots[j] != Slot::Busy)
	})
}

/// `v` moved from the original's pvar / record to the copy's (other values unchanged).
pub fn rebase(v: u32, src_pv: u32, size: u32, dst_pv: u32, src: u32, dst: u32) -> u32 {
	if v >= src_pv && v - src_pv < size {
		dst_pv + (v - src_pv)
	} else if v >= src && v - src < REC {
		dst + (v - src)
	} else {
		v
	}
}

/// Byte `o` of a fresh slot's record is the slot's own (kept from spawn's init, never copied from the original).
pub fn slot_owned(o: u32) -> bool {
	matches!(o, 0x28..=0x2b | 0x68..=0x6b | 0xa0..=0xaf)
}

/// The copy's record: the original's (`src` bytes, rebased) over the fresh slot's (`fresh`), the slot-owned words kept, mission slot
/// none and uid -1.
pub fn merged(src: &[u8], fresh: &[u8], rb: impl Fn(u32) -> u32) -> Vec<u8> {
	let mut out = fresh[..REC as usize].to_vec();
	for o in (0..REC).step_by(4) {
		if !slot_owned(o) {
			let v = u32::from_le_bytes(src[o as usize..o as usize + 4].try_into().unwrap());
			out[o as usize..o as usize + 4].copy_from_slice(&rb(v).to_le_bytes());
		}
	}
	out[0xb0] = 0xff;
	out[0xb2..0xb4].copy_from_slice(&0xffffu16.to_le_bytes());
	out
}

/// A copy this host made: (copy record, its slot count, class, level, the original's squad byte +0x21).
#[derive(Clone, Copy)]
struct Made {
	copy: u32,
	k: u32,
	class: u16,
	level: i32,
	group: u8,
}

/// What the scan found for one (level, cells).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
	Yes(Fns),
	/// Not found by the scan at this time.
	No(Instant),
}

struct St {
	/// (level, cells, what the scan found there): the engine kept while its code words still stand, a miss kept for `RETRY`.
	fns: Option<(i32, u32, Found)>,
	made: Vec<Made>,
	/// A copy was made this session: `tick` sweeps the held slots from then on.
	ever: bool,
}

static ST: Mutex<St> = Mutex::new(St { fns: None, made: Vec::new(), ever: false });

/// [b108 C4] `made` lists a copy of a squad member (+0x21 != 0xff): only then does the update-chain hook (`omni_spawn_chain`) act.
/// Kept in step with `made` (`note_squad`); false before the first such copy, so the hook declines and retail runs untouched.
static SQUAD: AtomicBool = AtomicBool::new(false);

fn note_squad(st: &St) {
	SQUAD.store(st.made.iter().any(|m| m.group != 0xff), Ordering::Relaxed);
}

/// [b108 C4] The squad copies this host made (record, class), for `omni_spawn_chain`: None when there is none, or when a copy is being
/// made right now (the table is locked: the hook declines for that frame).
pub fn squad_copies() -> Option<Vec<(u32, u16)>> {
	if !SQUAD.load(Ordering::Relaxed) {
		return None;
	}
	let st = ST.try_lock().ok()?;
	let v: Vec<(u32, u16)> = st.made.iter().filter(|m| m.group != 0xff).map(|m| (m.copy, m.class)).collect();
	(!v.is_empty()).then_some(v)
}

fn level(ram: &[u8]) -> Option<i32> {
	rd32(ram, ee_oracle::rc2::level_addr()).map(|v| v as i32).filter(|l| (0..27).contains(l))
}

const NOT_FOUND: &str = "the level's spawn / transform code (or init's class tables) was not found";

/// The cached answer for (`lv`, `cells`) at `now`: Some(Some(engine)) = found before (its code words still to be checked), Some(None) =
/// not found and not yet due for another scan, None = scan.
pub fn cached(c: Option<(i32, u32, Found)>, lv: i32, cells: u32, now: Instant) -> Option<Option<Fns>> {
	match c {
		Some((l, k, f)) if l == lv && k == cells => match f {
			Found::Yes(f) => Some(Some(f)),
			Found::No(t) if now.saturating_duration_since(t) < RETRY => Some(None),
			Found::No(_) => None,
		},
		_ => None,
	}
}

/// The table cells and the level's moby engine (cached per level while the code words still stand; a miss cached for `RETRY`).
fn engine(st: &mut St, ram: &[u8]) -> Result<(i32, u32, Fns), String> {
	let lv = level(ram).ok_or("no level running")?;
	let cells = crate::omni_dyn::pool_cells(ram).ok_or("no moby table")?;
	let now = Instant::now();
	match cached(st.fns, lv, cells, now) {
		Some(Some(f)) => {
			let w = |a: u32| rd32(ram, a);
			if spawn_at(w, f.spawn, cells).is_some() && xform_at(w, f.xform) {
				return Ok((lv, cells, f));
			}
		}
		Some(None) => return Err(NOT_FOUND.into()),
		None => {}
	}
	let same = matches!(st.fns, Some((l, k, _)) if l == lv && k == cells);
	let found = find(ram, cells);
	st.fns = Some((lv, cells, found.map_or(Found::No(now), Found::Yes)));
	let Some(f) = found else {
		if !same {
			eprintln!("rac2: omni_spawn: level {lv}: {NOT_FOUND} (cells 0x{cells:x}; asked again after {} s)", RETRY.as_secs());
		}
		return Err(NOT_FOUND.into());
	};
	eprintln!(
		"rac2: omni_spawn: level {lv}: spawn 0x{:x}, init 0x{:x}, transform 0x{:x}, frame [0x{:x}], free [0x{:x}], \
		 class map 0x{:x}, updates 0x{:x}, cells 0x{cells:x}",
		f.spawn, f.init, f.xform, f.frame, f.free, f.map, f.upd
	);
	Ok((lv, cells, f))
}

/// The pool as spawn sees it: (pool start, usable slot count, slots).
fn pool(ram: &[u8], cells: u32, frame: u32) -> Option<(u32, Vec<Slot>)> {
	let (start, end) = (rd32(ram, cells + 4)? & 0x01ff_ffff, rd32(ram, cells + 8)? & 0x01ff_ffff);
	(end > start && (end - start) % REC == 0 && (end - start) / REC <= 4096).then_some(())?;
	let mut tail = false;
	let slots = (start..end)
		.step_by(REC as usize)
		.map(|s| {
			let state = rd8(ram, s + 0x20);
			tail |= state == 0xff;
			match () {
				_ if tail => Slot::Tail,
				_ if state >= 0xfe && rd32(ram, s + 0xa0).unwrap_or(STAMP_MAX) <= frame => Slot::Free,
				_ => Slot::Busy,
			}
		})
		.collect();
	Some((start, slots))
}

/// Size of `src`'s pvar block: 0x80 for a pool child (its pvar is its slot's block); a placed moby's = the gap to the next placed
/// pvar start (placed pvars lie in moby order without gaps; the last one has no bound).
fn pvar_size(ram: &[u8], cells: u32, src: u32, pv: u32) -> Result<u32, String> {
	let r = |a: u32| rd32(ram, a).unwrap_or(0) & 0x01ff_ffff;
	let (first, start, end, base) = (r(cells), r(cells + 4), r(cells + 8), r(cells + 0x10));
	if (start..end).contains(&src) {
		return if pv == base + (src - start) / REC * PV { Ok(PV) } else { Err("pool moby with a foreign pvar".into()) };
	}
	let next = (first..start).step_by(REC as usize).map(|a| r(a + 0x68)).filter(|&q| q > pv).min();
	match next {
		Some(q) if q - pv <= MAX_K * PV => Ok(q - pv),
		Some(q) => Err(format!("pvar too big (0x{:x} bytes)", q - pv)),
		None => Err("pvar size unknown (last placed pvar)".into()),
	}
}

/// `src`'s owner link +0xb8 names a live record of the table (`first` ..= `end`) other than itself.
pub fn owned_by_live(ram: &[u8], first: u32, end: u32, src: u32) -> bool {
	let o = rd32(ram, src + 0xb8).unwrap_or(0) & 0x01ff_ffff;
	o != 0 && o != src && (first..=end).contains(&o) && (o - first) % REC == 0 && rd8(ram, o + 0x20) < 0x80
}

/// A copy may keep the squad byte +0x21 `group` of its original: 0xff (no group) or a group the level loaded (index <= the level's group
/// count word at cells + 0x1c, retail's own range test [C boot SCES_516.07 l.126787: `group <= DAT_001b1b78`]). The copy keeps the
/// ORIGINAL's group and is not added to its list (retail never adds a member after the load: no runtime writer of the list table), so
/// every list reader still walks a retail list of retail records; giving the copy 0xff instead is unsafe [C Barlow 0x454aa8: class 0xff8
/// walks table[+0x21] with no 0xff test; table[255] is a word of the next table]. Facts: notes "Squad members and owners".
pub fn group_ok(group: u8, count: i32) -> bool {
	group == 0xff || i32::from(group) <= count
}

/// The record at `a` carries a copy's uid -1 (u16 +0xb2 == 0xffff).
pub fn is_copy(ram: &[u8], a: u32) -> bool {
	rd32(ram, a + 0xb0).map(|v| v >> 16) == Some(0xffff)
}

/// Why `src` may not be copied, or its (class, pvar, pvar size).
fn admit(ram: &[u8], cells: u32, (map, upd): (u32, u32), src: u32, made: &[Made]) -> Result<(u16, u32, u32), String> {
	let r = |a: u32| rd32(ram, a).unwrap_or(0);
	let (first, end) = (r(cells) & 0x01ff_ffff, r(cells + 8) & 0x01ff_ffff);
	if src < first || src >= end || (src - first) % REC != 0 {
		return Err("not a moby of the table".into());
	}
	let state = rd8(ram, src + 0x20);
	if state >= 0x80 {
		return Err("not live".into());
	}
	let hdr = r(src + 0x24) & 0x01ff_ffff;
	if hdr == 0 || rd32(ram, hdr + 0x44).is_none() || (r(hdr + 0x44) >> 16) as i16 != 5 {
		return Err("not an enemy".into());
	}
	// [C b107 C4] init sets the update function +0x64 = upd[map[class]]. A record that runs another one is a death piece / part (pool
	// children; Aranos 0x39e3f8: lands, fades its alpha +0x23, then deletes itself), and its copy (+0x64 copied) would fade and be deleted.
	let class = (r(src + 0xa8) >> 16) as u16;
	let (got, want) = (r(src + 0x64), class_update(ram, map, upd, class));
	if want != Some(got) {
		return Err(format!("death piece / part (update fn 0x{got:x} differs from the class's 0x{:x})", want.unwrap_or(0)));
	}
	// [C b106 AMF2d] a squad member's copy keeps the original's group byte and is not listed (`group_ok`, notes "Squad members").
	let group = rd8(ram, src + 0x21);
	if !group_ok(group, r(cells + 0x1c) as i32) {
		return Err(format!("squad group {group} the level did not load"));
	}
	if rd8(ram, src + 0xb1) & 0x80 != 0 {
		return Err("set piece (no reward)".into());
	}
	// a copy (uid -1): also one a quick load restored that `made` no longer lists (RV105 S2 m2). Retail never leaves -1 here: init
	// zeroes the record (pool children uid 0), placed mobys get their placement's uid (>= 0) [C notes "Placed pvars"].
	if made.iter().any(|m| m.copy == src) || is_copy(ram, src) {
		return Err("is a copy".into());
	}
	// [C bank fg1 0080 / 0204 / 0508] enemies whose owner link names a LIVE moby: wave / arena managers (40 on level 2, 34 on level 11),
	// spawners of their own class, part owners; their copy would report its death to the owner. A dead owner (state 0xfd: the placed
	// record Aranos' pool children were spawned for) is no tie.
	if owned_by_live(ram, first, end, src) {
		return Err("tied to a live owner (wave manager / spawner / parts)".into());
	}
	let pv = r(src + 0x68) & 0x01ff_ffff;
	if pv == 0 {
		return Err("no pvar".into());
	}
	if (r(src + 0x34) & 0x20) != 0 {
		let rec = r(pv) & 0x01ff_ffff;
		if rec != 0 {
			let full = (r(rec + 4) & 0xffff) as i16;
			if full > BOSS_HP {
				return Err(format!("health {full}: boss"));
			}
			if f32::from_bits(r(rec)) <= 0.0 {
				return Err("no health left".into());
			}
		}
	}
	let tail = (first..end).step_by(REC as usize).find(|&a| rd8(ram, a + 0x20) == 0xff && a >= r(cells + 4)).unwrap_or(end);
	let owns = (first..tail).step_by(REC as usize).any(|a| a != src && rd8(ram, a + 0x20) < 0x80 && r(a + 0xb8) & 0x01ff_ffff == src);
	if owns {
		return Err("owns other mobys (spawner / parts)".into());
	}
	let size = pvar_size(ram, cells, src, pv)?;
	Ok((class, pv, size))
}

/// The engine's `SpawnPack::spawn_like`.
pub fn spawn_like(c: &mut Cpu, _st: &HostState, src: u32, pos: Option<[f32; 3]>) -> Result<u32, String> {
	// try_lock: a mod hook inside the spawn code that asks for another copy is refused instead of waiting on itself
	let mut st = match ST.try_lock() {
		Ok(g) => g,
		Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
		Err(std::sync::TryLockError::WouldBlock) => return Err("a copy is being made (asked again from inside it)".into()),
	};
	let (lv, cells, f) = engine(&mut st, &c.mem.ram)?;
	st.made.retain(|m| m.level == lv);
	note_squad(&st);
	let src = src & 0x01ff_ffff;
	let (class, src_pv, size) = admit(&c.mem.ram, cells, (f.map, f.upd), src, &st.made)?;
	let k = size.div_ceil(PV).max(1);
	let frame = rd32(&c.mem.ram, f.frame).ok_or("no frame word")?;
	let (start, slots) = pool(&c.mem.ram, cells, frame).ok_or("pool cells out of shape")?;
	// retail's own free count too (RV105 S2 m5): it is what the kill / debris code reads
	if !room(rd32(&c.mem.ram, f.free).unwrap_or(0), k) {
		return Err("no room in the pool".into());
	}
	let i = pick_run(&slots, k as usize, KEEP_FREE as usize).ok_or("no room in the pool")? as u32;
	let slot = start + i * REC;
	let copy = take(c, f, start, &slots, i, class)?;
	if copy != slot {
		return Err(format!("spawn took 0x{copy:x}, not 0x{slot:x}"));
	}
	hold(&mut c.mem.ram, slot, k, &slots, i);
	add_free(&mut c.mem.ram, f.free, -(k as i32 - 1));
	st.ever = true;
	let base = rd32(&c.mem.ram, cells + 0x10).unwrap_or(0) & 0x01ff_ffff;
	let dst_pv = base + i * PV;
	fill(&mut c.mem.ram, src, copy, src_pv, dst_pv, size, k, pos);
	if let Err(e) = file(c, f.xform, src, copy) {
		undo(&mut c.mem.ram, f, copy, k);
		return Err(e);
	}
	let group = rd8(&c.mem.ram, copy + 0x21);
	st.made.push(Made { copy, k, class, level: lv, group });
	note_squad(&st);
	// the cell key after the transform update: 0x80807f7f = not filed (the copy would never wake)
	let key = rd32(&c.mem.ram, copy + 0xa4).unwrap_or(0);
	rac_engine::omni::spawn::note(&format!(
		"rac2: omni_spawn: copy 0x{copy:x} of 0x{src:x} (class {class}, pvar 0x{dst_pv:x} + 0x{size:x}, {k} slot(s)), cell key 0x{key:08x}{}",
		if key == NO_CELL { " = NOT FILED" } else { "" }
	));
	Ok(copy)
}

/// Fences the free slots before slot `i`, runs spawn(class), puts the stamps back; a slot other than `i` (should not happen: spawn
/// takes the first free slot) is freed again as retail's delete does. Ok(the slot spawn took).
fn take(c: &mut Cpu, f: Fns, start: u32, slots: &[Slot], i: u32, class: u16) -> Result<u32, String> {
	let fenced: Vec<(u32, u32)> = (0..i)
		.filter(|&j| slots[j as usize] == Slot::Free)
		.map(|j| start + j * REC + 0xa0)
		.map(|a| (a, rd32(&c.mem.ram, a).unwrap_or(0)))
		.collect();
	for &(a, _) in &fenced {
		wr32(&mut c.mem.ram, a, STAMP_MAX);
	}
	let got = rac_engine::omni::native_host::run_at(c, f.spawn, |c| c.s(4, class as u64), |c| c.g(2) as u32 & 0x01ff_ffff);
	for &(a, v) in &fenced {
		wr32(&mut c.mem.ram, a, v);
	}
	let got = got.map_err(|e| format!("spawn {e}"))?;
	if got == 0 {
		return Err("spawn found the pool full".into());
	}
	let want = start + i * REC;
	if got != want {
		let frame = rd32(&c.mem.ram, f.frame).unwrap_or(0);
		let ram = &mut c.mem.ram;
		wr8(ram, got + 0x20, 0xfe);
		wr32(ram, got + 0xa0, frame.wrapping_add(2));
		let n = rd32(ram, f.free).unwrap_or(0);
		wr32(ram, f.free, n + 1);
	}
	Ok(got)
}

/// Retail's free count `word` leaves `KEEP_FREE` after a copy of `k` slots.
pub fn room(word: u32, k: u32) -> bool {
	word >= k + KEEP_FREE
}

/// Retail's free count [`free`] += `d` (held slots taken off / given back; never below 0).
fn add_free(ram: &mut [u8], free: u32, d: i32) {
	if d != 0 {
		let n = rd32(ram, free).unwrap_or(0) as i32;
		wr32(ram, free, n.saturating_add(d).max(0) as u32);
	}
}

/// Holds slots 2..k of the run (state 0xfe, stamp `held_stamp(slot)`) and puts the tail marker after a run that reached it.
pub fn hold(ram: &mut [u8], slot: u32, k: u32, slots: &[Slot], i: u32) {
	let reached = (i..i + k).any(|j| slots.get(j as usize) == Some(&Slot::Tail));
	for j in 1..k {
		wr8(ram, slot + j * REC + 0x20, 0xfe);
		wr32(ram, slot + j * REC + 0xa0, held_stamp(slot));
	}
	if reached {
		wr8(ram, slot + k * REC + 0x20, 0xff);
	}
}

/// The copy's record and pvar (see the module text); the place when given.
#[allow(clippy::too_many_arguments)]
fn fill(ram: &mut [u8], src: u32, copy: u32, src_pv: u32, dst_pv: u32, size: u32, k: u32, pos: Option<[f32; 3]>) {
	let rb = |v: u32| rebase(v, src_pv, size, dst_pv, src, copy);
	let (s, d) = (src as usize, copy as usize);
	let rec = merged(&ram[s..s + REC as usize], &ram[d..d + REC as usize], rb);
	ram[d..d + REC as usize].copy_from_slice(&rec);
	wr32(ram, copy + 0x68, dst_pv);
	wr32(ram, copy + 0xa4, NO_CELL);
	for o in (0..k * PV).step_by(4) {
		let v = if o < size { rb(rd32(ram, src_pv + o).unwrap_or(0)) } else { 0 };
		wr32(ram, dst_pv + o, v);
	}
	if let Some(p) = pos {
		for (j, v) in p.iter().enumerate() {
			wr32(ram, copy + 0x10 + 4 * j as u32, v.to_bits());
		}
	}
}

fn native_xform(c: &mut Cpu, xform: u32, copy: u32) -> Result<(), String> {
	rac_engine::omni::native_host::run_at(c, xform, |c| c.s(4, copy as u64), |_| ()).map_err(|e| format!("transform update {e}"))
}

/// The +0x98 word init gives a moby of `src`'s class: the class header's +0x10 (bounds data) [C Aranos init 0x3120a8 / boot FUN_0029fa60:
/// `+0x98 = header +0x10`, header = +0x24].
pub fn filing_word(ram: &[u8], src: u32) -> u32 {
	let hdr = rd32(ram, src + 0x24).unwrap_or(0) & 0x01ff_ffff;
	if hdr == 0 { 0 } else { rd32(ram, hdr + 0x10).unwrap_or(0) }
}

/// Files the copy in the moby cells the retail way: a retail spawner calls the transform update right after spawn + its own setup
/// [C boot FUN_0031e9f8: spawn(0xa82), place, `FUN_002a1928(moby)`]. The update refiles only when +0x98 != 0 [C Aranos 0x314b3c
/// `lw at, 0x98(t9)` .. 0x314b50 `beqz at, return`], but a live enemy's class code may have zeroed it (Aranos 0012: every class 2826 /
/// 2827 enemy has +0x98 = 0 while init gave it header +0x10 = 0x13b6860), so the update runs with init's word and the copy gets the
/// original's back after (it then refiles as rarely as the original does). Build 105 copied the 0 and no copy was filed.
fn file(c: &mut Cpu, xform: u32, src: u32, copy: u32) -> Result<(), String> {
	let own = rd32(&c.mem.ram, copy + 0x98).unwrap_or(0);
	let init = filing_word(&c.mem.ram, src);
	wr32(&mut c.mem.ram, copy + 0x98, init);
	let r = native_xform(c, xform, copy);
	wr32(&mut c.mem.ram, copy + 0x98, own);
	r
}

/// Takes a copy back after its transform update failed: deleted as retail's delete does (state 0xfe, stamp frame + 2, free count + 1)
/// and its held slots given back.
fn undo(ram: &mut [u8], f: Fns, copy: u32, k: u32) {
	let frame = rd32(ram, f.frame).unwrap_or(0);
	wr8(ram, copy + 0x20, 0xfe);
	wr32(ram, copy + 0xa0, frame.wrapping_add(2));
	let mut n = 1;
	for j in 1..k {
		let s = copy + j * REC;
		if rd8(ram, s + 0x20) == 0xfe && rd32(ram, s + 0xa0) == Some(held_stamp(copy)) {
			wr32(ram, s + 0xa0, 0);
			n += 1;
		}
	}
	add_free(ram, f.free, n);
}

/// The held slots of the usable slots `start..end` whose stamp names no live copy covering them: the copy is gone (killed, deleted,
/// its slot taken by another moby) or does not reach that far (a quick load restored another layout). A live copy covers the held
/// slots right after its own record that all carry its stamp (at most `MAX_K` - 1).
pub fn orphans(ram: &[u8], start: u32, end: u32) -> Vec<u32> {
	let held = |s: u32| (rd8(ram, s + 0x20) == 0xfe).then(|| rd32(ram, s + 0xa0).and_then(stamp_owner)).flatten();
	let covered = |s: u32, x: u32| {
		x < s
			&& s - x < MAX_K * REC
			&& (s - x) % REC == 0
			&& rd8(ram, x + 0x20) < 0x80
			&& is_copy(ram, x)
			&& (x + REC..s).step_by(REC as usize).all(|t| held(t) == Some(x))
	};
	(start..end).step_by(REC as usize).filter(|&s| held(s).is_some_and(|x| !covered(s, x))).collect()
}

/// The engine's `SpawnPack::tick`: gives back the held slots no live copy covers.
pub fn tick(c: &mut Cpu) {
	let mut st = ST.lock().unwrap_or_else(|e| e.into_inner());
	if !st.ever {
		return;
	}
	gone(&mut st, &c.mem.ram);
	let Some(cells) = level(&c.mem.ram).and_then(|_| crate::omni_dyn::pool_cells(&c.mem.ram)) else {
		return;
	};
	let (start, end) = match (rd32(&c.mem.ram, cells + 4), rd32(&c.mem.ram, cells + 8)) {
		(Some(a), Some(b)) => (a & 0x01ff_ffff, b & 0x01ff_ffff),
		_ => return,
	};
	if end <= start || (end - start) % REC != 0 || (end - start) / REC > 4096 {
		return;
	}
	let free = orphans(&c.mem.ram, start, end);
	if free.is_empty() {
		return;
	}
	for &s in &free {
		wr32(&mut c.mem.ram, s + 0xa0, 0);
	}
	// the free count only when this level's engine is known (a miss leaves it low = fewer drops, never an overfull pool)
	match engine(&mut st, &c.mem.ram) {
		Ok((_, _, f)) => add_free(&mut c.mem.ram, f.free, free.len() as i32),
		Err(e) => rac_engine::omni::spawn::note(&format!("rac2: omni_spawn: {} held slot(s) given back, free count not raised: {e}", free.len())),
	}
}

/// Logs and drops the `made` copies that are gone (no RAM write).
fn gone(st: &mut St, ram: &[u8]) {
	if st.made.is_empty() {
		return;
	}
	let lv = level(ram);
	let live = |m: &Made, ram: &[u8]| {
		Some(m.level) == lv
			&& rd8(ram, m.copy + 0x20) < 0x80
			&& rd32(ram, m.copy + 0xa8).map(|v| (v >> 16) as u16) == Some(m.class)
			&& rd32(ram, m.copy + 0xb0).map(|v| v >> 16) == Some(0xffff)
	};
	let (keep, gone): (Vec<Made>, Vec<Made>) = st.made.iter().partition(|m| live(m, ram));
	for m in &gone {
		// log only (no RAM write): what the slot holds now (a killed copy: state 0xfe, its uid -1 kept)
		rac_engine::omni::spawn::note(&format!(
			"rac2: omni_spawn: copy 0x{:x} (class {}, {} slot(s), level {}) gone: level now {:?}, state 0x{:02x}, uid 0x{:04x}",
			m.copy,
			m.class,
			m.k,
			m.level,
			lv,
			rd8(ram, m.copy + 0x20),
			rd32(ram, m.copy + 0xb0).unwrap_or(0) >> 16
		));
	}
	st.made = keep;
	note_squad(st);
}

/// Hands R&C2's spawn to the engine (`mods_omni::init`).
pub fn register() {
	rac_engine::omni::spawn::set(rac_engine::omni::spawn::SpawnPack { spawn_like, tick });
	// [b108 C4] squad copies join retail's per-frame update chain (they are in no group list, so retail's build never lists them)
	crate::omni_spawn_chain::register();
}

#[cfg(test)]
#[path = "omni_spawn_tests.rs"]
mod tests;
