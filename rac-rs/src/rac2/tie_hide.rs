//! [PC] b77 G2 (video findings E, B68 item 14: a tall tower over the Giant Clank fight where the PS2 shows open sky): ties the game
//! hides at run time. Retail's tie draw skips every tie whose RAM record byte +0x1e has bit 4 [C: L22 tie draw 0x371168, at
//! 0x371494 `lbu at, 0x1e(s6)` / `andi at, at, 4` / `bnez at, next tie`], and game code sets and clears that bit per tie while the
//! level runs [C: L22 0x30a4e0 sets it on every tie whose group (0x30a450) differs from its argument and clears it on the others;
//! 0x3f9600.. / 0x3f9e80.. / 0x3f9fa8.. set / clear it on the tie index lists a moby holds] (rac2/notes_cull.md "Hidden ties"). The
//! engine builds every tie, so each field the game thread reads the bit of every tie record (`Reader`) and the render thread hands
//! the engine every tie whose bit changed (`TieHide`) through the engine's per-tie hide flag (`Gpu::hide_tie`, b77 K: was a move
//! 100 km down through `Gpu::move_tie`, review A M2). A tie's move (tie_move.rs) stays its own business. A level where the game hides
//! no tie costs one byte read per tie record per field. A field whose tie records are not tie records (the WAD block retail
//! decompresses over them after a death, b77 K / review A M1) keeps the last flags (`Reader::trusted`).

use rac_engine::viewer::Gpu;
use std::sync::Arc;

/// One tie record in RAM [C: notes_cull.md "Moving ties"].
const REC_SIZE: usize = 0x20;
/// More ties than any level has: a count past it is not a tie table.
const MAX_TIES: usize = 0x4000;
/// The record byte and bit retail's tie draw skips a tie on [C: L22 0x371494..0x3714a8].
const HIDE_BYTE: usize = 0x1e;
const HIDE_BIT: u8 = 4;
/// [C] The tie record init loop of every level overlay (L22 0x371138): `sb v1, 0x1f(a1)` / `nop` / `sh zero, 0x16(a1)` /
/// `sh a0, 0x14(a1)`; up to 16 words before it `lui a1, hi` / `lw a1, lo(a1)` load the tie record global R. Found on every bank
/// level, also on the levels without the tie move helper (1, 3, 6, 10, 12, 24, 26; b77 G2 survey of fg1 states).
const INIT: [u32; 4] = [0xa0a3_001f, 0x0000_0000, 0xa4a0_0016, 0xa4a4_0014];
/// How far before `INIT` the load of R may lie (words).
const BACK: usize = 16;
/// Where the level overlays' code lies (as tie_move.rs).
const CODE: std::ops::Range<usize> = 0x28_0000..0x48_0000;
/// Fields between two code scans while a level shows no init loop.
const RESCAN: u32 = 50;
/// [C] The record bytes no game code changes while a level runs: per-field RAM dumps of Dobbo (fg1 0361, fields 50..1200 and every
/// field 764..782, a death reload included; scratch_rc2_rel findout_dobbo r1_dumps / r2_fine) change only +0x00, +0x04, +0x08,
/// +0x14..0x17, +0x1e and +0x1f of the 1935 records outside the reload fields 770..774, where every record differs here (b77 K).
const FIXED: [std::ops::Range<usize>; 4] = [1..4, 5..8, 9..0x14, 0x18..0x1e];
/// Fields in a row whose records fail the fingerprints before they are learned again (a garbage first read; the death block lasts 5).
const RELEARN: u32 = 30;

