//! [b66] Helpers of hud_layout.rs's cut (a child module: it reads the parent's private items). Two texel masks of the HUD pictures:
//! COVERING texels (the sharp HUD's alpha below 247, the Original HUD's coverage) are the HUD's boxes and elements, ADDED texels (alpha
//! 255 with colour: the space flights' ship, nebula and stars, fire drawn additively) are world art that may only VETO a cut, never make
//! or widen a box (review N1 of build 65). Boxes are CONNECTED pieces (`box_flags`): runs that touch from row to row are one element, so
//! a box made of several runs per row (the race's "1st" tag beside its map box, the Giant Clank's stacked boxes: review m4) is one box,
//! and a run that touches no element reaching the outer zone is no box (a world mark in the top rows: review m7).
use super::{push_run, ADD_MIN, BAND, ZONE};

/// [b66] `box_flags` bits of one run: a box of the strict tries (its element starts in the left outer zone and stays in the left half /
/// ends in the right outer zone and stays in the right half), and whether its element reaches the left / right outer zone at all.
pub(super) const LBOX: u8 = 1;
pub(super) const RBOX: u8 = 2;
pub(super) const LZ: u8 = 4;
pub(super) const RZ: u8 = 8;
/// [b67 item 2] The element is a centred message (reaches neither outer zone, its middle within `MSG_MID` of the picture's centre, at
/// least `MSG_W` wide: the Giant Clank fight's "Health Acquired" box under the tall top boxes). The top band's deep try takes it as the
/// middle element (squeezed with the middle like the on-foot meter, never moved to a corner) instead of refusing the cut.
pub(super) const MSG: u8 = 16;
const MSG_MID: f32 = 0.03;
const MSG_W: f32 = 0.15;
/// [b67 item 3] A strict box's element may reach this far past the picture's centre (fraction of the width): the Hrugis flight's
/// "Berserk Repair Drones: 29" box ends at 0.51 of the width (measured on the build 66 tour picture `b66_fl_log_461`: tip at column 979
/// of 1920), so the bottom band was refused in every field. Was 0.5.
const BOX_HALF: f32 = 0.56;

fn find(p: &mut [usize], mut i: usize) -> usize {
	while p[i] != i {
		p[i] = p[p[i]];
		i = p[i];
	}
	i
}

/// [b66] The flags of every run of the scanned rows `runs` (same shape): runs of consecutive rows whose columns meet (within `gap`) are
/// one element; an element's flags come from all its runs. [b68 m1-67] `MSG` only for an element whose first row is `msg_from` or lower
/// (usize::MAX = never): the Giant Clank's message starts below the normal try's rows (0.23 of the height), the on-foot weapon meter, a
/// help box hanging from it and the pause slide-in start at the top, so they stay odd (a strict try refuses them, as in build 66).
pub(super) fn box_flags(w: usize, runs: &[Vec<(usize, usize)>], gap: usize, msg_from: usize) -> Vec<Vec<u8>> {
	let wf = w as f32;
	let (zl, zr) = (ZONE * wf, (1.0 - ZONE) * wf);
	let (lhalf, rhalf) = (BOX_HALF * wf, (1.0 - BOX_HALF) * wf);
	let mut base = Vec::with_capacity(runs.len());
	let mut n = 0;
	for r in runs {
		base.push(n);
		n += r.len();
	}
	let mut parent: Vec<usize> = (0..n).collect();
	for y in 0..runs.len().saturating_sub(1) {
		for (i, &(s1, e1)) in runs[y].iter().enumerate() {
			for (j, &(s2, e2)) in runs[y + 1].iter().enumerate() {
				if s2 > e1 + gap {
					break;
				}
				if s1 <= e2 + gap {
					let (a, b) = (find(&mut parent, base[y] + i), find(&mut parent, base[y + 1] + j));
					parent[a] = b;
				}
			}
		}
	}
	// Per element: reaches the left zone, the right zone, its leftmost start and rightmost end, its first row.
	let mut stat: Vec<(bool, bool, usize, usize, usize)> = vec![(false, false, usize::MAX, 0, usize::MAX); n];
	for (y, r) in runs.iter().enumerate() {
		for (i, &(s, e)) in r.iter().enumerate() {
			let k = find(&mut parent, base[y] + i);
			let st = &mut stat[k];
			st.0 |= (s as f32) < zl;
			st.1 |= e as f32 > zr;
			st.2 = st.2.min(s);
			st.3 = st.3.max(e);
			st.4 = st.4.min(y);
		}
	}
	runs.iter()
		.enumerate()
		.map(|(y, r)| {
			(0..r.len())
				.map(|i| {
					let (lz, rz, s, e, y0) = stat[find(&mut parent, base[y] + i)];
					let mut f = 0;
					if lz {
						f |= LZ;
						if (e as f32) < lhalf {
							f |= LBOX;
						}
					}
					if rz {
						f |= RZ;
						if s as f32 > rhalf {
							f |= RBOX;
						}
					}
					if !lz && !rz && y0 >= msg_from && ((s + e) as f32 - wf).abs() <= 2.0 * MSG_MID * wf && (e - s) as f32 >= MSG_W * wf {
						f |= MSG;
					}
					f
				})
				.collect()
		})
		.collect()
}

