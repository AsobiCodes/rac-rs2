//! Some R&C2 screens use the page's own linked widgets, independently of
//! the manager's 20-byte rows. Keep EE addresses and the live action word
//! together. Only the game's callback can change a setting or open a page.
use crate::modern_screen::{is_ram_ptr, untid};

pub(super) fn ptr(r: &[u8], at: u32) -> Option<u32> {
	let p = super::rd(r, at);
	(is_ram_ptr(p) && ((p & 0x1ff_ffff) as usize + 4 <= r.len())).then_some(p)
}

pub(crate) fn widget(r: &[u8], page: u32, slot: u32, flags: u32) -> Option<u32> {
	let w = ptr(r, page + slot)?;
	if ptr(r, page + 0xe8)? != w || super::rd(r, w + 0x30) != flags { return None }
	ptr(r, w)?;
	ptr(r, w + 4)?;
	Some(w)
}

pub(crate) fn heading(r: &[u8], page: u32, slot: u32, expected: u32) -> Option<u32> {
	let id = untid(super::rd(r, ptr(r, page + slot)? + 0x34))?;
	(id == expected).then_some(id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
	pub raw: u32,
	pub action: u32,
	pub arg: u32,
}

impl Entry {
	pub fn id(self) -> Option<u32> {
		untid(self.raw)
	}
}

/// Update 392b58 walks 12-byte entries until the first zero *label*.
/// The top half of the last word changes as the cursor animates.
pub(crate) fn entries(r: &[u8], table: u32, max: usize) -> Option<Vec<Entry>> {
	if !is_ram_ptr(table) { return None }
	let table = (table & 0x1ff_ffff) as usize;
	let mut rows = Vec::new();
	for i in 0..=max {
		let a = table + 12 * i;
		let row = r.get(a..a + 8)?;
		let raw = u16::from_le_bytes([row[0], row[1]]) as u32;
		if raw == 0 { return Some(rows) }
		let action = u16::from_le_bytes([row[2], row[3]]) as u32;
		let arg = u32::from_le_bytes(row[4..8].try_into().ok()?);
		rows.push(Entry { raw, action, arg });
	}
	None
}

/// The toggle draw callback (PAL 398178) reads the pointed-to byte and
/// chooses column +8 for nonzero or +c for zero. Cheat bytes need not be
/// word-aligned. Video uses a confirmation callback and a different pair.
pub(crate) fn toggle(r: &[u8], row: u32, pair: [u32; 2], mode: u32) -> Option<(u32, u32)> {
	let label = untid(super::rd(r, row))?;
	let value = super::rd(r, row + 4);
	if !is_ram_ptr(value & !3) || super::rd(r, row + 16) != mode { return None }
	let on = *r.get((value & 0x1ff_ffff) as usize)?;
	if on > 1 || [untid(super::rd(r, row + 8))?, untid(super::rd(r, row + 12))?] != pair { return None }
	Some((label, pair[usize::from(on == 0)]))
}

#[cfg(test)]
#[path = "modern_linked_tests.rs"]
pub(crate) mod tests;
