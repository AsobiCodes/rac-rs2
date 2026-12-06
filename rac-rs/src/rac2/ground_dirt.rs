//! [PC] R&C2's DIRT terrain textures (build 103 package D, ledger R56 "also add dirt craters"): earth, mud, soil, ash and
//! grassy dirt where a blast should leave a hole like a sand crater. Same identity as ground_table.rs (engine `viewer::metal_texture_hash`),
//! picked by eye from the per-level contact sheets of the terrain textures (`scratch_rc2_b42\b103\D\sheets`, census `b103\D\picks.tsv`).
//! WIRED in build 103 (D2): every DIRT row is a `row(.., Dirt)` of ground_table.rs (`wire_rows.py`); test-only module. `GRASSY` = flat grass lawns: a hole there
//! is a judgement call (plants may stand on them), kept apart so phase 2 / the user can switch them on or leave them.

/// (texture identity, level it was picked on, what it is). The level is informative only: an identity names the same image anywhere.
pub static DIRT: &[(u64, u32, &str)] = &[
	(0x23f8ea39912889df, 1, "Oozla dark swamp mud; 128x128, terrain on levels 1"),
	(0xfa3d70214d52ceb1, 1, "Oozla purple-brown mud; 128x128, terrain on levels 1"),
	(0xb972e27753c635d1, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0xea12e0abfb8f54b7, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x01974a505b41b5b9, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0xd103a4f047cc60af, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x66983c7296e118a0, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x5e29402aba870587, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x67a3b088e22b5b59, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x62430cdfce4f18c9, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x6215a4678c3a86cc, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x531e8b21f03554bf, 1, "Oozla mud with swamp grass patches; 128x128, terrain on levels 1"),
	(0x8092a3ece5efd63a, 4, "Barlow brown dirt with pebbles; 128x128, terrain on levels 4"),
	(0xcdcc9aa689c91686, 4, "Barlow brown dirt with pebbles; 128x128, terrain on levels 4"),
	(0x4d6968617c3d98db, 4, "Barlow brown dirt with pebbles; 128x128, terrain on levels 4"),
	(0xa06b998814a9bd2e, 4, "Barlow brown soil; 64x64, terrain on levels 4"),
	(0x06f025b139512fae, 4, "Barlow dirt with grass edge; 128x128, terrain on levels 4"),
	(0xe61fd18a1ecc4865, 4, "Barlow dirt with grass edge; 128x128, terrain on levels 4"),
	(0x7c070432da6051d2, 4, "Barlow grass and mud; 128x128, terrain on levels 4"),
	(0x378e43fa5faa240d, 4, "USA disc twin of 0x7c070432da6051d2 (same terrain slot and size, re-quantised image)"),
	(0x44fa9334b0cc34c7, 4, "Barlow grass and mud; 128x128, terrain on levels 4"),
	(0x068c2991ed465712, 4, "USA disc twin of 0x44fa9334b0cc34c7 (same terrain slot and size, re-quantised image)"),
	(0x4d878c7e18c1fc2e, 8, "Tabora brown mining ground (not dune); 128x128, terrain on levels 8"),
	(0x627161463218d060, 8, "Tabora pale brown mining ground; 128x128, terrain on levels 8"),
	(0x4bd61142445c5119, 12, "Todano brown dirt; 128x128, terrain on levels 12"),
	(0xc8aeb9b7f4a352bf, 12, "Todano brown dirt; 128x128, terrain on levels 12"),
	(0x86c6b3e15afacb0e, 12, "Todano dark gravel dirt; 128x128, terrain on levels 12"),
	(0x935a943ba8af0715, 12, "Todano dirt with grass; 128x128, terrain on levels 12"),
	(0x84f90e269fecd4ed, 12, "Todano mossy dirt; 128x128, terrain on levels 12"),
	(0xbb5841d0cae2a494, 16, "Snivelak mossy mud (main ground); 128x128, terrain on levels 16"),
	(0x4131c9da68927c58, 16, "Snivelak terracotta clay; 64x64, terrain on levels 16"),
	(0x7c10ab10c2c556f6, 16, "Snivelak terracotta clay; 64x64, terrain on levels 16"),
	(0x1c79029750e26da0, 16, "Snivelak dark olive mud; 64x64, terrain on levels 16"),
	(0x0b71ae1c37613a14, 16, "Snivelak dark olive mud; 128x128, terrain on levels 16"),
	(0xc1de67f9e6ff573c, 16, "Snivelak olive mud; 128x128, terrain on levels 16"),
	(0x7486981eee18bb5b, 16, "Snivelak olive mud; 128x128, terrain on levels 16"),
	(0x2c67ff4c48d2b600, 18, "Damosel brown cracked dirt; 128x128, terrain on levels 18"),
];

/// Flat grass lawns (optional, see the header).
pub static GRASSY: &[(u64, u32, &str)] = &[
	(0xf9fe7de79f56bb2c, 1, "Oozla swamp grass; 128x128, terrain on levels 1"),
	(0x22a8ffa29d9082b8, 1, "Oozla swamp grass; 128x128, terrain on levels 1"),
	(0x9df307934ff01fa6, 4, "Barlow moss grass; 128x128, terrain on levels 4"),
	(0xbf767e8024d773ab, 4, "USA disc twin of 0x9df307934ff01fa6 (same terrain slot and size, re-quantised image)"),
	(0x226d31fdcaf6dbde, 4, "Barlow moss grass; 128x128, terrain on levels 4"),
	(0xf734a8bac3dd960b, 4, "USA disc twin of 0x226d31fdcaf6dbde (same terrain slot and size, re-quantised image)"),
	(0x562e69e00588c122, 6, "Notak lawn; 128x128, terrain on levels 6"),
	(0x4e29fcf085f8c948, 12, "Todano grass; 128x128, terrain on levels 12"),
	(0x282706a438f56e0f, 12, "Todano grass with dirt spots; 128x128, terrain on levels 12"),
	(0x0647ef18984eb9a4, 18, "Damosel lawn; 128x128, terrain on levels 18"),
	(0x0bcafc3308497398, 18, "Damosel lawn; 128x128, terrain on levels 18"),
	(0xd0291623bf4293a4, 22, "level 22 lawn; 128x128, terrain on levels 22"),
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_dirt_texture_is_listed_once_and_not_as_snow_or_sand() {
		let mut t: Vec<u64> = DIRT.iter().chain(GRASSY).map(|r| r.0).collect();
		t.sort_unstable();
		t.dedup();
		assert_eq!(t.len(), DIRT.len() + GRASSY.len());
		// [b103] D2: every DIRT row is listed in ground_table.rs as Dirt (never as snow / sand), no GRASSY row is listed at all.
		use rac_engine::ground_rows::{kind_of, GroundKind};
		let rows = crate::ground_table::ROWS;
		assert!(DIRT.iter().all(|r| kind_of(rows, r.0) == Some(GroundKind::Dirt)));
		assert!(GRASSY.iter().all(|r| kind_of(rows, r.0).is_none()));
		assert_eq!(rows.iter().filter(|r| r.kind == GroundKind::Dirt).count(), DIRT.len());
	}
}
