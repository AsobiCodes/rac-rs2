//! [J2T2] Where the modern pages' RAM words sit on the JAPAN disc (`disc_usa::va` / `lookup` under `as_jp`).
use crate::disc_usa::{lookup, tests::as_jp, SCOPE_BOOT};

const WORDS: &[(&str, u32)] = &[
	("MANAGER", crate::modern_screen::MANAGER),
	("TITLE_CURSOR", crate::modern_screen::TITLE_CURSOR),
	("TITLE_STATE", crate::modern_screen::TITLE_STATE),
	("TITLE_MODE", crate::modern_screen::TITLE_MODE),
	("BOLTS", crate::modern_screen::BOLTS),
	("LEVEL", crate::modern_screen::LEVEL),
	("LANG_WORD", crate::modern_screen::LANG_WORD),
	("SUBS_ON", crate::addrs::SUBS_ON),
	("CARD_TYPE", 0x1bacc0),
	("CARD_STATE", 0x1a74a0),
	("CARD_DRAWN", 0x1bacdc),
	("OWNED", 0x1a7b80),
	("MOD_FLAGS", 0x1a7b08),
	("XP", 0x1398e8),
	("NG_FLAG", 0x1a7a92),
	("RARITANIUM", 0x1a7a84),
	("CRYSTALS", 0x1a7aa2),
	("MOONSTONES", 0x1a7aa4),
	("PLAT_FLAGS", 0x19b2f8),
	("PLAT_USED", 0x1396c8),
	("LEVEL_CHANGE", 0x1a7304),
	("LOAD_SCREEN", 0x152ca2),
	("PIC_TABLE", 0x14c9d0),
	("LOAD_KIND", 0x1ab0d8),
	("SAVE_KIND", 0x1ab108),
	("SLOTS", 0x139490),
	("MAP_MODE", 0x1a8f80),
	("MAP_MODE_L1", 0x1a8fc0),
	("ORDER", 0x1399c8),
	("VIBRATION", 0x1a7c3a),
	("QS_PAUSE", 0x1a7c3b),
	("HELP_TEXT", 0x1a7c1d),
	("HELP_VOICE", 0x1a7c1c),
	("SFX", 0x1a7c28),
	("MUSIC", 0x1a7c24),
	("STEREO", 0x1a7c20),
	("RING_PTR", 0x1a91a0),
	("SHACK_CUR", 0x22f140),
	("SHACK_STAGE", 0x22f144),
	("SHACK_MASK", 0x1a7b78),
	("SHACK_PARTS", 0x2a0ad0),
	("SHACK_COSTS", 0x2a1390),
	("SLOT_MAP", 0x1395e8),
	("AMMO", 0x139708),
	("GP", 0x1af070),
];

#[test]
fn print_places() {
	as_jp(|| {
		for (n, pal) in WORDS {
			let (b, kb) = lookup(SCOPE_BOOT, *pal);
			let (l0, k0) = lookup(0, *pal);
			let (l24, k24) = lookup(24, *pal);
			eprintln!("PLACE {n} pal {pal:#x} boot {b:#x} {kb} scope0 {l0:#x} {k0} scope24 {l24:#x} {k24}");
		}
	});
}

/// [C] JP pause (t1dump ram03060) vs PAL pause (b71 d_pa_pal ram03100) and the two titles (690 / 640): the option-byte block
/// 0x1a7b90..0x1a7bd0 equals PAL 0x1a7c10.. byte for byte except PAL_FLAG; manager word 0x1a904c = 0x1fb8000 as PAL; level word
/// -1 at the title; title state 4 at boot 0x1f6740; mode word 3 at boot 0x1a8bb0 (PAL 4, both accepted) - J2T2 scratchpad cmpw.py.
#[test]
fn jp_places_seen_in_the_dumps() {
	as_jp(|| {
		for (pal, sc, jp) in [
			(crate::modern_screen::MANAGER, 0u8, 0x1a904cu32),
			(crate::modern_screen::MANAGER, SCOPE_BOOT, 0x1a901c),
			(crate::modern_screen::TITLE_STATE, SCOPE_BOOT, 0x1f6740),
			(crate::modern_screen::TITLE_MODE, SCOPE_BOOT, 0x1a8bb0),
			(crate::modern_screen::LEVEL, 0, 0x1a79f8),
			(crate::modern_screen::BOLTS, 0, 0x1a7a00),
			(crate::modern_screen::LANG_WORD, 0, 0x1a7bbc),
			(crate::addrs::SUBS_ON, 0, 0x1a7b9e),
			(crate::addrs::SUBS_ON, SCOPE_BOOT, 0x1a7b9e),
		] {
			assert_eq!(lookup(sc, pal), (jp, true), "{pal:#x} scope {sc}");
		}
	});
}

