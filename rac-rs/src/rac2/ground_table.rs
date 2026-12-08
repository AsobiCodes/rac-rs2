//! [PC] R&C2's snow and sand terrain textures (engine `Pack::ground`, viewer/groundfx): footprints and kicked-up puffs on them. By
//! texture identity (engine `viewer::metal_texture_hash` of the original decoded texture), picked by eye from the level contact sheets
//! of lane snow (near-LOD terrain textures with walkable area). One table for every level: an identity names the same image anywhere.
use rac_engine::ground_rows::{row, GroundKind::{Dirt, Sand, Snow}, GroundRow};

pub static ROWS: &[GroundRow] = &[
	// Barlow (level 4) sand
	row(0x4a6262076cd0a790, Sand),
	row(0x901279b441756616, Sand),
	row(0x14f060954a6ab621, Sand),
	row(0x522959f331bfdfcf, Sand),
	row(0x448240a2a0317cec, Sand),
	// USA disc (SCUS-97268): level 4 was re-quantised, so the biggest sand (0x4a6262076cd0a790, terrain slot 20) has this hash there (build 89 G; same slot + size,
	// the PAL disc never has it)
	row(0x1b1549bd1687b8f0, Sand),
	// Tabora (level 8) dunes
	row(0xca7617589e302b61, Sand),
	// Siberius (level 7) snow (the blue frost ice 0x8624c69b0e3332ce is left out)
	row(0x268e2e8adb1595c3, Snow),
	row(0x6be54d1b36951b5c, Snow),
	row(0x2ebf830edfbb19d5, Snow),
	row(0x6b56ec70a1e5414f, Snow),
	row(0xc9f2e598be2f792c, Snow),
	row(0xa4417628699466b1, Snow),
	// Grelbin (level 19) snow
	row(0x715b4aac22385d6b, Snow),
	row(0x7d7d45350ebcedb7, Snow),
	row(0x9a7c259ecac81ae2, Snow),
	row(0x194375709aa5ad62, Snow),
	row(0xc12363fc2d4e66a1, Snow),
	row(0xb10d01d0fbd4dfd8, Snow),
	row(0x6ac4a9ec8ac84df3, Snow),
	row(0xa71f3beeaa56db62, Snow),
	row(0xdadda8724875ba67, Snow),
	row(0x04e56f3b20763513, Snow),
	row(0x68b3bae51a431bc3, Snow),
	row(0x9da50a67ea9c89d0, Snow),
	row(0xe50bf4b210208dd8, Snow),
	row(0xe6f7993a0c7a3ae4, Snow),
	row(0xdbbe60f13231b80e, Snow),
	row(0x721d5898eb42b50e, Snow),
	// build 89 (R33): 11 more snow textures the first pass missed (area 5100..5700, rows 16..26 of the level 19 sheet); the blue ice 0x9d8a96c57174fbaa / 0x0348b10851867df6 and frost 0xedf087b9f299c136 stay out
	row(0xaff236070ae9df45, Snow),
	row(0x8f1d245db79a2dc2, Snow),
	row(0x8ba3068ce1a0fb35, Snow),
	row(0x09035c910988fd98, Snow),
	row(0x9eb119c6dba076eb, Snow),
	row(0x7e5bc5ed97ed7462, Snow),
	row(0x00954b0234b242d1, Snow),
	row(0x9b98f79b5a3f4de9, Snow),
	row(0x5b595567604efab9, Snow),
	row(0x95b40b9c6c5f1f4f, Snow),
	row(0x22a46a97807690ca, Snow),
	// Oozla (level 1) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x23f8ea39912889df, Dirt),
	row(0xfa3d70214d52ceb1, Dirt),
	row(0xb972e27753c635d1, Dirt),
	row(0xea12e0abfb8f54b7, Dirt),
	row(0x01974a505b41b5b9, Dirt),
	row(0xd103a4f047cc60af, Dirt),
	row(0x66983c7296e118a0, Dirt),
	row(0x5e29402aba870587, Dirt),
	row(0x67a3b088e22b5b59, Dirt),
	row(0x62430cdfce4f18c9, Dirt),
	row(0x6215a4678c3a86cc, Dirt),
	row(0x531e8b21f03554bf, Dirt),
	// Barlow (level 4) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x8092a3ece5efd63a, Dirt),
	row(0xcdcc9aa689c91686, Dirt),
	row(0x4d6968617c3d98db, Dirt),
	row(0xa06b998814a9bd2e, Dirt),
	row(0x06f025b139512fae, Dirt),
	row(0xe61fd18a1ecc4865, Dirt),
	row(0x7c070432da6051d2, Dirt),
	row(0x378e43fa5faa240d, Dirt),
	row(0x44fa9334b0cc34c7, Dirt),
	row(0x068c2991ed465712, Dirt),
	// Tabora (level 8) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x4d878c7e18c1fc2e, Dirt),
	row(0x627161463218d060, Dirt),
	// Todano (level 12) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x4bd61142445c5119, Dirt),
	row(0xc8aeb9b7f4a352bf, Dirt),
	row(0x86c6b3e15afacb0e, Dirt),
	row(0x935a943ba8af0715, Dirt),
	row(0x84f90e269fecd4ed, Dirt),
	// Snivelak (level 16) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0xbb5841d0cae2a494, Dirt),
	row(0x4131c9da68927c58, Dirt),
	row(0x7c10ab10c2c556f6, Dirt),
	row(0x1c79029750e26da0, Dirt),
	row(0x0b71ae1c37613a14, Dirt),
	row(0xc1de67f9e6ff573c, Dirt),
	row(0x7486981eee18bb5b, Dirt),
	// Damosel (level 18) dirt ([b103] R56: a sand crater wearing the dirt; census rac2/ground_dirt.rs)
	row(0x2c67ff4c48d2b600, Dirt),
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_texture_is_listed_once() {
		let mut t: Vec<u64> = ROWS.iter().map(|r| r.tex).collect();
		t.sort_unstable();
		t.dedup();
		assert_eq!(t.len(), ROWS.len());
		assert!(ROWS.iter().any(|r| r.kind == Snow) && ROWS.iter().any(|r| r.kind == Sand) && ROWS.iter().any(|r| r.kind == Dirt));
	}

	#[test]
	fn dirt_rows_answer_dirt() {
		// [b103] R56: Oozla mud and Barlow's dirt (PAL and its USA twin) are Dirt; a Barlow sand row stays Sand.
		use rac_engine::ground_rows::{kind_of, GroundKind};
		for t in [0x23f8ea39912889df, 0x7c070432da6051d2, 0x378e43fa5faa240d, 0x44fa9334b0cc34c7, 0x068c2991ed465712] {
			assert_eq!(kind_of(ROWS, t), Some(GroundKind::Dirt), "{t:#x}");
		}
		assert_eq!(kind_of(ROWS, 0x4a6262076cd0a790), Some(GroundKind::Sand));
	}
}
