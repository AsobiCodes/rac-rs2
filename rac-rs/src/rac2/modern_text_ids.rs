//! [b71 M] The game's text ids on the disc that runs. The pack names every text by its PAL (SCES-51607) id; the USA disc
//! (SCUS-97268 v2.00) numbers most of them anew (PAL 0xb62 "Weapons" = USA 0x2be7, PAL 0xc0d "Saving Data" = USA 0x2c92).
//! Both discs' text tables hold the same records in the same order (2303 at the title, 2185 on Aranos; 2266 / 2147 strings equal by
//! position, the rest is the USA game name and wording) [C: RAM dumps b71/m/d_ng_* 640 and d_pa_* 3600, b71/m/tpos.py], so the
//! record at the same place names the same text: `RUNS` holds those pairs as runs of consecutive PAL ids with one delta
//! (b71/m/gen_text_ids.py; the USA side of the runs does not overlap). `tid` = PAL id -> id on this disc (a lookup in RAM),
//! `untid` = an id read from RAM -> PAL id (to compare with the pack's constants). PAL: both return the id unchanged; an id outside
//! every run is returned unchanged on USA too.
use crate::disc_usa::usa;

/// (first PAL id, last PAL id, USA id - PAL id).
const RUNS: [(u32, u32, i32); 56] = [
	(0x9a9, 0xa45, 0), (0xa46, 0xaa9, 10346), (0xaaa, 0xad1, 10347), (0xad2, 0xad2, 10348), (0xad3, 0xad3, 10346), (0xad4, 0xae4, 10347),
	(0xb10, 0xb5e, 0), (0xb5f, 0xb76, 8325), (0xb78, 0xb82, 8325), (0xb85, 0xc19, 8325), (0xc1a, 0xc2f, 8326), (0xc31, 0xc33, 8326),
	(0xc38, 0xc5f, 8326), (0xc61, 0xc7d, 8326), (0xce5, 0xcf3, 8326), (0xe09, 0xe14, 8049), (0xe33, 0xe43, 8049), (0xe45, 0xeec, 8049),
	(0xeed, 0xfda, 8050), (0xfdb, 0xfea, 8051), (0xfeb, 0x108a, 8066), (0x108c, 0x10d7, 8066), (0x10dc, 0x10fd, 8062), (0x10ff, 0x1123, 8068),
	(0x1124, 0x114f, 8332), (0x1152, 0x1351, 0), (0x13ba, 0x13ba, 6373), (0x13c1, 0x13c1, 6644), (0x13c2, 0x13c2, 6812), (0x13c3, 0x13c3, 7050),
	(0x13c4, 0x13d2, 7066), (0x13d4, 0x13d7, 7336), (0x13d9, 0x13d9, 7336), (0x13db, 0x13de, 7373), (0x13e0, 0x13e2, 7373), (0x13e4, 0x13e8, 7373),
	(0x13ea, 0x13f2, 7373), (0x13f4, 0x1420, 7373), (0x1846, 0x1849, 0), (0x184b, 0x184b, 6082), (0x1a3a, 0x1a3a, 5702), (0x1a3c, 0x1a3c, 5744),
	(0x1a3d, 0x1a3d, 5747), (0x1a3e, 0x1a3e, 5752), (0x1a3f, 0x1a3f, 5761), (0x1b09, 0x1b09, 6155), (0x1b0a, 0x1b21, 6214), (0x1b22, 0x1b24, 0),
	(0x1b25, 0x1b25, 5469), (0x1b26, 0x1b73, 5576), (0x1b74, 0x1b8e, 5736), (0x1b8f, 0x1bca, 0), (0x1bd3, 0x1bd3, 5520), (0x1bdc, 0x1bdc, 5510),
	(0x1be0, 0x1be3, 5508), (0x1be4, 0x1be4, 6022),
];

/// Pure: the USA id of PAL id `pal` (unchanged outside every run).
pub fn usa_of(pal: u32) -> u32 {
	RUNS.iter().find(|r| (r.0..=r.1).contains(&pal)).map_or(pal, |r| (pal as i64 + r.2 as i64) as u32)
}

/// Pure: the PAL id of USA id `id` (unchanged outside every run).
pub fn pal_of(id: u32) -> u32 {
	RUNS.iter()
		.find(|r| ((r.0 as i64 + r.2 as i64) as u32..=(r.1 as i64 + r.2 as i64) as u32).contains(&id))
		.map_or(id, |r| (id as i64 - r.2 as i64) as u32)
}

/// The id of PAL text `pal` on the disc that runs.
#[inline]
pub fn tid(pal: u32) -> u32 {
	if usa() { usa_of(pal) } else { pal }
}

/// Pure: the PAL id of USA id `id`, None when `id` lies in no run's USA range.
pub fn pal_of_strict(id: u32) -> Option<u32> {
	RUNS.iter()
		.find(|r| ((r.0 as i64 + r.2 as i64) as u32..=(r.1 as i64 + r.2 as i64) as u32).contains(&id))
		.map(|r| (id as i64 - r.2 as i64) as u32)
}

/// The PAL id of a text id read from RAM on the disc that runs. [b72 F m1] On USA an id outside every run's USA range is None
/// (it names no known PAL text, so `tid(untid(x))` can never move a raw id onto another record). PAL: the id itself.
#[inline]
pub fn untid(id: u32) -> Option<u32> {
	if usa() { pal_of_strict(id) } else { Some(id) }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn pairs_from_the_dumps() {
		// [C] b71/m/tpos_*.tsv: Weapons / Gadgets, Saving / Loading Data, title rows, planet names, Camera row.
		for (p, u) in [(0xb62, 0x2be7), (0xb63, 0x2be8), (0xc0d, 0x2c92), (0xc0e, 0x2c93), (0xb45, 0xb45), (0x1b22, 0x1b22), (0xa46, 0x32b0)] {
			assert_eq!(usa_of(p), u, "{p:#x}");
			assert_eq!(pal_of(u), p, "{u:#x}");
		}
	}

	#[test]
	fn runs_invert_and_pal_is_identity() {
		for r in RUNS {
			for p in r.0..=r.1 {
				assert_eq!(pal_of(usa_of(p)), p);
			}
		}
		assert!(RUNS.windows(2).all(|w| w[0].1 < w[1].0));
		for id in [0xb62u32, 0xc0d, 0x2be7, 0x5] {
			assert_eq!(tid(id), id);
			assert_eq!(untid(id), Some(id));
		}
		crate::disc_usa::tests::as_usa(|| {
			assert_eq!(tid(0xb62), 0x2be7);
			assert_eq!(untid(0x2c92), Some(0xc0d));
		});
	}

	#[test]
	fn a_raw_usa_id_inside_a_pal_range_but_outside_every_usa_range_is_none() {
		// 0xa50 is inside PAL run 0xa46..0xaa9 but no USA range (that run's USA side is 0x32b0..), so pal_of passes it through.
		let id = 0xa50;
		assert!(!RUNS.iter().any(|r| ((r.0 as i64 + r.2 as i64) as u32..=(r.1 as i64 + r.2 as i64) as u32).contains(&id)));
		assert_eq!(pal_of(id), id);
		assert_eq!(pal_of_strict(id), None);
		crate::disc_usa::tests::as_usa(|| assert_eq!(untid(id), None));
		assert_eq!(untid(id), Some(id)); // PAL unchanged
	}
}
