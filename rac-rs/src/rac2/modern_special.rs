//! Special and its children all use page id 9. Distinguish them by the active
//! depth-two list and the retail parent links, never by id alone. PAL fg1 0279
//! root entry 38c350, list selection 48e960. The manager and the tables move
//! between overlays. Only retail's own handlers change settings or unlocks.
use super::{rd, Facts, Texts};
use crate::modern_open::Snap;
use crate::modern_optlist::{row_ids, LIST_OFF, ROW_SIZE};
use crate::modern_screen::{is_ram_ptr, mgr_off, untid};

pub const PAGE: u32 = 9;
pub const TAB: usize = 6;
const LOCK: u32 = 0xbd1;
const IDS: [u32; 6] = [0xc22, 0xc20, 0x1111, 0x1114, 0x111e, 0x1408];
const DESCS: [u32; 6] = [0xc2c, 0xc2a, 0x1112, 0x1115, 0x111f, 0x1120];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	#[default]
	Help,
	Special,
	Goodies,
	Notice,
	Sketchbook,
	Epilogue,
	Cheats,
	Skills,
	Movies,
	Cinematics,
	Shortcuts,
	Random,
	FirstPerson,
	Gallery,
	Monsterpedia,
	Log,
	Controls,
	Moves,
	Weapons,
	Gadgets,
	Ship,
}

impl Kind {
	pub fn tab(self) -> usize {
		match self {
			Self::Help | Self::Monsterpedia | Self::Log | Self::Controls | Self::Moves | Self::Weapons | Self::Gadgets | Self::Ship => super::TAB,
			_ => TAB,
		}
	}

	pub fn selects(self) -> bool {
		self == Self::Help || (self.tab() == TAB && !self.album() && !matches!(self, Self::Gallery | Self::Skills | Self::Notice))
	}

	pub fn album(self) -> bool {
		matches!(self, Self::Sketchbook | Self::Epilogue)
	}

	pub fn arrows(self) -> bool {
		self.album() || matches!(self, Self::Gallery | Self::Monsterpedia | Self::Ship)
	}
	pub(super) fn pulse(self, button: u16) -> u16 {
		use crate::modern_screen::{DOWN, LEFT, RIGHT, UP};
		use rac_engine::input::binds::{BIT, CIRCLE, CROSS};
		if self == Self::Sketchbook {
			return match button { UP => BIT[CIRCLE], DOWN => BIT[CROSS], _ => button };
		}
		match (self.arrows(), button) {
			(true, UP) => LEFT,
			(true, DOWN) => RIGHT,
			_ => button,
		}
	}
}

struct Menu<'a> {
	ram: &'a [u8],
	texts: Texts,
}

fn ptr(ram: &[u8], at: u32) -> Option<u32> {
	let p = rd(ram, at);
	is_ram_ptr(p).then_some(p)
}

fn entry(ram: &[u8], page: u32, slot: u32) -> Option<u32> {
	ptr(ram, ptr(ram, page.checked_add(0xe8)?)?.checked_add(slot)?)
}

/// Decode the register-relative data references from the running overlay's
/// handlers. Require the exact opcode and registers, as well as a RAM result.
fn rel(ram: &[u8], at: u32, op: u32, base: u32) -> Option<u32> {
	let word = rd(ram, at);
	let v = base.wrapping_add_signed(word as i16 as i32);
	(word >> 16 == op && is_ram_ptr(v)).then_some(v)
}

fn addr(ram: &[u8], at: u32, hi: u32, lo: u32, gap: u32) -> Option<u32> {
	let load = rd(ram, at);
	if load >> 16 != hi { return None }
	rel(ram, at + gap, lo, load << 16)
}

fn tree(ram: &[u8], s: &Snap, table: u32) -> Option<(u32, Kind)> {
	let child = |i: u32| ptr(ram, table + i * ROW_SIZE + 12);
	let root = ptr(ram, child(0)? + 0xe0)?;
	let parent = ptr(ram, root + 0xe0)?;
	if rd(ram, root + 0xe4) != PAGE || rd(ram, parent + 0xe4) != 2 || rd(ram, parent + 0xe0) != 0 {
		return None;
	}
	if s.page == root { return Some((root, Kind::Special)) }
	let p = ptr(ram, s.page + 0xe0)?;
	let kind = if p == root {
		[Kind::Cheats, Kind::Skills, Kind::Movies, Kind::Shortcuts, Kind::Random, Kind::FirstPerson]
			.into_iter().enumerate().find(|&(i, _)| child(i as u32) == Some(s.page))?.1
	} else if Some(p) == child(2) {
		Kind::Cinematics
	} else if Some(p) == child(4) {
		Kind::Gallery
	} else {
		return None;
	};
	Some((root, kind))
}

