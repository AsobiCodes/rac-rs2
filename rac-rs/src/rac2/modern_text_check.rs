//! [b103 M2] Is a found text table (`modern_screen::Texts`) still the LIVE one? (ledger R42 modern pause missing after a planet
//! change, R48 2.0 vendor rows without weapon names.) A level change can leave the previous level's table records in place while
//! its strings are overwritten by the new level's data (level 3's table lies inside level 19's string range [C b103/M scan_shapes]):
//! the anchor pair still checks out, so the readers kept a dead table and decoded empty names.
//!
//! Facts [C] (b103/M2/seg_check.py on the user's level-19 state, the title state 0000 (five languages) and levels 6 / 7 / 8 of the
//! bank): every live table's strings are packed right after the table in record order, each segment [p_k, p_k+1) = a NUL-terminated
//! string + NUL padding (0 bad segments in 2,176..2,303 records per table). So:
//! - `intact`: a few spread records' segments must have that shape (a table whose strings were overwritten fails it);
//! - `print`: a hash of the same records' words and string heads, taken when the table is found; `Texts::still` compares it, so
//!   ANY overwrite of those records or strings after the find drops the cached table.
//!
//! Cost: `SAMPLES` + 2 records, 2 words + `HEAD` bytes each (well under a microsecond per `still`).

/// Records sampled, spread evenly over the table (plus the anchor pair).
const SAMPLES: u32 = 12;
/// String bytes hashed per sampled record.
const HEAD: usize = 32;
/// The longest segment checked (a longer gap is not judged).
const MAX_SEG: u32 = 1024;

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The record indexes looked at: `SAMPLES` spread over 0..n, and the anchor pair (`anchor_k`, `anchor_k + 1`).
fn picks(n: u32, anchor_k: u32) -> impl Iterator<Item = u32> {
	let last = n.saturating_sub(1);
	(0..SAMPLES).map(move |i| i * last / (SAMPLES - 1).max(1)).chain([anchor_k, anchor_k + 1]).filter(move |&k| k < n)
}

/// Whether the string segment of record `k` (up to record k+1's string) is a string + NUL padding. A record whose next pointer does
/// not follow within `MAX_SEG` is not judged (true).
fn segment_ok(ram: &[u8], start: u32, n: u32, k: u32) -> bool {
	if k + 1 >= n {
		return true;
	}
	let p = rd(ram, start + 16 * k) & 0x1ff_ffff;
	let q = rd(ram, start + 16 * (k + 1)) & 0x1ff_ffff;
	if !(p < q && q <= p + MAX_SEG) {
		return true;
	}
	let Some(seg) = ram.get(p as usize..q as usize) else { return false };
	match seg.iter().position(|&b| b == 0) {
		Some(z) => seg[z..].iter().all(|&b| b == 0),
		None => false,
	}
}

/// Whether the table's sampled strings have the packed shape of a live table.
pub fn intact(ram: &[u8], start: u32, n: u32, anchor: u32) -> bool {
	let ak = anchor.wrapping_sub(start) / 16;
	picks(n, ak).all(|k| segment_ok(ram, start, n, k))
}

/// FNV-1a over the sampled records' pointer and id words and their strings' first `HEAD` bytes.
pub fn print(ram: &[u8], start: u32, n: u32, anchor: u32) -> u64 {
	let ak = anchor.wrapping_sub(start) / 16;
	let mut h: u64 = 0xcbf2_9ce4_8422_2325;
	let mut eat = |b: u8| {
		h ^= b as u64;
		h = h.wrapping_mul(0x100_0000_01b3);
	};
	for k in picks(n, ak) {
		let r = start + 16 * k;
		let p = rd(ram, r);
		p.to_le_bytes().into_iter().chain(rd(ram, r + 4).to_le_bytes()).for_each(&mut eat);
		let p = (p & 0x1ff_ffff) as usize;
		ram.get(p..(p + HEAD).min(ram.len())).unwrap_or(&[]).iter().for_each(|&b| eat(b));
	}
	h
}

/// The level key of the level word (`disc_usa::level_key`: PAL = the level, USA = level + code scope).
pub fn level_key_now(ram: &[u8]) -> u32 {
	crate::disc_usa::level_key(rd(ram, crate::disc_usa::va(super::LEVEL)))
}
