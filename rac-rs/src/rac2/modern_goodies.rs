//! The older Goodies menu is a different page 9 from the six-row Special
//! list. Its links, label/action pairs and widget cursors belong to the
//! disc. Reading a record never makes it accessible from the pause root.
use super::{addr, is_ram_ptr, picture, ptr, rd, untid, Facts, Kind, Menu, Snap, Texts, LOCK, PAGE};
use crate::modern_optlist::linked::{entries, heading, toggle, widget, Entry};
use crate::modern_screen::tid;

const CHILDREN: [(u32, usize, Kind); 7] = [
	(36, 0, Kind::Skills), (38, 2, Kind::Cheats), (39, 3, Kind::Cinematics),
	(40, 4, Kind::Movies), (41, 5, Kind::Sketchbook), (42, 6, Kind::Epilogue), (44, 8, Kind::Movies),
];

pub(crate) fn child(id: u32) -> bool {
	CHILDREN.iter().any(|&(n, _, _)| n == id)
}

fn root(r: &[u8], page: u32) -> Option<(Vec<Entry>, usize)> {
	let parent = ptr(r, page + 0xe0)?;
	if rd(r, page + 0xe4) != PAGE || rd(r, parent + 0xe4) != 2 || rd(r, parent + 0xe0) != 0 { return None }
	heading(r, page, 0xec, 0xc1f)?;
	let w = widget(r, page, 0xf0, 0x1080)?;
	let rows = entries(r, ptr(r, w + 0x34)?, 9)?;
	// A zero label at slot 8 ends the list before Commercials on some discs.
	if !matches!(rows.len(), 8 | 9) { return None }
	for (i, &row) in rows.iter().enumerate() {
		if row.id()? != 0xc20 + i as u32 || !matches!(row.action, 0..=3 | 10 | 0xffff) { return None }
	}
	Some((rows, rd(r, w + 0x40) as usize))
}

pub(crate) fn read(r: &[u8], s: &Snap, texts: Texts) -> Option<Facts> {
	let p = s.page;
	if !is_ram_ptr(p) || rd(r, p + 0xe4) != s.page_id { return None }
	let m = Menu { ram: r, texts };
	let mut f = Facts::default();
	if s.page_id == PAGE {
		let (rows, cur) = root(r, p)?;
		let desc = ptr(r, ptr(r, p + 0xfc)? + 0x34)?;
		f.kind = Kind::Goodies;
		f.caption = m.word(0xc1f)?;
		f.cur = cur;
		for (i, row) in rows.iter().enumerate() {
			// Action 2 draws the lock text (39336c) and plays the refusal
			// sound (392a2c). Disabled entries must not reveal their help.
			let locked = matches!(row.action, 0 | 2 | 0xffff);
			f.rows.push(m.word(if locked { LOCK } else { row.id()? })?);
			let id = rd(r, desc + 4 * i as u32);
			f.descs.push(if locked { String::new() } else { untid(id).and_then(|id| m.word(id)).unwrap_or_default() });
		}
		let index = if rows.get(cur)?.action == 2 { 9 } else { cur };
		f.preview = picture(r, p, 0xf4, 0x4220, index);
	} else {
		let &(_, i, kind) = CHILDREN.iter().find(|&&(id, _, _)| id == s.page_id)?;
		let parent = ptr(r, p + 0xe0)?;
		root(r, parent)?;
		let table = ptr(r, ptr(r, parent + 0xf0)? + 0x34)?;
		// Check the reverse link even when that parent row is hidden.
		if ptr(r, table + 12 * i as u32 + 4)? != p { return None }
		let label = 0xc20 + i as u32;
		if kind != Kind::Epilogue { heading(r, p, 0xec, label)?; }
		f.kind = kind;
		f.caption = m.word(label)?;
		match s.page_id {
			36 => skills(&m, p, &mut f)?,
			38 => cheats(&m, p, &mut f)?,
			39 | 40 | 44 => movies(&m, p, s.page_id, &mut f)?,
			41 | 42 => album(&m, p, &mut f)?,
			_ => return None,
		}
	}
	(f.cur < f.rows.len()).then_some(f)
}

fn skills(m: &Menu<'_>, page: u32, f: &mut Facts) -> Option<()> {
	let r = m.ram;
	let w = widget(r, page, 0xf0, 0x200)?;
	let rows = entries(r, ptr(r, w + 0x34)?, 30)?;
	if rows.len() != 30 { return None }
	let desc = ptr(r, ptr(r, page + 0xfc)? + 0x34)?;
	let start = crate::disc_usa::va(0x1a7ae8usize);
	let earned = r.get(start..start + rows.len())?;
	f.cur = rd(r, w + 0x40) as usize;
	for (i, row) in rows.iter().enumerate() {
		if row.id()? != 0xc38 + i as u32 || row.action != 1 { return None }
		let done = earned[i] != 0;
		let mut detail = crate::modern_screen::site_id(row.arg).and_then(|id| m.word(id)).unwrap_or_default();
		if done {
			let id = rd(r, desc + 8 * i as u32 + 4);
			if let Some(text) = untid(id).and_then(|id| m.word(id)) {
				if !detail.is_empty() { detail.push('\n'); }
				detail.push_str(&text);
			}
		}
		f.rows.push(m.word(row.id()?)?);
		f.earned.push(done);
		f.descs.push(detail);
	}
	f.summary = format!("{} / 30  {}", f.earned.iter().filter(|&&b| b).count(), f.caption);
	let index = if *f.earned.get(f.cur)? { f.cur } else { 30 };
	f.preview = picture(r, page, 0xf4, 0x2020, index);
	Some(())
}

