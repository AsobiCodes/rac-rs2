//! [b78 I] The level's item record table as a window for the script-mod loader (`omni_dyn::ITEMS`): reference `ITEMS + 0xe0 * id + k` is byte
//! `k` of item record `id`. The table sits at a different address in each level image (notes_weapon_levels.md section 8), so the base is
//! found by content (`modern_grid::find_items`: records 22 / 26 / 39, text ids through `tid`, so PAL and USA) and kept per level; a cached
//! base is checked again on every call (`item_tab_ok`), so a table that is gone (level load) answers None, never a stale address.
//! Writable like any window: the mod writes +0x6c (the XP threshold) of a record.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::modern_grid::{find_items, item_tab_ok, REC_SIZE};

/// Records the window covers: retail's 119 records, ids 0..0x76 (the weapon chains reach 0x76). [b78 review M1] Not 0x80: the next data
/// (boot DAT_002403c0 = 0x239ba0 + 119 * 0xe0, an (id, value) list ended by -2 that retail walks) must stay out of a mod's reach.
pub const RECORDS: u32 = 0x77;
pub const LEN: u32 = RECORDS * REC_SIZE;

/// (level key, table base, when a failed scan may run again).
struct Cache {
	key: u32,
	base: Option<u32>,
	retry: Option<Instant>,
}

static CACHE: Mutex<Cache> = Mutex::new(Cache { key: u32::MAX, base: None, retry: None });

/// The table's RAM address in the level that runs. A scan walks 4 MiB of RAM, so a failed one (title, ship menus, load) is not repeated for
/// half a second; a level change scans at once.
pub fn table(ram: &[u8]) -> Option<u32> {
	let level = u32::from_le_bytes(ram.get(ee_oracle::rc2::level_addr() as usize..)?.get(..4)?.try_into().ok()?);
	let key = crate::disc_usa::level_key(level);
	let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
	if c.key != key {
		*c = Cache { key, base: None, retry: None };
	}
	if let Some(b) = c.base.filter(|&b| item_tab_ok(ram, b)) {
		return Some(b);
	}
	c.base = None;
	if c.retry.is_some_and(|t| Instant::now() < t) {
		return None;
	}
	c.base = find_items(ram);
	c.retry = c.base.is_none().then(|| Instant::now() + Duration::from_millis(500));
	c.base
}

/// The window mapper's part: byte `k` of the table, `len` bytes behind it.
pub fn map(ram: &[u8], k: u32, len: u32) -> Option<u32> {
	(k.checked_add(len.max(1))? <= LEN).then(|| table(ram)).flatten().map(|t| t + k)
}

/// Item record `id`'s address (tests, hosts).
pub fn record(ram: &[u8], id: u32) -> Option<u32> {
	(id < RECORDS).then(|| table(ram)).flatten().map(|t| t + id * REC_SIZE)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::omni_dyn::{map as wmap, ITEMS};

	/// The tests share the level cache (CACHE) and its 500 ms retry block: they take turns.
	static TURN: Mutex<()> = Mutex::new(());

	fn rd32(r: &[u8], a: u32) -> u32 {
		u32::from_le_bytes(r[a as usize..a as usize + 4].try_into().unwrap())
	}

	/// The same table through the window and through the scan on several bank states (levels 0, 1, 7, 12 ... ): every byte of every record
	/// read through the mapped address equals the RAM byte, the anchors hold, and the table moves with the level.
	#[test]
	fn the_window_reads_the_ram_bytes_on_several_levels() {
		let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
		let mut bases = std::collections::BTreeSet::new();
		let mut seen = 0;
		for state in ["0012", "0031", "0144", "0221", "0310", "0576"] {
			let Ok(ram) = std::fs::read(format!("./rac2/states/fg1/{state}/eeMemory.bin")) else { continue };
			let t = table(&ram).unwrap_or_else(|| panic!("state {state}: a table"));
			assert!(item_tab_ok(&ram, t));
			bases.insert(t);
			seen += 1;
			for id in [0u32, 22, 30, 60, 71, 0x4f] {
				let w = wmap(&ram, ITEMS + id * REC_SIZE + 0x6c, 4).expect("window");
				assert_eq!(w, t + id * REC_SIZE + 0x6c);
				assert_eq!(rd32(&ram, w), rd32(&ram, record(&ram, id).unwrap() + 0x6c));
			}
			// retail facts: Lancer 30 -> Heavy Lancer 60, threshold 280 (units of 32 XP); the chain links agree both ways
			let r30 = record(&ram, 30).unwrap();
			assert_eq!(i16::from_le_bytes([ram[r30 as usize + 0x4a], ram[r30 as usize + 0x4b]]), 60, "state {state}");
			assert_eq!(rd32(&ram, r30 + 0x6c), 280, "state {state}");
			let r60 = record(&ram, 60).unwrap();
			assert_eq!(i16::from_le_bytes([ram[r60 as usize + 0x4c], ram[r60 as usize + 0x4d]]), 30);
		}
		if seen > 1 {
			assert!(bases.len() > 1, "the table base moves with the level: {bases:x?}");
		}
	}

	#[test]
	fn spans_past_the_table_and_no_table_answer_none() {
		let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
		assert_eq!(map(&[], 0, 4), None);
		let mut ram = vec![0u8; 32 << 20];
		ram[ee_oracle::rc2::level_addr() as usize..][..4].copy_from_slice(&0x7777u32.to_le_bytes()); // its own cache key (tests share the statics)
		assert_eq!(map(&ram, 0, 4), None, "no table in an empty RAM");
		assert_eq!(map(&ram, LEN - 2, 4), None, "a span past the window");
	}
}