/// [b66 M1] The covering and the added texels of up to 64 sharp HUD texels over a clear background, as bit masks (bit i = texel i). A
/// texel adds colour when a channel is above `ADD_MIN`. [b66 H2] A full chunk on x86_64 by SSE2 (`masks64_sse`: the bench's HUD rows
/// cost most in the per-texel loop), else per texel (SWAR: the low 7 bits + (128 - 13) carry into bit 7 from 13 on; or bit 7 itself).
#[inline]
pub(super) fn masks64(chunk: &[[u8; 4]]) -> (u64, u64) {
	const CLEAR: u32 = 0xff00_0000;
	// The common case: every texel clear and black (the picture beside the HUD). [b67 m3-66] And every texel covering (a box's inside:
	// alpha below 247, so nothing is added there), in the same pass.
	// [b68 n5-67] Plain u32 lanes (an OR and an unsigned max reduction LLVM vectorises).
	let (mut x, mut amax) = (0u32, 0u32);
	for p in chunk {
		let v = u32::from_le_bytes(*p);
		x |= v ^ CLEAR;
		amax = amax.max(v >> 24);
	}
	if x == 0 {
		return (0, 0);
	}
	if amax < 247 {
		return (if chunk.len() >= 64 { u64::MAX } else { (1u64 << chunk.len()) - 1 }, 0);
	}
	#[cfg(target_arch = "x86_64")]
	if let Ok(full) = <&[[u8; 4]; 64]>::try_from(chunk) {
		return masks64_sse(full);
	}
	masks64_scalar(chunk)
}

/// `masks64` per texel.
pub(super) fn masks64_scalar(chunk: &[[u8; 4]]) -> (u64, u64) {
	const ADD: u32 = 0x0080_8080 - (ADD_MIN as u32 + 1) * 0x0001_0101;
	let (mut c, mut a) = (0u64, 0u64);
	for (i, p) in chunk.iter().enumerate() {
		let x = u32::from_le_bytes(*p);
		let cov = (x >> 24) < 247;
		let add = (((x & 0x007f_7f7f) + ADD) | x) & 0x0080_8080 != 0;
		c |= (cov as u64) << i;
		a |= ((add && !cov) as u64) << i;
	}
	(c, a)
}

/// [b66 H2] Bits 0, 4, 8, 12 of `m` packed into bits 0 .. 3 (the multiply's other terms land on distinct bits: no carry).
#[inline]
fn nib(m: u32) -> u64 {
	((((m & 0x1111) * 0x1248) >> 12) & 0xF) as u64
}