fn cheats(m: &Menu<'_>, page: u32, f: &mut Facts) -> Option<()> {
	let r = m.ram;
	let w = widget(r, page, 0xf0, 1)?;
	let table = ptr(r, w + 0x34)?;
	f.cur = rd(r, w + 0x38) as usize;
	// The init handler writes only unlocked entries and a zero terminator.
	for i in 0..=7 {
		let a = table + 20 * i;
		if rd(r, a) == 0 {
			if i == 0 {
				f.kind = Kind::Notice;
				f.rows.push(m.word(0xc1c)?);
			}
			return Some(());
		}
		let (label, value) = toggle(r, a, [0xbd7, 0xbd8], 0)?;
		if !(0xc76..=0xc7d).contains(&label) { return None }
		f.rows.push(format!("{}    {}", m.word(label)?, m.word(value)?));
		f.descs.push(m.word(0xc2c)?);
	}
	None
}

fn movies(m: &Menu<'_>, page: u32, id: u32, f: &mut Facts) -> Option<()> {
	let r = m.ram;
	let (flags, max) = match id { 39 => (0x400, 29), 40 => (0x10410, 7), 44 => (0x490, 3), _ => return None };
	let w = widget(r, page, 0xf0, flags)?;
	// Page 40's init chooses the level-specific table. Two are empty.
	let rows = entries(r, ptr(r, w + 0x34)?, max)?;
	if id != 40 && rows.len() != max { return None }
	f.cur = rd(r, w + 0x40) as usize;
	if rows.is_empty() {
		f.kind = Kind::Notice;
		f.rows.push(m.word(LOCK)?);
	}
	for (i, row) in rows.iter().enumerate() {
		// The old movie labels occupy the gap before 0xce5 in the current
		// language tables. Validate the raw range even on a remapped disc.
		let base = tid(0xce5);
		let valid = match id {
			39 => matches!(row.action, 7 | 8) && row.raw == base - 29 + i as u32,
			40 => row.action == 6 && (base - 103..base - 29).contains(&row.raw),
			44 => row.action == 10 && row.id()? == 0xce9 + i as u32,
			_ => false,
		};
		if !valid { return None }
		let name = row.id().and_then(|id| m.word(id)).unwrap_or_else(|| format!("{}  {:02}", f.caption, i + 1));
		f.rows.push(name);
	}
	if id == 44 { f.preview = picture(r, page, 0xf4, 0x220, f.cur); }
	Some(())
}

fn album(m: &Menu<'_>, p: u32, f: &mut Facts) -> Option<()> {
	let r = m.ram;
	let (count, flags, offset, desc) = if f.kind == Kind::Epilogue {
		let w = widget(r, p, 0xf4, 0)?;
		let image = ptr(r, p + 0xf0)?;
		if ptr(r, image + 0x40)? != w + 0x54 { return None }
		// The epilogue is localized in twelve-image banks. Follow the
		// update's offset table instead of accepting any language's frame.
		let offsets = addr(r, ptr(r, image)? + 0x1b0, 0x3c04, 0x2483, 16)?;
		let lang = *r.get(crate::disc_usa::va(crate::modern_screen::LANG_WORD) as usize)? as u32;
		if lang > 5 { return None }
		let offset = rd(r, offsets + 4 * lang) as usize;
		if offset > 48 || offset % 12 != 0 { return None }
		f.cur = rd(r, w + 0x54) as usize;
		(12, 0x1220, offset, None)
	} else {
		let w = widget(r, p, 0xf8, 0x4002)?;
		f.cur = rd(r, w + 0x40) as usize;
		(30, 0x220, 0, Some(ptr(r, ptr(r, p + 0xf4)? + 0x34)?))
	};
	if f.cur >= count { return None }
	f.preview = Some(picture(r, p, 0xf0, flags, f.cur + offset)?);
	f.nav = [m.word(0xe65)?, m.word(0xe66)?];
	f.rows = vec![f.caption.clone(); count];
	if let Some(table) = desc {
		for i in 0..count {
			let id = rd(r, table + 4 * i as u32);
			f.descs.push(untid(id).and_then(|id| m.word(id)).unwrap_or_default());
		}
	}
	Some(())
}

#[cfg(test)]
#[path = "modern_goodies_tests.rs"]
mod tests;
