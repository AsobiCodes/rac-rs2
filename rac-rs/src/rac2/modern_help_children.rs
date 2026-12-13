//! Live Help widgets. PAL 0262 captures in b140/help-table, fields 230..650.
//! Validate the parent chain and the selected entry in the depth-zero list.
//! Do not turn the Options page with id 22 into the controller diagram.
use super::*;
use crate::modern_help::NAMES;

#[cfg(test)]
#[path = "modern_help_controls_records.rs"]
mod controls_records;

const CHILDREN: [(u32, Kind); 7] = [
	(52, Kind::Monsterpedia), (21, Kind::Log), (22, Kind::Controls),
	(23, Kind::Moves), (24, Kind::Weapons), (25, Kind::Gadgets), (51, Kind::Ship),
];

pub(crate) fn help_child(id: u32) -> bool {
	CHILDREN.iter().any(|&(n, _)| id == n)
}

pub(crate) fn guide(ram: &[u8], s: &Snap, texts: Texts) -> Option<Facts> {
	if s.depth != 0 || !is_ram_ptr(s.manager) || !is_ram_ptr(s.page) { return None }
	let list = s.manager + mgr_off(LIST_OFF);
	let table = ptr(ram, list + 0x310)?;
	let i = rd(ram, list + 0x1b8) as usize;
	let &(id, kind) = CHILDREN.get(i)?;
	let parent = ptr(ram, s.page + 0xe0)?;
	let row = table + ROW_SIZE * i as u32;
	if id != s.page_id || rd(ram, parent + 0xe4) != 7 || rd(ram, ptr(ram, parent + 0xe0)? + 0xe4) != 2
		|| rd(ram, row + 12) != s.page || untid(rd(ram, row + 4))? != NAMES[i] { return None }
	let m = Menu { ram, texts };
	let mut f = Facts { kind, caption: m.word(NAMES[i])?, ..Facts::default() };
	if kind.arrows() { f.nav = [m.word(0xe65)?, m.word(0xe66)?] }
	match kind {
		Kind::Log | Kind::Moves => m.list(&mut f, s)?,
		Kind::Controls => m.controls(&mut f, s.page)?,
		Kind::Monsterpedia => m.monsters(&mut f, s.page)?,
		Kind::Weapons | Kind::Gadgets => m.equipment(&mut f, s)?,
		Kind::Ship => m.ship(&mut f, s.page)?,
		_ => return None,
	}
	(f.cur < f.rows.len()).then_some(f)
}