/// [b66 H2] `masks64` of 64 texels with SSE2 (part of every x86_64 CPU): 4 texels per 16-byte compare, the byte masks packed by `nib`.
#[cfg(target_arch = "x86_64")]
#[inline]
fn masks64_sse(chunk: &[[u8; 4]; 64]) -> (u64, u64) {
	use std::arch::x86_64::{__m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_set1_epi8};
	let (mut c, mut a) = (0u64, 0u64);
	// SAFETY: SSE2 is in the x86_64 base set; each unaligned 16-byte load reads texels 4k .. 4k + 4 of the 64-texel array.
	unsafe {
		let (lim_c, lim_a) = (_mm_set1_epi8(246u8 as i8), _mm_set1_epi8((ADD_MIN + 1) as i8));
		for k in 0..16 {
			let v = _mm_loadu_si128(chunk.as_ptr().add(4 * k) as *const __m128i);
			// Bytes <= 246 (alpha: covers) and bytes >= ADD_MIN + 1 (a colour channel adds).
			let le = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_min_epu8(v, lim_c), v)) as u32;
			let ge = _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_max_epu8(v, lim_a), v)) as u32;
			let cov = nib(le >> 3);
			c |= cov << (4 * k);
			a |= (nib(ge | ge >> 1 | ge >> 2) & !cov) << (4 * k);
		}
	}
	(c, a)
}

/// [b66 M1] The runs (start, end) of a row's bit mask `m` (64 columns per word): columns closer than `gap` are one run.
pub(super) fn runs_of_mask(m: &[u64], gap: usize) -> Vec<(usize, usize)> {
	let mut runs: Vec<(usize, usize)> = Vec::new();
	for (k, &word) in m.iter().enumerate() {
		let mut m = word;
		while m != 0 {
			let tz = m.trailing_zeros();
			let ones = (m >> tz).trailing_ones();
			let s = k * 64 + tz as usize;
			push_run(&mut runs, s, s + ones as usize - 1, gap);
			m = if tz + ones >= 64 { 0 } else { m & !(((1u64 << ones) - 1) << tz) };
		}
	}
	runs
}

/// [b66] Whether columns `x0 .. x1` of mask `m` are clear (no bit set).
pub(super) fn clear_cols(m: &[u64], x0: usize, x1: usize) -> bool {
	(x0..x1).all(|x| m.get(x / 64).is_none_or(|&wd| wd >> (x % 64) & 1 == 0))
}

/// [b66] One segment of a cut in texels: rows `y0 .. y1`, the left piece `l` and the right piece `r` columns wide (0 = none), and the
/// room beside them (`lcap`: the left piece may grow to this column, `rcap`: the right piece may grow until it starts at this column).
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
	pub y0: usize,
	pub y1: usize,
	pub l: usize,
	pub r: usize,
	pub lcap: usize,
	pub rcap: usize,
}

/// [b66] A run of added texels at least this wide (fraction of the width) is world art, not a star: the ship, the nebula, fire.
const BIG: f32 = 0.012;
/// [b66] More added texels than this (fraction of the area that moves) is world art too (a nebula of small specks).
const DENSE: f32 = 0.02;