/// A record's fingerprint over its `FIXED` bytes (FNV-1a).
fn print(c: &[u8]) -> u64 {
	FIXED.iter().flat_map(|r| c[r.clone()].iter()).fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// More records differing from the fingerprints than this: the block is not the tie records this field (a quarter, at least 16).
fn too_many(n: usize) -> usize {
	(n / 4).max(16)
}

fn rd32(ram: &[u8], a: usize) -> Option<u32> {
	ram.get(a..a + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

/// The tie record global R loaded before the init loop words at `a`, None when `a` holds no init loop.
fn init_at(ram: &[u8], a: usize) -> Option<usize> {
	for (k, want) in INIT.iter().enumerate() {
		if rd32(ram, a + 4 * k)? != *want {
			return None;
		}
	}
	let lw = (1..=BACK).map(|k| a.checked_sub(4 * k)).find_map(|p| p.filter(|&p| rd32(ram, p).is_some_and(|w| w >> 16 == 0x8ca5)))?;
	let lo = rd32(ram, lw)?;
	let hi = (1..=6).filter_map(|k| lw.checked_sub(4 * k)).find_map(|p| rd32(ram, p).filter(|w| w >> 16 == 0x3c05))?;
	Some(((hi & 0xffff) << 16).wrapping_add(lo as u16 as i16 as i32 as u32) as usize & 0x01ff_ffff)
}

/// The first init loop in the overlay code: (its address, R).
fn scan(ram: &[u8]) -> Option<(usize, usize)> {
	let end = CODE.end.min(ram.len().saturating_sub(0x10));
	(CODE.start..end).step_by(4).find_map(|a| (rd32(ram, a)? == INIT[0]).then(|| init_at(ram, a).map(|r| (a, r)))?)
}

/// The tie records of the tie globals at R (R records, R+4 records end, R+0xc count), None unless they hold together.
fn records(ram: &[u8], r: usize) -> Option<&[u8]> {
	let g = |o: usize| rd32(ram, r + o).map(|v| (v & 0x01ff_ffff) as usize);
	let (rec, end, n) = (g(0)?, g(4)?, rd32(ram, r + 0xc)? as usize);
	(n > 0 && n <= MAX_TIES && end >= rec && end - rec == n * REC_SIZE).then_some(())?;
	ram.get(rec..end)
}

/// Game-thread side: per tie record whether retail skips it this field, the same `Arc` while nothing in it changed.
#[derive(Default)]
pub struct Reader {
	last: Option<Arc<Vec<bool>>>,
	/// (level, init loop address, R) of the running level's tie globals.
	found: Option<(i32, usize, usize)>,
	/// (level, fields until the next scan) while the level showed no init loop.
	miss: Option<(i32, u32)>,
	/// ((level, R, records length), per record its `print`) learned at the first trusted read of the level's records.
	prints: Option<((i32, usize, usize), Vec<u64>)>,
	/// Fields in a row whose records failed the fingerprints; the refusal was logged.
	refused: u32,
	warned: bool,
}

impl Reader {
	/// The running level's tie record global R: kept while the init loop still stands at the same address, scanned for again on
	/// a level change or when it moved (overlay not loaded yet: at most one scan per `RESCAN` fields).
	fn globals(&mut self, ram: &[u8], level: i32) -> Option<usize> {
		if let Some((l, h, r)) = self.found {
			if l == level && init_at(ram, h) == Some(r) {
				return Some(r);
			}
			self.found = None;
		}
		if let Some((l, n)) = &mut self.miss {
			if *l == level && *n > 0 {
				*n -= 1;
				return None;
			}
		}
		match scan(ram) {
			Some((h, r)) => {
				self.found = Some((level, h, r));
				self.miss = None;
				Some(r)
			}
			None => {
				self.miss = Some((level, RESCAN));
				None
			}
		}
	}

	/// This field's hidden flags by tie record, None when the level's tie globals are not found.
	pub fn read(&mut self, ram: &[u8], level: i32) -> Option<Arc<Vec<bool>>> {
		let Some((r, recs)) = self.globals(ram, level).and_then(|r| Some((r, records(ram, r)?))) else {
			self.last = None;
			return None;
		};
		let hid = |c: &[u8]| c[HIDE_BYTE] & HIDE_BIT != 0;
		if let Some(l) = self.last.as_ref().filter(|l| l.len() * REC_SIZE == recs.len() && l.iter().zip(recs.chunks_exact(REC_SIZE)).all(|(h, c)| *h == hid(c))) {
			self.refused = 0;
			return Some(l.clone());
		}
		// Only a field whose flags changed is tested (a still table costs nothing more).
		if !self.trusted((level, r, recs.len()), recs) {
			return self.last.clone();
		}
		let v = Arc::new(recs.chunks_exact(REC_SIZE).map(hid).collect::<Vec<bool>>());
		self.last = Some(v.clone());
		Some(v)
	}

	/// Whether this field's records `recs` (of tie globals `key`) are the level's tie records: no more than `too_many` of them differ
	/// in their `FIXED` bytes from the fingerprints learned at the level's first read (then those few are learned again). A new
	/// level, R or length learns them; so does the `RELEARN`th refused field in a row (the first read was not the records).
	fn trusted(&mut self, key: (i32, usize, usize), recs: &[u8]) -> bool {
		let fresh: Vec<u64> = recs.chunks_exact(REC_SIZE).map(print).collect();
		if let Some((k, p)) = self.prints.as_mut().filter(|(k, _)| *k == key) {
			let diff = p.iter().zip(&fresh).filter(|(a, b)| a != b).count();
			if diff > too_many(fresh.len()) && self.refused + 1 < RELEARN {
				self.refused += 1;
				if !self.warned {
					self.warned = true;
					eprintln!("rac2: tie_hide: level {} tie records {} of {} changed: not tie records this field, last flags kept", k.0, diff, fresh.len());
				}
				return false;
			}
			*p = fresh;
		} else {
			self.prints = Some((key, fresh));
		}
		self.refused = 0;
		true
	}
}

/// Render-thread side, one per loaded level: each tie record's engine index, and what the engine was told.
#[derive(Default)]
pub struct TieHide {
	/// Per tie record: its engine tie index; None for a record the engine has no tie for.
	file: Vec<Option<usize>>,
	/// Per tie record: the engine has it hidden.
	away: Vec<bool>,
	/// The flags last applied.
	seen: Option<Arc<Vec<bool>>>,
	/// The length mismatch was logged.
	logged: bool,
}

impl TieHide {
	/// `placements`: the level file's tie records (`gameplay::tie_placements`); `placed`: per record whether the engine has a tie
	/// for it (same rule as `tie_move::TieMove::new`).
	pub fn new(placements: &[(u32, [f32; 16])], placed: &[bool]) -> TieHide {
		let mut at = 0;
		let file: Vec<Option<usize>> = placed
			.iter()
			.map(|&p| {
				p.then(|| {
					at += 1;
					at - 1
				})
			})
			.collect();
		let file = if placements.len() == placed.len() { file } else { Vec::new() };
		let n = file.len();
		TieHide { file, away: vec![false; n], seen: None, logged: false }
	}

	/// The ties to hand the engine this redraw: (tie record, engine index, hidden).
	pub fn changes(&mut self, hide: &Arc<Vec<bool>>) -> Vec<(usize, usize, bool)> {
		if self.seen.as_ref().is_some_and(|h| Arc::ptr_eq(h, hide)) {
			return Vec::new();
		}
		self.seen = Some(hide.clone());
		if hide.len() != self.file.len() {
			if !self.logged {
				self.logged = true;
				eprintln!("rac2: tie_hide: RAM tie records {}, the level file {}: no tie hidden", hide.len(), self.file.len());
			}
			return Vec::new();
		}
		let mut out = Vec::new();
		for (rec, f) in self.file.iter().enumerate() {
			let Some(at) = f else { continue };
			if hide[rec] != self.away[rec] {
				self.away[rec] = hide[rec];
				out.push((rec, *at, hide[rec]));
			}
		}
		out
	}

	/// Hands this redraw's hidden / shown ties to the engine (`Gpu::hide_tie`). A change the engine did not take (no scene yet) is
	/// handed again with the next flags.
	pub fn apply(&mut self, g: &mut Gpu, hide: Option<&Arc<Vec<bool>>>) {
		let Some(h) = hide else { return };
		for (rec, at, hid) in self.changes(h) {
			if !g.hide_tie(at, hid) {
				self.away[rec] = !hid;
				self.seen = None;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn wr(ram: &mut [u8], a: usize, v: u32) {
		ram[a..a + 4].copy_from_slice(&v.to_le_bytes());
	}

	/// A RAM image with an L22-shaped init loop at `h` loading R = `r` and `n` tie records.
	fn level_ram(h: usize, r: usize, n: usize) -> (Vec<u8>, usize) {
		let mut ram = vec![0u8; 0x200_0000];
		// L22 0x3710fc.. : lui a1, hi / lw a1, lo(a1) / lw v1, 0x54(v0) / lui a0 / lw a0, lo+4(a0), then the loop words 14 words on.
		let lo = (r & 0xffff) as u16;
		let hi = ((r + 0x8000) >> 16) as u32;
		wr(&mut ram, h - 0x3c, 0x3c05_0000 | hi);
		wr(&mut ram, h - 0x38, 0x8ca5_0000 | lo as u32);
		wr(&mut ram, h - 0x34, 0x8c43_0054);
		wr(&mut ram, h - 0x30, 0x3c04_0000 | hi);
		wr(&mut ram, h - 0x2c, 0x8c84_0000 | (lo.wrapping_add(4)) as u32);
		for (k, w) in INIT.iter().enumerate() {
			wr(&mut ram, h + 4 * k, *w);
		}
		let rec = 0x169_53c0;
		wr(&mut ram, r, rec as u32);
		wr(&mut ram, r + 4, (rec + n * REC_SIZE) as u32);
		wr(&mut ram, r + 0xc, n as u32);
		(ram, rec)
	}

	#[test]
	fn reader_finds_r_before_the_init_loop_and_reads_bit_4() {
		let (mut ram, rec) = level_ram(0x37_1138, 0x1b_27b4, 4);
		assert_eq!(scan(&ram), Some((0x37_1138, 0x1b_27b4)));
		ram[rec + REC_SIZE + HIDE_BYTE] = 5;
		ram[rec + 2 * REC_SIZE + HIDE_BYTE] = 1;
		let mut r = Reader::default();
		let a = r.read(&ram, 22).unwrap();
		assert_eq!(*a, vec![false, true, false, false]);
		assert!(Arc::ptr_eq(&a, &r.read(&ram, 22).unwrap()), "same flags, same Arc");
		ram[rec + 3 * REC_SIZE + HIDE_BYTE] = 4;
		assert_eq!(*r.read(&ram, 22).unwrap(), vec![false, true, false, true]);
	}

	#[test]
	fn reader_refuses_a_table_that_does_not_hold_together() {
		let (mut ram, _) = level_ram(0x36_d948, 0x1b_2534, 4);
		wr(&mut ram, 0x1b_2534 + 0xc, 5);
		assert_eq!(Reader::default().read(&ram, 0), None);
		let ram = vec![0u8; 0x200_0000];
		assert_eq!(Reader::default().read(&ram, 0), None);
	}

	fn place(x: f32) -> [f32; 16] {
		[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, 2.0, 3.0, 1.0]
	}

	#[test]
	fn hides_and_shows_by_engine_index() {
		let p = vec![(0, place(1.0)), (0, place(2.0)), (0, place(3.0))];
		let mut t = TieHide::new(&p, &[true, false, true]);
		let h = Arc::new(vec![true, true, false]);
		// Record 1 has no engine tie; record 0 is hidden.
		assert_eq!(t.changes(&h), vec![(0, 0, true)]);
		assert!(t.changes(&h).is_empty(), "same flags: nothing");
		let h2 = Arc::new(vec![false, true, true]);
		assert_eq!(t.changes(&h2), vec![(0, 0, false), (2, 1, true)]);
		assert!(t.changes(&Arc::new(vec![false, true, true])).is_empty(), "equal flags in a new Arc: nothing");
	}

	#[test]
	fn garbage_records_keep_the_last_flags() {
		let n = 100;
		let (mut ram, rec) = level_ram(0x37_1138, 0x1b_27b4, n);
		for k in 0..n * REC_SIZE {
			ram[rec + k] = (k * 7 % 251) as u8 & !HIDE_BIT;
		}
		ram[rec + 3 * REC_SIZE + HIDE_BYTE] |= HIDE_BIT;
		let mut r = Reader::default();
		let a = r.read(&ram, 22).unwrap();
		assert!(a[3] && a.iter().filter(|&&h| h).count() == 1);
		// The game hides one more tie and changes its run-time bytes: trusted.
		ram[rec + 5 * REC_SIZE + HIDE_BYTE] |= HIDE_BIT;
		ram[rec + 5 * REC_SIZE + 0x14] ^= 0xff;
		let b = r.read(&ram, 22).unwrap();
		assert!(b[3] && b[5]);
		// A block decompressed over the records: every record differs, about half the bits set: the last flags stay.
		let good = ram[rec..rec + n * REC_SIZE].to_vec();
		for k in 0..n * REC_SIZE {
			ram[rec + k] = (k * 131 % 256) as u8 ^ 0x5a;
		}
		for _ in 0..5 {
			assert!(Arc::ptr_eq(&b, &r.read(&ram, 22).unwrap()), "garbage keeps the last Arc");
		}
		// The records come back: the same flags.
		ram[rec..rec + n * REC_SIZE].copy_from_slice(&good);
		assert!(Arc::ptr_eq(&b, &r.read(&ram, 22).unwrap()));
		// Garbage for good (the first read was not the records): learned again after RELEARN fields.
		for k in 0..n * REC_SIZE {
			ram[rec + k] = (k * 131 % 256) as u8 ^ 0x5a;
		}
		let mut last = b.clone();
		for _ in 0..RELEARN {
			last = r.read(&ram, 22).unwrap();
		}
		assert!(!Arc::ptr_eq(&b, &last), "learned again");
		// A new level learns at once.
		let mut r2 = Reader::default();
		r2.read(&good_ram(&ram, rec, &good), 22).unwrap();
		assert!(!Arc::ptr_eq(&b, &r2.read(&ram, 23).unwrap()));
	}

	fn good_ram(ram: &[u8], rec: usize, good: &[u8]) -> Vec<u8> {
		let mut v = ram.to_vec();
		v[rec..rec + good.len()].copy_from_slice(good);
		v
	}

	#[test]
	fn a_length_mismatch_hides_nothing() {
		let mut t = TieHide::new(&[(0, place(1.0))], &[true]);
		assert!(t.changes(&Arc::new(vec![true, true])).is_empty());
	}
}