pub(super) fn read(ram: &[u8], s: &Snap, texts: Texts) -> Option<Facts> {
	if s.page_id != PAGE || !is_ram_ptr(s.manager) || !is_ram_ptr(s.page) || s.depth != 2 { return None }
	let list = s.manager + mgr_off(LIST_OFF);
	let table = ptr(ram, list + 0x318)?;
	let ids = row_ids(ram, table)?;
	if ids.len() != IDS.len() || !ids.iter().enumerate().all(|(i, &id)| id == IDS[i] || (i >= 3 && id == LOCK)) {
		return None;
	}
	let (root, kind) = tree(ram, s, table)?;
	let m = Menu { ram, texts };
	let mut f = Facts { kind, ..Facts::default() };
	if kind == Kind::Special {
		f.caption = m.word(0x1110)?;
		f.cur = rd(ram, list + 0x1c0) as usize;
		for (i, &id) in ids.iter().enumerate() {
			f.rows.push(m.word(id)?);
			f.descs.push(if id == LOCK { String::new() } else { m.word(DESCS[i])? });
		}
	} else {
		m.child(&mut f, root, s)?;
	}
	(f.cur < f.rows.len()).then_some(f)
}

impl Menu<'_> {
	fn word(&self, id: u32) -> Option<String> {
		self.texts.get_n(self.ram, id, 512).filter(|s| !s.is_empty())
	}

	fn half(&self, p: u32) -> Option<u32> {
		let bytes = self.ram.get(p as usize..p as usize + 2)?;
		untid(u16::from_le_bytes([bytes[0], bytes[1]]) as u32)
	}

	fn toggle(&self, on: bool) -> Option<String> {
		self.word(if on { 0xbd7 } else { 0xbd8 })
	}

	fn child(&self, f: &mut Facts, root: u32, s: &Snap) -> Option<()> {
		let r = self.ram;
		let draw = entry(r, s.page, 4)?;
		if f.kind == Kind::FirstPerson {
			// 38fb54 reads exactly the word toggled by 38f8b0.
			let value = rd(r, addr(r, draw + 0x244, 0x3c03, 0x8c63, 4)?);
			if value > 1 { return None }
			f.caption = self.word(IDS[5])?;
			f.rows.push(format!("{}    {}", f.caption, self.toggle(value != 0)?));
			f.descs.push(self.word(DESCS[5])?);
			return Some(());
		}
		// 38c28c loads the same manager word that modern_open found. Recover gp,
		// then require the two independent resets on Triangle and Start to agree.
		let mgr = rd(r, entry(r, root, 0)? + 0x84);
		if mgr >> 16 != 0x8f82 || rd(r, s.base) != s.manager { return None }
		let gp = s.base.wrapping_sub((mgr as i16 as i32) as u32);
		let update = entry(r, s.page, 0)?;
		let reset = (0x20..0x60).step_by(4).find_map(|k| {
			let a = update + k;
			(rd(r, a) == rd(r, a + 0x40)).then(|| rel(r, a, 0xaf80, gp)).flatten()
		})?;
		let cur = rd(r, reset) as usize;
		f.cur = cur;
		if f.kind == Kind::Gallery { return self.gallery(f, s, update) }
		let (title, help) = match f.kind {
			Kind::Cheats => (IDS[0], DESCS[0]),
			Kind::Skills => (IDS[1], DESCS[1]),
			Kind::Movies => (IDS[2], DESCS[2]),
			Kind::Cinematics => (0xc23, 0xc2d),
			Kind::Shortcuts => (IDS[3], DESCS[3]),
			Kind::Random => (IDS[4], DESCS[4]),
			_ => return None,
		};
		f.caption = self.word(title)?;
		match f.kind {
			Kind::Cheats | Kind::Skills => self.progress(f, draw)?,
			Kind::Movies => self.movies(f, draw, gp, reset)?,
			Kind::Cinematics => {
				let t = addr(r, draw + 0x238, 0x3c02, 0x2453, 4)?;
				for k in 0..33 {
					let p = t + k * 6;
					let id = self.half(p)?;
					if id != 0x1a3f && !(0x10a0..=0x10c5).contains(&id) { return None }
					let shown = r.get(p as usize + 4..p as usize + 6)? != [0, 0];
					f.rows.push(self.word(if shown { id } else { LOCK })?);
				}
			}
			_ => {
				let (flags, ids): (u32, &[u32]) = match f.kind {
					Kind::Shortcuts => (rel(r, draw + 0x24, 0x2794, gp)?, &[0x1116, 0x1117, 0x1118, 0x1119, 0x111a, 0x111b, 0x111c, 0x111d]),
					Kind::Random => (rel(r, draw + 0x20, 0x2792, gp)?, &[0x1401, 0x13fd, 0x13fe, 0x1b4d, 0x1b62]),
					_ => return None,
				};
				for (i, &id) in ids.iter().enumerate() {
					let flag = if f.kind == Kind::Shortcuts { *r.get(flags as usize + i)? as u32 } else { rd(r, flags + i as u32 * 4) };
					if flag > 1 { return None }
					f.rows.push(self.word(if flag != 0 { id } else { LOCK })?);
				}
			}
		}
		if f.descs.is_empty() {
			f.descs = vec![self.word(help)?; f.rows.len()];
		}
		// The four-row movie list omits the third movie but uses the same
		// thumbnail bank as the five-row list (PAL 38d45c). Do not show
		// the previous row's image while retail changes buffers.
		if matches!(f.kind, Kind::Skills | Kind::Movies | Kind::Cinematics | Kind::Shortcuts | Kind::Random) {
			let extra = usize::from(f.kind == Kind::Movies && f.rows.len() == 4 && f.cur >= 2);
			f.preview = picture(r, s.page, 0xf0, 0x10221, f.cur + extra);
		}
		Some(())
	}

	// Both draw routines use the same pairs of u16 (title, description).
	// The longer list includes Making Of and loads the table in its loop.
	// Verify the loop bound and that its flags immediately follow the
	// cursor reset by the input handler. No disc-specific row numbers.
	fn movies(&self, f: &mut Facts, draw: u32, gp: u32, cursor: u32) -> Option<()> {
		let r = self.ram;
		let (table, flags, n) = if rd(r, draw + 0x278) == 0x28450004 {
			(addr(r, draw + 0x30, 0x3c15, 0x26b5, 4)?, rel(r, draw + 0x40, 0x2797, gp)?, 4)
		} else if rd(r, draw + 0x25c) == 0x28450005 {
			(addr(r, draw + 0x278, 0x3c02, 0x2442, 4)?, rel(r, draw + 0x24, 0x2794, gp)?, 5)
		} else {
			return None;
		};
		if flags != cursor + 4 { return None }
		for i in 0..n {
			let p = table + 4 * i;
			let id = self.half(p)?;
			if !matches!(id, 0xc23 | 0xc21 | 0xc27 | 0x1b4f | 0xc25) { return None }
			let unlocked = match rd(r, flags + 4 * i) { 0 => false, 1 => true, _ => return None };
			f.rows.push(self.word(if unlocked { id } else { LOCK })?);
			f.descs.push(if unlocked { self.word(self.half(p + 2)?)? } else { String::new() });
		}
		Some(())
	}

	// PAL 38ed18 / 38f010 / 38f3f0 clamp the picture index. 397a48 uses
	// the image widget's own rectangle when flag 8 is set. Never take the
	// whole overlay or a fixed screen rectangle in lieu of missing artwork.
	fn gallery(&self, f: &mut Facts, s: &Snap, update: u32) -> Option<()> {
		let r = self.ram;
		let (title, count, slot) = match (rd(r, update + 0x100), rd(r, update + 0xd0)) {
			(0x28430012, _) => (0x1401, 18, 0xf4),
			(0x28430006, _) => (0x1b4d, 6, 0xf4),
			(_, 0x28430007) => (0x1b62, 7, 0xf0),
			_ => return None,
		};
		let image = ptr(r, s.page + slot)?;
		if rd(r, image + 0x34) != 0x10221 || rd(r, image + 0x58) as usize != f.cur { return None }
		f.preview = Some(view(r, image)?);
		f.caption = self.word(title)?;
		f.nav = [self.word(0xe65)?, self.word(0xe66)?];
		for i in 0..count {
			let name = if title == 0x1b4d { self.word(0x1b50 + 2 * i)? } else { f.caption.clone() };
			let desc = match title {
				0x1b4d => self.texts.get_n(r, 0x1b51 + 2 * i, 1536)?,
				0x1401 => self.word(0x140f + i)?,
				_ => String::new(),
			};
			f.rows.push(name);
			f.descs.push(desc);
		}
		Some(())
	}

	fn progress(&self, f: &mut Facts, draw: u32) -> Option<()> {
		let r = self.ram;
		let start = crate::disc_usa::va(0x1a7ae8usize);
		let skills = r.get(start..start + 30)?;
		let n = skills.iter().filter(|&&b| b != 0).count();
		f.summary = format!("{n} / 30  {}", self.word(0xc20)?);
		if f.kind == Kind::Skills {
			// One draw loads the list into s0, another materializes the
			// same six-byte records in s1 before addressing column +4.
			let base = addr(r, draw + 0x284, 0x3c04, 0x2490, 12)
				.or_else(|| addr(r, draw + 0x284, 0x3c02, 0x2451, 4))?;
			for (i, &earned) in skills.iter().enumerate() {
				let at = base + 6 * i as u32;
				let name = self.half(at)?;
				if name != 0xc38 + i as u32 { return None }
				let place = self.half(at + 4).and_then(|id| self.word(id)).unwrap_or_default();
				f.rows.push(self.word(name)?);
				f.descs.push(if earned != 0 { format!("{place}\n{}", self.word(self.half(at + 2)?)?) } else { place });
				f.earned.push(earned != 0);
			}
			return Some(());
		}
		let table = addr(r, draw + 0x1c, 0x3c13, 0x2673, 4)?;
		let toggles = addr(r, draw + 0x364, 0x3c05, 0x24a5, 4)?;
		let raw = f.cur;
		let mut cur = None;
		for i in 0..12 {
			let p = table + 4 * i;
			let need = *r.get(p as usize + 3)? as usize;
			if need == 100 { continue } // skipped by both the update and the draw
			if i as usize == raw { cur = Some(f.rows.len()) }
			let slot = *r.get(p as usize + 2)? as usize;
			if slot >= 32 { return None }
			let open = if need == 90 { skills[0] != 0 } else { n >= need };
			if open {
				let on = *r.get(toggles as usize + slot)? != 0;
				f.rows.push(format!("{}    {}", self.word(self.half(p)?)?, self.toggle(on)?));
				f.descs.push(self.word(DESCS[0])?);
			} else {
				f.rows.push(self.word(LOCK)?);
				f.descs.push(if need == 90 { self.word(0xc38)? } else { format!("{need}  {}", self.word(0xc20)?) });
			}
		}
		f.cur = cur?;
		Some(())
	}
}

