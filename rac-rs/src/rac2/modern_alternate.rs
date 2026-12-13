//! A second title tree and two planet pickers use the old page widgets.
//! They have neither a pause cursor nor a PC tab bar. The existing Options
//! panel and its pad walker can drive their retail rows without a manager.
use super::linked::{entries, heading, ptr, toggle, widget, Entry};
use super::{rd, scr, set, sound, Facts, Kind, Row, Texts};
use crate::modern_open::Snap;

const TITLE: u32 = 46;
const OPTIONS: u32 = 47;
const VIDEO: u32 = 49;
const PLANETS: [u32; 5] = [0xb46, 0xb47, 0xb48, 0xb49, 0xb4b];

pub(super) fn candidate(r: &[u8], s: &Snap) -> bool {
	if !scr::is_ram_ptr(s.page) { return false }
	match s.page_id {
		2 => scr::planet_chooser(r, s.page),
		TITLE | OPTIONS | VIDEO => true,
		sound::PAGE => ptr(r, s.page + 0xe0).is_some_and(|p| matches!(rd(r, p + 0xe4), TITLE | OPTIONS)),
		_ => false,
	}
}

fn target(r: &[u8], row: Entry, id: u32) -> bool {
	scr::is_ram_ptr(row.arg) && rd(r, row.arg + 0xe4) == id
}

/// One row per widget. At the ends the game follows the widget's
/// previous/next link, so use the active widget, never the row's +40.
fn ring(r: &[u8], page: u32, slot: u32, flags: u32, n: usize) -> Option<(Vec<Entry>, usize)> {
	if rd(r, page + 0xe0) != 0 || rd(r, page + slot + 4 * n as u32) != 0 { return None }
	let get = |i: usize| ptr(r, page + slot + 4 * i as u32);
	let first = get(0)?;
	let active = ptr(r, page + 0xe8)?;
	let mut cur = None;
	let mut rows = Vec::new();
	for i in 0..n {
		let w = get(i)?;
		if ptr(r, w)? != ptr(r, first)? || ptr(r, w + 4)? != ptr(r, first + 4)?
			|| rd(r, w + 0x30) != flags || rd(r, w + 0x40) != 0
			|| ptr(r, w + 0x38)? != get((i + n - 1) % n)? || ptr(r, w + 0x3c)? != get((i + 1) % n)? { return None }
		if w == active { cur = Some(i); }
		let row = entries(r, ptr(r, w + 0x34)?, 1)?;
		rows.push(*row.first()?);
	}
	Some((rows, cur?))
}

fn title(r: &[u8], p: u32) -> Option<(Vec<Entry>, usize)> {
	if rd(r, p + 0xe4) != TITLE { return None }
	let (rows, cur) = ring(r, p, 0xf4, 4, 3)?;
	// Some titles go straight to Sound in the final slot.
	for (row, (label, action, id)) in rows.iter().zip([(0xbb0, 4, 31), (0xbae, 5, 31), (0xb67, 3, OPTIONS)]) {
		let pair = if label == 0xb67 && row.id()? == 0xba8 { (0xba8, sound::PAGE) } else { (label, id) };
		if row.id()? != pair.0 || row.action != action || !target(r, *row, pair.1) { return None }
	}
	Some((rows, cur))
}

fn options(r: &[u8], page: u32) -> Option<(Vec<Entry>, usize)> {
	if rd(r, page + 0xe4) != OPTIONS { return None }
	let (root, _) = title(r, ptr(r, page + 0xe0)?)?;
	if root[2].id()? == 0xb67 && root[2].arg != page { return None }
	heading(r, page, 0xf4, 0xba3)?;
	let w = widget(r, page, 0xf8, 0)?;
	// Init chooses one of two tables. Never synthesize a missing Video row.
	let rows = entries(r, ptr(r, w + 0x34)?, 3)?;
	if !matches!(rows.len(), 2 | 3) { return None }
	for (i, &row) in rows.iter().enumerate() {
		let (label, id) = if i == 0 { (0xbb1, 48) } else if i + 1 == rows.len() { (0xba8, sound::PAGE) } else { (0xba7, VIDEO) };
		if row.id()? != label || row.action != 3 || !target(r, row, id) { return None }
	}
	Some((rows, rd(r, w + 0x40) as usize))
}

pub(super) fn read(r: &[u8], s: &Snap, t: Texts) -> Option<(Facts, usize)> {
	let p = s.page;
	if !candidate(r, s) || rd(r, p + 0xe4) != s.page_id { return None }
	let word = |id| t.get(r, id).filter(|x| !x.is_empty());
	let mut f = Facts { record: p, kind: Kind::Title, ..Facts::default() };
	let (rows, cur) = match s.page_id {
		2 => {
			let n = if rd(r, p + 0xf0) == 0 { 1 } else { PLANETS.len() };
			let (rows, cur) = ring(r, p, 0xec, 0x84, n)?;
			for (&row, label) in rows.iter().zip(PLANETS) {
				if row.id()? != label || !matches!(row.action, 0 | 3) || !target(r, row, 3) || row.arg != rows[0].arg { return None }
			}
			f.caption = word(if n == 1 { 0xb44 } else { 0xb79 })?;
			(rows, cur)
		}
		TITLE => {
			f.title_menu = true;
			title(r, p)?
		}
		OPTIONS => {
			f.caption = word(0xba3)?;
			options(r, p)?
		}
		VIDEO | sound::PAGE => {
			let parent = ptr(r, p + 0xe0)?;
			let (links, _) = match rd(r, parent + 0xe4) {
				TITLE => title(r, parent)?,
				OPTIONS => options(r, parent)?,
				_ => return None,
			};
			if !links.iter().any(|row| row.arg == p) { return None }
			let w = widget(r, p, 0xf8, 0)?;
			if s.page_id == sound::PAGE {
				f.caption = word(heading(r, p, 0xf4, 0xbc9)?)?;
				let (sfx, music, stereo, cursor) = sound::read_at(r, rd(r, w + 0x40))?;
				let text = sound::TEXT_IDS.into_iter().map(word).collect::<Option<_>>()?;
				f.sel = cursor;
				f.sound = Some(sound::Sound { sfx, music, stereo, cursor, text });
				return Some((f, cursor));
			}
			f.caption = word(heading(r, p, 0xf4, 0xbc0)?)?;
			let a = ptr(r, w + 0x34)?;
			let (label, value) = toggle(r, a, [0xbc2, 0xbc3], 1)?;
			if label != 0xbc1 || rd(r, a + 20) != 0 || rd(r, w + 0x38) != 0 || rd(r, w + 0x3c) != 0 { return None }
			f.retail.push(format!("{}    {}", word(label)?, word(value)?));
			f.rows.push(Row::Retail(0));
			return Some((f, 0));
		}
		_ => return None,
	};
	if cur >= rows.len() { return None }
	let ids = rows.iter().map(|e| e.id()).collect::<Option<Vec<_>>>()?;
	f.rows = (0..ids.len()).map(Row::Retail).collect();
	f.retail = ids.iter().map(|&id| word(id)).collect::<Option<_>>()?;
	if s.page_id == OPTIONS {
		f.sets = set::shown(r, &t, &ids, &f.retail, f.kind, crate::disc_usa::ntsc_line());
	}
	f.sel = cur;
	Some((f, cur))
}

#[cfg(test)]
#[path = "modern_alternate_tests.rs"]
mod tests;
