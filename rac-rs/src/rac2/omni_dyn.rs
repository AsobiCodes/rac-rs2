//! R&C2's moving data for the script-mod loader (build 58 O). The binding of a game with fixed addresses names them in `omni_bind/rac2.json`;
//! two things of R&C2 are not fixed: the hero's moby record (a pointer cell, the record sits wherever the level put it) and the level's moby
//! table (its three cells move with the level overlay). The binding names them as window addresses (engine `omni::window`): reference
//! `HERO + k` is byte `k` of the hero's record, reference `POOL + 4 * i` is cell `i` of the moby table. `map` is the mapper the engine
//! calls for those (`game_ext::set_dyn_window`); None = not available now (no hero: loading, ship menus, the title).
//!
//! Facts [C, rac2/notes_gamefacts.md and `modcam_who.rs`; checked on bank states 0012 / 0310 / 0221 / 0144]: the hero moby pointer is the word
//! at 0x18c130 in every level (class 0 = Ratchet, 0x57 = Clank in his sections); the moby table cells are (start, end, end of the spawned
//! records), start = Ratchet's record, found by `Addrs::find`'s shape rule; a record is 0x100 bytes: position +0x10, slot byte +0x20 (0xff
//! ends the walk, 0xfd and above unused), class header pointer +0x24, class id u16 at +0xaa, draw basis rows +0xc0 / 0xd0 / 0xe0.

use std::sync::Mutex;

/// Window references of this pack (the engine's window is `0x4000_0000 + reference`, below 16 MiB; no data map entry exists for R&C2).
pub const HERO: u32 = 0x00E0_0000;
pub const POOL: u32 = 0x00E1_0000;
/// [b78 I] The level's item record table (`omni_dyn_items`): reference `ITEMS + 0xe0 * id + k`.
pub const ITEMS: u32 = 0x00E2_0000;
/// [b78 P] A mod's per-slot level badge (`modern_grid_badge`): reference `BADGE + slot` = badge, `BADGE + 0x40 + slot` = progress 0..255.
pub const BADGE: u32 = 0x00E3_0000;
/// The hero's record is 0x100 bytes; the table has three cells.
const HERO_LEN: u32 = 0x100;
const POOL_LEN: u32 = 12;