impl Menu<'_> {
	// Preserve button instructions in prose. Keyboard names follow rebinds.
	pub(super) fn detail(&self, id: u32) -> Option<String> {
		self.prose(crate::modern_load::text_bytes(self.ram, &self.texts, id, 1536)?)
	}

	fn prose(&self, raw: &[u8]) -> Option<String> {
		use rac_engine::{input::glyph_text, text::kana, ui::inline};
		let raw = raw.split(|&v| v == 0).next()?;
		if crate::disc_usa::jp() { return Some(crate::modern_screen::decode(raw)) }
		let set = crate::modern_screen::text_jp::glyphs();
		let mut out = String::new();
		for &v in raw {
			if let Some(b) = kana::Table::sheet().button(v) {
				let key = crate::pc_prompts::keyboard_in_use()
					.then(|| glyph_text::key_name(v, crate::modcam_ui::modern())).flatten();
				out.push_str(&key.map_or_else(|| kana::chip(b, set), |n| inline::key(&String::from_utf8_lossy(&n))));
			} else if v == 1 || v == 10 {
				out.push('\n');
			} else if (0x20..0x7f).contains(&v) {
				out.push(v as char);
			} else if let Some(c) = rac_formats::font_bytes::font_char(v) {
				out.push(c);
			}
		}
		(!out.trim().is_empty()).then(|| out.trim().to_owned())
	}

	fn current(&self, f: &mut Facts, widget: u32) -> Option<()> {
		let desc = self.detail(untid(rd(self.ram, widget + 0x34))?)?;
		f.descs.resize(f.rows.len(), String::new());
		*f.descs.get_mut(f.cur)? = desc;
		Some(())
	}

	fn list(&self, f: &mut Facts, s: &Snap) -> Option<()> {
		let page = s.page;
		let r = self.ram;
		let list = ptr(r, page + 0xf8)?;
		if rd(r, page + 0xe8) != list || rd(r, list + 0x30) != 0x410 { return None }
		let rows = ptr(r, list + 0x34)?;
		f.cur = rd(r, list + 0x40) as usize;
		// 394e20 writes the log in reverse history order. Moves uses static rows.
		for i in 0..=170 {
			let row = rd(r, rows + 12 * i);
			if row == 0 { break }
			if row >> 16 != 1 || i == 170 { return None }
			f.rows.push(self.word(untid(row & 0xffff)?)?);
		}
		if f.kind == Kind::Moves {
			let image = ptr(r, page + 0xfc)?;
			if rd(r, image + 0x58) as usize != f.cur + 1 { return None }
			f.preview = Some(view(r, image)?);
			self.current(f, ptr(r, page + 0xf4)?)
		} else {
			// 395134..3951a0 swaps in a larger table for Help Log. The
			// level dictionary does not contain its spoken instruction IDs.
			let msg = ptr(r, page + 0xf0)?;
			if rd(r, msg + 0x50) != 4 || !is_ram_ptr(s.g) { return None }
			let table = ptr(r, s.g + 0x118)?;
			let id = rd(r, msg + 0x34);
			let end = ptr(r, table)?;
			if end <= table || (end - table) % 16 != 0 || (end - table) / 16 > 4096 { return None }
			let record = (table..end).step_by(16).find(|&at| rd(r, at + 4) == id)?;
			let text = rd(r, record) as usize;
			if text < end as usize || text >= r.len() { return None }
			f.descs.resize(f.rows.len(), String::new());
			*f.descs.get_mut(f.cur)? = self.prose(r.get(text..(text + 1536).min(r.len()))?)?;
			Some(())
		}
	}

	// 397c48 draws two halves of one localized controller diagram. Retain
	// the widget signature check. The modern guide needs no overlay crop.
	fn controls(&self, f: &mut Facts, page: u32) -> Option<()> {
		let r = self.ram;
		let widget = ptr(r, page + 0xf0)?;
		let d = ptr(r, widget + 4)?;
		let base = addr(r, d + 0x3c, 0x3c05, 0x8ca5, 4)?;
		let x = rd(r, d + 0x60);
		let x2 = rd(r, d + 0x7c);
		if x >> 16 != 0x8f84 || x.checked_add(16)? != x2 { return None }
		let a = base - 4;
		let [left,y,w,h,right,y2,w2,h2] = [0,4,8,12,16,20,24,28].map(|off| rd(r, a + off));
		if w == 0 || h == 0 || y != y2 || w != w2 || h != h2 || left.checked_add(w)? != right
			|| right.checked_add(w2)? > 512 || y.checked_add(h)? > crate::modern_grid_page::ov_rows() as u32 { return None }
		f.rows.push(f.caption.clone());
		Some(())
	}

	// 3905f0 looks up the current slot, then the upgraded name, description
	// and image. Read the ordered live list, including items not in Quick Select.
	fn equipment(&self, f: &mut Facts, s: &Snap) -> Option<()> {
		let r = self.ram;
		let desc = ptr(r, s.page + 0xf0)?;
		let update = ptr(r, desc)?;
		let remap = addr(r, update + 0x5c, 0x3c10, 0x2610, 8)?;
		let records = addr(r, update + 0x60, 0x3c11, 0x2631, 8)?;
		let base = s.manager + mgr_off(0x3c530);
		let image = ptr(r, base + 0x360)?;
		let list = base + 0x2c8;
		let n = rd(r, list + 0x10);
		if !(1..=24).contains(&n) { return None }
		f.cur = rd(r, list + 0x14) as usize;
		for i in 0..n {
			let item = rd(r, list + 0x28 + i * 4);
			if item >= 128 { return None }
			let slot = *r.get((remap + item) as usize)? as u32;
			if slot >= 128 { return None }
			let row = records + 0xe0 * slot;
			f.rows.push(self.word(self.half(row + 8)?)?);
			if f.cur == i as usize && (rd(r, desc + 0x34) != crate::modern_screen::tid(self.half(row + 0x42)?)
				|| rd(r, image + 0x58) != crate::modern_grid::rd16(r, row + 6)) { return None }
		}
		f.preview = Some(view(r, image)?);
		self.current(f, desc)
	}

	fn ship(&self, f: &mut Facts, page: u32) -> Option<()> {
		let r = self.ram;
		let update = entry(r, page, 0)?;
		let mask = rd(r, addr(r, update + 0xb0, 0x3c07, 0x8ce7, 4)?);
		let table = addr(r, update + 0xac, 0x3c02, 0x2446, 12)?.checked_sub(8)?;
		let raw = rd(r, ptr(r, page + 0xf0)? + 0x34);
		let mut selected = None;
		for i in 0..12 {
			let row = table + 20 * i;
			if mask & rd(r, row + 8) != rd(r, row + 12) { continue }
			if rd(r, row + 4) == raw { selected = Some(f.rows.len()) }
			f.rows.push(self.word(untid(rd(r, row))?)?);
		}
		f.cur = selected?;
		self.current(f, ptr(r, page + 0xf0)?)
	}

	fn monsters(&self, f: &mut Facts, page: u32) -> Option<()> {
		let r = self.ram;
		let update = entry(r, page, 0)?;
		let table = addr(r, update + 0x204, 0x3c03, 0x2463, 12)?;
		let seen = addr(r, update + 0x10c, 0x3c0b, 0x2567, 4)?;
		let image = ptr(r, page + 0xfc)?;
		// The generic widget index is zero on custom renders (230). Match
		// the description ID written in the same update as the player input.
		let cur = untid(rd(r, ptr(r, page + 0xf8)? + 0x34))?;
		let mut found = false;
		for i in 1..64 {
			let score = rd(r, seen + 4 * i);
			if score == 0 { continue }
			let row = table + 24 * i;
			if Some(cur) == self.half(row + 10) {
				found = true;
				f.cur = f.rows.len();
				let name = self.word(self.half(row + 8)?)?;
				let size = self.word(self.half(row + 12)?)?;
				let home = self.half(row + 14).and_then(|id| self.word(id)).unwrap_or_default();
				let mut lines = vec![self.detail(self.half(row + 10)?)?];
				for (j, label) in [0x1105, 0x1106, 0x1104, 0x1107].into_iter().enumerate() {
					let value = crate::modern_grid::rd16(r, row + 16 + 2 * j as u32);
					lines.push(format!("{}    {value}", self.word(label)?));
				}
				lines.push(format!("{}    {size}", self.word(0x1108)?));
				if !home.is_empty() { lines.push(format!("{}    {home}", self.word(0x1109)?)); }
				f.summary = format!("{}  {}", score & 0xffff, self.word(0xe86)?);
				f.descs.resize(f.cur, String::new());
				f.descs.push(lines.join("\n"));
				f.rows.push(name);
			} else {
				f.rows.push(String::new());
			}
		}
		if !found { return None }
		// Monsterpedia stores the preview bounds with the image, even while
		// the normal generic widget flags are cleared by its custom renderer.
		let [x,y,w,h] = [0x18,0x1c,0x20,0x24].map(|off| rd(r, image + off));
		if w == 0 || h == 0 || x.checked_add(w)? > 512 || y.checked_add(h)? > crate::modern_grid_page::ov_rows() as u32 { return None }
		f.preview = Some([x,y,w,h]);
		Some(())
	}
}
