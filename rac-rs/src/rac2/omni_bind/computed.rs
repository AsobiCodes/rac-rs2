//! [b79 P1] Host-computed words of R&C2's binding: fields whose value is not one RAM word but a rule over several. They sit in the mod window
//! (`omni::window`, reference `COMPUTED + k`); the engine's `read_mem` asks `read` for a window address before it maps one to RAM
//! (`omni::host::set_dyn_value`, set by `mods_omni::init`), so a mod reads them like any field and nothing is written to the game's RAM.
//! Writes fail (the window mapper `omni_dyn::map` has no RAM behind these references): the fields are read-only.
//!
//! - `rac2.item_table` (u32, reference `ITEM_TABLE`): the game address of item record 0 of the level that runs, the table the `rac2.items`
//!   window maps (`omni_dyn_items::table`); 0 while none is found (title, loads, ship menus).
//! - `rac2.hero.in_hand_slot` (i32, reference `IN_HAND`): the slot retail treats as in hand, the test its weapon-upgrade trigger makes before
//!   it starts the scene [C b79 D3, notes_weapon_levels.md 1.3b, read in all 27 PAL + 27 USA level images]: held slot (0x18b0e8) when the hero
//!   weapon word (0x18a1e0) is != 0 and the class -> slot table (0x1a7418) at item[slot_map[held]].scene_class (+0x0c) holds the held slot;
//!   else -1 (also -1 while the item table is not found or a word is out of range). USA: the same words 0x80 lower, through `va`.
//! - [b80 U] `rac2.pc.upgrade_request` (u32, `UPGRADE_REQUEST`) and `rac2.pc.weapon_cursor` (i32, `WEAPON_CURSOR`): the Upgrade button on
//!   the modern pause Weapons page (`modern_grid_upgrade.rs`: press counter << 8 | item slot; the cursor's owned item slot or -1).
//! - [b82 E] `rac2.pc.sharp_text` (u32, `SHARP_TEXT`): 1 = the mods' text is in the sharp vector font; `rac2.pc.text_advance` (f32,
//!   `TEXT_ADVANCE`): its average letter / digit advance in game pixels at size 1 on the current window (0.0 with the game font).

/// Window reference of the computed words (after `omni_dyn::BADGE`'s 0x00E3_0000).
/// (Written as a shift: a window reference, not a RAM address, so disc_usa_tests' address scan does not take it for one.)
const COMPUTED_PAGE: u32 = 0xe4;
pub const COMPUTED: u32 = COMPUTED_PAGE << 16;
pub const ITEM_TABLE: u32 = COMPUTED;
pub const IN_HAND: u32 = COMPUTED + 4;
/// [b80 U] `rac2.pc.upgrade_request` / `rac2.pc.weapon_cursor` (`modern_grid::upgrade`).
pub const UPGRADE_REQUEST: u32 = COMPUTED + 8;
pub const WEAPON_CURSOR: u32 = COMPUTED + 12;
/// [b80 T/U] `rac2.pc.px_aspect` / `view_left` / `view_right` (f32): `rac_engine::omni::draw::proportions()`, 0.0 each when None.
pub const PX_ASPECT: u32 = COMPUTED + 0x10;
/// [b82 E] `rac2.pc.sharp_text` (u32 1 / 0) and `rac2.pc.text_advance` (f32): `sharp_text_word`, `text_advance`.
pub const SHARP_TEXT: u32 = COMPUTED + 0x1c;
pub const TEXT_ADVANCE: u32 = COMPUTED + 0x20;
/// Bytes of the computed block.
pub const LEN: u32 = 0x24;

/// Hero block + 0x1248: the weapon slot Ratchet holds.
pub const HELD: u32 = 0x18_b0e8;
/// Hero block + 0x340: retail starts the upgrade scene only while it is != 0.
pub const WEAPON_WORD: u32 = 0x18_a1e0;
/// i32 per model class index: the slot whose weapon model is loaded there.
pub const CLASS_SLOT: u32 = 0x1a_7418;
/// u8 per slot: the slot's current item id.
pub const SLOT_MAP: u32 = 0x13_95e8;
/// Weapon slots 0..0x37; model class indices 0..63 (the table's length [I]: the mod's guard).
const SLOTS: i32 = 0x38;
const CLASSES: i32 = 64;
/// Item record offset of the weapon's model class index.
const SCENE_CLASS: u32 = 0x0c;