fn view(r: &[u8], image: u32) -> Option<[u32; 4]> {
	if rd(r, image + 0x10) & 8 == 0 { return None }
	bounds(r, image)
}

fn bounds(r: &[u8], image: u32) -> Option<[u32; 4]> {
	let rect = [0x18, 0x1c, 0x20, 0x24].map(|off| rd(r, image + off));
	let [x, y, w, h] = rect;
	(w > 0 && h > 0 && x.checked_add(w)? <= 512 && y.checked_add(h)? <= crate::modern_grid_page::ov_rows() as u32).then_some(rect)
}

/// 397a28 chooses the visible half of the image widget's double buffer.
/// 388f04 skips hidden widgets. Both direct draws and the texture path
/// (389060, composited at 389228) use the widget's screen bounds.
fn picture(r: &[u8], p: u32, slot: u32, flags: u32, index: usize) -> Option<[u32; 4]> {
	let image = ptr(r, p + slot)?;
	let mode = rd(r, image + 0x10);
	if rd(r, image + 0x34) != flags || mode & 4 != 0 || mode & 9 == 1 { return None }
	let requested = rd(r, image + 0x58);
	if (requested as i32) < 0 || (flags & 1 != 0 && requested as usize != index) { return None }
	let bank = match rd(r, image + 0x44) { 2 | 3 => 0x50, 4..=6 => 0x54, _ => return None };
	if rd(r, image + bank) as usize != index { return None }
	bounds(r, image)
}

#[path = "modern_challenge.rs"]
pub(crate) mod challenge;

#[path = "modern_help_children.rs"]
mod children;
pub(super) use children::{guide, help_child};

#[path = "modern_ship_model.rs"]
pub(crate) mod ship_model;

#[path = "modern_goodies.rs"]
pub(super) mod goodies;

#[cfg(test)]
#[path = "modern_special_tests.rs"]
mod tests;