/// [J2T3, C] Pinned by the find-out runs on rc2jp_2.exe (`scratch_jp\rc2\runs\t3title2`, `t3card2`, `t3shack3`; dumps `t3*_ram`;
/// tools `rc2\tools\j2t3\diffw.py`, `kind.py`, `shack.py`):
/// - title cursor: the only RAM word 0 at field 690 and 2 at 800 / 1000 after two Downs (Options lit in the shots);
/// - card box (no card, New Game at 700): boot 0x1babc0 = 1 from 760 on (box in the shots, PAL 0x1bacc0 = 1 the same), 0x1babdc
///   counts one per field (0x3b, 0x95, 0xef, 0x12b), 0x1a7420 = 0xd (PAL 0x1a74a0 = 0xd with its box);
/// - Load / Save kinds: the title page records with page id 31 hold 0x1ab028 (Load, record 0x264cb8) and 0x1ab058 (Save, 0x264de8)
///   at +0xf0, the same record pattern as PAL's 0x260b58 / 0x260c88;
/// - Ship Shack (level 24): 0x2330c0 = 5, 6, 7 after two Rights; 0x2330c4 = 0 browse, 2 with the "not enough" box; game mode
///   0x1a8f00 = 5; part rows at 0x2a4bb0 hold PAL's text ids (0xffb/0x10d5 ...), costs at 0x2a5470 hold the 60 / 45 the shots show;
/// - gp: crt0's gp is 0x1aeff0 (NOTES_JP.md), and gp - 0x75f0 = the JP bolts word 0x1a7a00 (`modern_vendor_hand::buy_all`).
/// The card words' LEVEL places (0x1bac40 / 0x1bac5c) are the map's vote only [I]: no level dump with a card box.
#[test]
fn jp_places_seen_in_the_find_out_runs() {
	as_jp(|| {
		for (pal, sc, jp) in [
			(crate::modern_screen::TITLE_CURSOR, SCOPE_BOOT, 0x1ff6a38u32),
			(0x1bacc0, SCOPE_BOOT, 0x1babc0),
			(0x1bacdc, SCOPE_BOOT, 0x1babdc),
			(0x1a74a0, SCOPE_BOOT, 0x1a7420),
			(crate::modern_load::LOAD_KIND, SCOPE_BOOT, 0x1ab028),
			(crate::modern_load::SAVE_KIND, SCOPE_BOOT, 0x1ab058),
			(crate::modern_shack::CUR, 24, 0x2330c0),
			(crate::modern_shack::STAGE, 24, 0x2330c4),
			(crate::modern_shack::PARTS, 24, 0x2a4bb0),
			(crate::modern_shack::COSTS, 24, 0x2a5470),
			(0x1a8f80, 24, 0x1a8f00),
			(crate::modern_vendor_find::GP, 24, 0x1aeff0),
			(crate::modern_vendor_find::GP, 0, 0x1aeff0),
		] {
			assert_eq!(lookup(sc, pal), (jp, true), "{pal:#x} scope {sc}");
		}
		assert_eq!(0x1aeff0 - 0x75f0, 0x1a7a00, "gp - BOLTS_GP = the JP bolts word");
	});
}

/// [J2T3] Diagnostic on a JP find-out dump (skipped when the file is not on this PC): the vendor finder on level 2 with the shop
/// open (`runs\t3vend`, dump 3660). Run with --nocapture; prints the words and their values.
#[test]
fn vendor_finder_on_a_jp_dump() {
	let Ok(ram) = std::fs::read(r"./scratch_jp\rc2\runs\t3vend_ram\ram03660.bin") else { return };
	as_jp(|| {
		let rd = |a: u32| ram.get(a as usize..a as usize + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
		let hit = crate::modern_vendor_find::find(&ram, 2);
		eprintln!("JPVENDOR {hit:x?}");
		let (_, w) = hit.expect("the JP level-2 overlay holds the quantity prompt");
		eprintln!("JPVENDOR cur {} stage {} qty {} table+22 price {}", rd(w.cur), rd(w.stage), rd(w.qty), rd(w.table + 22 * 0xe0 + 0x80));
	});
}