fn rd32(ram: &[u8], a: usize) -> Option<u32> {
	ram.get(a..a.checked_add(4)?).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The hero's record (RAM offset): the controlled moby when it is a plausible live record, else None.
pub fn hero(ram: &[u8]) -> Option<u32> {
	let p = rd32(ram, crate::disc_usa::va(crate::modcam_who::HERO_MOBY) as usize)?;
	crate::modcam_who::at(ram, p).map(|w| w.moby)
}

/// A table shape check (cheap): the cells at `cells` hold start, end, end of spawned; the first record is Ratchet's (class 0, slot 0).
fn shaped(ram: &[u8], cells: u32) -> bool {
	let w = |k: u32| rd32(ram, (cells + k) as usize).map(|v| v & 0x01ff_ffff);
	let (Some(s), Some(e), Some(e2)) = (w(0), w(4), w(8)) else { return false };
	s % 16 == 0
		&& e > s
		&& e2 >= e
		&& (e - s) % 0x100 == 0
		&& (e as usize) < ram.len()
		&& ram.get(s as usize + 0x20) == Some(&0)
		&& ram.get(s as usize + 0xaa..s as usize + 0xac) == Some(&[0, 0][..])
}

/// The last table found: (level word, cells address). The shape search is a scan of the overlay's data, so it runs again only when the
/// level changed or the cached cells no longer have the table's shape.
static CACHE: Mutex<Option<(i32, u32)>> = Mutex::new(None);

/// The moby table's cells (RAM address) of the level that runs, None outside a level or when no table has the shape.
pub fn pool_cells(ram: &[u8]) -> Option<u32> {
	let level = rd32(ram, ee_oracle::rc2::level_addr() as usize)? as i32;
	if !(0..27).contains(&level) {
		return None;
	}
	let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some((l, cells)) = *c {
		if l == level && shaped(ram, cells) {
			return Some(cells);
		}
	}
	let cells = crate::addrs::Addrs::find(ram).map(|a| a.moby).filter(|&a| shaped(ram, a));
	*c = cells.map(|a| (level, a));
	cells
}

/// The engine's window mapper for R&C2 (see the module text).
pub fn map(ram: &[u8], reference: u32, len: u32) -> Option<u32> {
	let len = len.max(1);
	if (HERO..HERO + HERO_LEN).contains(&reference) {
		let k = reference - HERO;
		return (k + len <= HERO_LEN).then(|| hero(ram)).flatten().map(|h| h + k);
	}
	if (POOL..POOL + POOL_LEN).contains(&reference) {
		let k = reference - POOL;
		return (k % 4 == 0 && k + len <= POOL_LEN).then(|| pool_cells(ram)).flatten().map(|c| c + k);
	}
	if (ITEMS..ITEMS + crate::omni_dyn_items::LEN).contains(&reference) {
		return crate::omni_dyn_items::map(ram, reference - ITEMS, len);
	}
	if (BADGE..BADGE + crate::modern_grid_badge::LEN).contains(&reference) {
		return crate::modern_grid_badge::map(reference - BADGE, len);
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;

	fn put(ram: &mut [u8], a: u32, v: u32) {
		ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
	}

	/// A RAM with a level word, the hero pointer, one hero record and a table of three records.
	fn ram() -> Vec<u8> {
		let mut r = vec![0u8; 32 << 20];
		put(&mut r, ee_oracle::rc2::LEVEL, 7);
		put(&mut r, 0x18c130, 0x1a9fa40);
		for (k, v) in [490.0f32, 227.9, 217.6].iter().enumerate() {
			put(&mut r, 0x1a9fa40 + 0x10 + 4 * k as u32, v.to_bits());
		}
		put(&mut r, 0x1b22dc, 0x1a9fa40);
		put(&mut r, 0x1b22dc + 4, 0x1a9fa40 + 0x300);
		put(&mut r, 0x1b22dc + 8, 0x1a9fa40 + 0x400);
		r
	}

	#[test]
	fn the_hero_window_follows_the_pointer_cell() {
		let r = ram();
		assert_eq!(map(&r, HERO + 0x10, 4), Some(0x1a9fa50));
		assert_eq!(map(&r, HERO, 0x100), Some(0x1a9fa40));
		assert_eq!(map(&r, HERO + 0xfc, 8), None, "a span past the record");
		assert_eq!(map(&r, HERO + 0x100, 4), None);
	}

	#[test]
	fn no_hero_means_no_address_never_ram_word_zero() {
		let mut r = ram();
		put(&mut r, 0x18c130, 0);
		assert_eq!(hero(&r), None);
		assert_eq!(map(&r, HERO + 0x10, 4), None);
		put(&mut r, 0x18c130, 0x1a9fa40);
		r[0x1a9fa40 + 0x20] = 0xfe;
		assert_eq!(map(&r, HERO + 0x10, 4), None, "a deleted record is no hero");
	}

	#[test]
	fn the_pool_cells_need_the_tables_shape_and_a_level() {
		let mut r = ram();
		assert!(shaped(&r, 0x1b22dc));
		assert!(!shaped(&r, 0x1b22e0));
		assert_eq!(map(&r, POOL + 2, 4), None, "an unaligned cell");
		assert_eq!(map(&r, POOL + 8, 8), None, "a span past the cells");
		put(&mut r, ee_oracle::rc2::LEVEL, 0xffff_ffff);
		assert_eq!(pool_cells(&r), None, "no level");
	}

	/// On a state of the bank (skipped when the bank is not on this PC): the hero's record is the first record of the found table (Ratchet) and
	/// the hero's position is finite; level 3's Clank section 0144 names Clank (class 0x57).
	#[test]
	fn on_the_bank_states_the_hero_and_the_table_agree() {
		for (state, class) in [("0012", 0u16), ("0310", 0), ("0144", 0x57)] {
			let Ok(ram) = std::fs::read(format!("DEVTREE/rac2/states/fg1/{state}/eeMemory.bin")) else { return };
			let h = hero(&ram).expect("a hero");
			assert_eq!(u16::from_le_bytes([ram[h as usize + 0xaa], ram[h as usize + 0xab]]), class, "state {state}");
			let cells = pool_cells(&ram).expect("a table");
			let first = rd32(&ram, cells as usize).unwrap() & 0x01ff_ffff;
			if class == 0 {
				assert_eq!(first, h, "state {state}: the table starts at the hero");
			}
			assert_eq!(map(&ram, POOL, 4), Some(cells));
		}
	}

	/// The engine's moby query through R&C2's binding on bank states: the hero is found by class, the nearest list starts with it, and the
	/// enemy / registry flags answer -1 (not supported), never an empty list.
	#[test]
	fn the_moby_query_runs_through_the_binding_on_the_bank() {
		use rac_engine::omni::{cabi::OmniMobyQuery, mobys};
		let def = rac_engine::omni::binding::Binding::parse(crate::omni_bind::BINDING).unwrap().mobys.unwrap();
		for state in ["0012", "0310"] {
			let Ok(ram) = std::fs::read(format!("DEVTREE/rac2/states/fg1/{state}/eeMemory.bin")) else { return };
			let tr = |a: u32, l: u32| map(&ram, a - rac_engine::omni::window::OVERLAY_WINDOW, l);
			let mut q = OmniMobyQuery { n_classes: 1, max: 8, ..Default::default() };
			q.classes[0] = 0;
			let mut out = [0u32; 8];
			let n = mobys::run_query(&def, &ram, &tr, &q, &mut out);
			assert!(n >= 1, "state {state}: class 0 (Ratchet) is in the table");
			assert_eq!(out[0], hero(&ram).unwrap(), "state {state}");
			let h = hero(&ram).unwrap();
			let p = [0, 4, 8].map(|k| f32::from_bits(rd32(&ram, (h + 0x10 + k) as usize).unwrap()));
			let mut near = OmniMobyQuery { flags: mobys::Q_NEAR, max: 4, near: p, ..Default::default() };
			near.radius = 0.0;
			let n = mobys::run_query(&def, &ram, &tr, &near, &mut out);
			assert!(n >= 2, "state {state}: a level has more than the hero");
			assert_eq!(out[0], h, "the nearest moby to the hero is the hero");
			let enemy = OmniMobyQuery { flags: mobys::Q_ENEMY, max: 4, ..Default::default() };
			assert_eq!(mobys::run_query(&def, &ram, &tr, &enemy, &mut out), -1);
			assert_eq!(mobys::run_valid(&def, &ram, &tr, h), 1);
			assert_eq!(mobys::run_valid(&def, &ram, &tr, h + 4), 0);
		}
	}
}