/// [b66 N1 / F1] The added texels' veto over a cut `cells` (rows from the band's edge; `add`: the added-texel masks of the band's rows,
/// None = none). Two things are drawn wrongly when world art meets a cut: (1) hud_steps.rs stretches each piece's inner column (and,
/// with the middle squeezed, the outer column of rows without a piece) across the fill, so a star there would be a streak: a piece's
/// inner edge moves out (within the room beside it, at most `reach` columns) to clear columns, else no cut; (2) the art itself is moved
/// with a piece or squeezed with the middle (`extend`): a big or dense patch of it (the ship, the nebula, fire) there = no cut. Stars
/// (small specks) may move with the HUD. False = veto. [b68 n3-67] The last-row check of build 66 (`last_row`, HUD scale below 100 %) is
/// gone: hud_steps.rs no longer stretches a piece's last row (build 67 S), so it only vetoed cuts for nothing.
pub(super) fn add_clean(w: usize, cells: &mut [Cell], add: &[Option<Vec<u64>>], extend: bool, reach: usize) -> bool {
	let clear = |y0: usize, y1: usize, x0: usize, x1: usize| (y0..y1).all(|y| add.get(y).and_then(|m| m.as_deref()).is_none_or(|m| clear_cols(m, x0, x1)));
	for c in cells.iter_mut() {
		if c.l > 0 {
			match (c.l..=(c.l + reach).min(c.lcap).min(w - c.r.min(w)).max(c.l)).find(|&l| clear(c.y0, c.y1, l - BAND, l)) {
				Some(l) => c.l = l,
				None => return false,
			}
		} else if extend && !clear(c.y0, c.y1, 0, BAND) {
			return false;
		}
		if c.r > 0 {
			let most = (c.r + reach).min(w - c.rcap.min(w)).min(w - c.l.min(w)); // [b67 n4] l + r never exceeds the width
			match (c.r..=most.max(c.r)).find(|&r| clear(c.y0, c.y1, w - r, (w - r + BAND).min(w))) {
				Some(r) => c.r = r,
				None => return false,
			}
		} else if extend && !clear(c.y0, c.y1, w - BAND, w) {
			return false;
		}
	}
	let Some(last) = cells.last().copied() else { return true };
	let big = ((BIG * w as f32) as usize).max(3);
	let (mut n, mut area) = (0usize, 0usize);
	// The rows that move, and with the middle squeezed the row below them (art across the cut line).
	let rows = last.y1 + extend as usize;
	for y in 0..rows.min(add.len()) {
		let c = cells.iter().find(|c| c.y0 <= y && y < c.y1).copied().unwrap_or(last);
		let parts: [(usize, usize); 2] = if extend { [(0, w), (w, w)] } else { [(0, c.l.min(w)), (w - c.r.min(w), w)] };
		area += parts.iter().map(|p| p.1 - p.0).sum::<usize>();
		let Some(m) = add[y].as_deref() else { continue };
		for (s, e) in runs_of_mask(m, 1) {
			for &(p0, p1) in &parts {
				let (a, b) = (s.max(p0), (e + 1).min(p1));
				if b > a {
					if b - a >= big {
						return false;
					}
					n += b - a;
				}
			}
		}
	}
	n as f32 <= DENSE * area as f32
}

/// [b66 m2] The Original HUD's overlay (`rgba`, premultiplied coverage): a texel covers when its alpha is above 8, it is added light
/// (fire, glows drawn additively) when it covers nothing and is coloured above `ADD_MIN`.
pub(super) struct OvTest<'a> {
	pub rgba: &'a [u8],
}

impl OvTest<'_> {
	fn px(&self, i: usize) -> [u8; 4] {
		self.rgba.get(i * 4..i * 4 + 4).map_or([0; 4], |p| [p[0], p[1], p[2], p[3]])
	}
	pub fn cover(&self, i: usize) -> bool {
		self.px(i)[3] > 8
	}
	pub fn add(&self, i: usize) -> bool {
		let p = self.px(i);
		p[3] <= 8 && p[0].max(p[1]).max(p[2]) > ADD_MIN
	}
}

impl super::Opaque for OvTest<'_> {
	fn at(&self, w: usize, y: usize, x: usize) -> bool {
		self.cover(y * w + x)
	}
	fn add_row(&self, w: usize, y: usize) -> Option<Vec<u64>> {
		let mut m = vec![0u64; w.div_ceil(64)];
		for x in 0..w {
			if self.add(y * w + x) {
				m[x / 64] |= 1 << (x % 64);
			}
		}
		Some(m)
	}
}