fn va(pal: u32) -> u32 {
	crate::disc_usa::va(pal)
}

fn rd(ram: &[u8], a: u32) -> Option<i32> {
	let a = a as usize;
	ram.get(a..a.checked_add(4)?).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The item table's address, 0 while none is found.
pub fn item_table(ram: &[u8]) -> u32 {
	crate::omni_dyn_items::table(ram).unwrap_or(0)
}

/// The rule with the item record finder given (tests: a table at a known place).
pub fn in_hand_with(ram: &[u8], record: impl Fn(u32) -> Option<u32>) -> i32 {
	let in_hand = || -> Option<i32> {
		let held = rd(ram, va(HELD))?;
		if !(0..SLOTS).contains(&held) || rd(ram, va(WEAPON_WORD))? == 0 {
			return None;
		}
		let id = *ram.get(va(SLOT_MAP) as usize + held as usize)?;
		let class = rd(ram, record(u32::from(id))? + SCENE_CLASS)?;
		if !(0..CLASSES).contains(&class) {
			return None;
		}
		(rd(ram, va(CLASS_SLOT) + 4 * class as u32)? == held).then_some(held)
	};
	in_hand().unwrap_or(-1)
}

/// `rac2.hero.in_hand_slot` of the RAM image.
pub fn in_hand(ram: &[u8]) -> i32 {
	in_hand_with(ram, |id| crate::omni_dyn_items::record(ram, id))
}

/// [b82 E] `rac2.pc.sharp_text`: 1 while the mods' text is drawn in the sharp vector font (engine omni/draw_font.rs; player key
/// `modtext`, rac2/omni_art.rs), else 0 (the game font).
pub fn sharp_text_word() -> u32 {
	rac_engine::omni::draw_font::active() as u32
}

/// [b82 E] `rac2.pc.text_advance`: with the sharp font on, the average advance of one letter / digit in game pixels (x, the 512-wide space)
/// at size 1 and width 1 on the current window (`draw_font::avg_advance_game`; a string of n characters at size s is about n * s * this
/// wide); 0.0 with the game font or before the first frame.
pub fn text_advance() -> f32 {
	if !rac_engine::omni::draw_font::active() {
		return 0.0;
	}
	rac_engine::omni::draw::view().map_or(0.0, |(_, _, l)| rac_engine::omni::draw_font::avg_advance_game(l.scale()))
}

/// The engine's value reader (`omni::host::set_dyn_value`): fills `out` for a span inside the computed block and answers true; false for
/// every other window reference (the window mapper then decides).
pub fn read(ram: &[u8], reference: u32, out: &mut [u8]) -> bool {
	let Some(k) = reference.checked_sub(COMPUTED) else { return false };
	let len = out.len() as u32;
	if k >= LEN || len == 0 || k + len > LEN {
		return false;
	}
	let mut block = [0u8; LEN as usize];
	// Only the words the span touches are computed (the in-hand rule reads several words, the table may scan; a read of the upgrade
	// request is the mod's request for the Upgrade button, so it is not computed for a span that does not touch it).
	for w in (k / 4)..(k + len).div_ceil(4) {
		let v = match w {
			0 => item_table(ram),
			1 => in_hand(ram) as u32,
			2 => crate::modern_grid::upgrade::read_request(),
			3 => crate::modern_grid::upgrade::cursor() as u32,
			4..=6 => rac_engine::omni::draw::proportions().map_or(0.0f32, |p| p[(w - 4) as usize]).to_bits(),
			7 => sharp_text_word(),
			_ => text_advance().to_bits(),
		};
		block[4 * w as usize..4 * w as usize + 4].copy_from_slice(&v.to_le_bytes());
	}
	out.copy_from_slice(&block[k as usize..(k + len) as usize]);
	true
}

#[cfg(test)]
#[path = "computed_tests.rs"]
mod tests;
