//! [PC] R&C2's modern Help page (pause page 7), GAME-THREAD side (lane pages2; twin of `modern_grid.rs`, R&C1's
//! `modern_menu/pause_help.rs`): the rows, the cursor and the descriptions read from RAM (`read`) and the pad the game gets while the
//! page is drawn (`filter`). The page itself is `modern_help_page.rs`, drawn by `host/screens_qs.rs`. The retail page keeps running
//! underneath: the player's pad reaches it untouched, the window's mouse becomes Up / Down / Cross / Triangle pulses (`Drive`,
//! the pause root's), nothing is written to game RAM. The same input and frame path serves the Special subtree, identified by its linked page records.
//!
//! Facts [C] (RAM dumps of fg1 0262 + Down x4 + Cross, level 6, 2026-11-11):
//! - page id 7, parent = the pause root (id 2). List cursor = [0x1a90cc] + 0x3c3c8 (0..6 in row order, wraps).
//! - The 7 rows are fixed retail data (the row table sits in level data at stride 0x14: {name text id, 3, widget pointer, 0, 1.0f},
//!   0x293ffc on level 6): Monsterpedia 0x10de, Help Log 0xc31, Controls 0xb72, Moves 0xb73, Weapons 0xb62, Gadgets 0xb63,
//!   Ship 0x13dc. The description of row k is a text id of the 7-word table [0x10df, 0xc32, 0x1b4c, 0xb7e, 0xb7f, 0xb80, 0x1b4b]
//!   (level data, 0x2991f0 on level 6; the boot copy at 0x1ae410 has 0xb7d for Controls and is not the one the page uses).
//!   [b49 Z3 U9, C bank scan, one state per level word 0,1,2,3,4,5,6,7,8,9,10,11,12,22,24,25,26] the description table [0x10df, 0xc32, 0x1b4c,
//!   0xb7e, 0xb7f, 0xb80, 0x1b4b] is the same in every level (only its address moves: 0x265010 .. 0x2a7e70) and the 7-row table (0x10de, 0xc31,
//!   0xb72, 0xb73, 0xb62, 0xb63, 0x13dc at stride 0x14) is the same in the five levels checked (0, 4, 24, 10, 12): no level hides a row.
//!   (corrected 2026-11-11: notes 9.1 named the rows Controls, Moves, Purchasing, Switches, Map, Hints, Planets; that was a guess.)
use crate::modern_screen::{site_id, Drive, Texts, BOLTS, LEVEL, PAUSE_IDS};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

#[path = "modern_special.rs"]
mod special;
pub use special::Kind;
pub(crate) use special::challenge;
pub(crate) use special::ship_model;

pub const PAGE_HELP: u32 = 7;
pub const CURSOR: u32 = 0x3c3c8;
pub const NAMES: [u32; 7] = [0x10de, 0xc31, 0xb72, 0xb73, 0xb62, 0xb63, 0x13dc];
pub const DESCS: [u32; 7] = [0x10df, 0xc32, 0x1b4c, 0xb7e, 0xb7f, 0xb80, 0x1b4b];
pub const T_BACK: u32 = 0xb60;

/// Field-local state, including the image widget bounds for a gallery.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Facts {
	pub record: u32,
	pub kind: Kind,
	pub caption: String,
	pub summary: String,
	pub earned: Vec<bool>,
	pub preview: Option<[u32; 4]>,
	pub(crate) ship: Option<ship_model::View>,
	pub nav: [String; 2],
	pub rows: Vec<String>,
	pub descs: Vec<String>,
	pub cur: usize,
	pub tabs: Vec<String>,
	pub site: String,
	pub bolts: i32,
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Is the Help page up? Pure.
pub fn gate(page_id: u32, parent_id: u32, manager: u32) -> bool {
	page_id == PAGE_HELP && parent_id == 2 && manager != 0
}

/// The page hold can bridge a transient missing widget during an image load.
/// The reader separately checks the actual list, ancestors and callbacks.
pub(crate) fn nested_page(page: u32, parent: u32) -> bool {
	(page == special::PAGE && (parent == 2 || parent == special::PAGE))
		|| (parent == special::PAGE && special::goodies::child(page))
		|| (parent == PAGE_HELP && special::help_child(page))
}

#[derive(Default)]
struct Game {
	page: u32,
	ship: Option<ship_model::View>,
	texts: Option<Texts>,
	retry: u32,
	drive: Drive,
	child: Option<crate::modern_walk::Walk>,
	seq: u32,
	/// [PC] nav lane: the pad returned last field (the edge rule).
	last: u16,
}

/// [PC] nav lane: the page's tab in the pause root (modern_tabs.rs).
pub const TAB: usize = 4;

fn read(ram: &[u8], g: &mut Game) -> Option<Facts> {
	let s = crate::modern_open::snap_now(ram)?;
	let manager = crate::modern_screen::manager(ram, &s);
	let help = gate(s.page_id, rd(ram, rd(ram, s.page + 0xe0).wrapping_add(0xe4)), manager);
	if (!help && s.page_id != special::PAGE && !special::help_child(s.page_id) && !special::goodies::child(s.page_id)) || !READY.load(Ordering::Relaxed) || !crate::modern_open::modern() {
		return None;
	}
	if !g.texts.is_some_and(|t| t.still(ram)) {
		g.texts = None;
		if g.retry > 0 {
			g.retry -= 1;
			return None;
		}
		g.texts = Texts::find(ram);
		if g.texts.is_none() {
			g.retry = 50;
		}
	}
	let texts = g.texts?;
	let mut f = if help {
		let cur = rd(ram, manager.wrapping_add(crate::modern_screen::mgr_off(CURSOR))) as usize;
		if cur >= NAMES.len() { return None }
		let rows = NAMES.iter().map(|&id| texts.get(ram, id).filter(|t| !t.is_empty())).collect::<Option<Vec<_>>>()?;
		let descs = DESCS.iter().map(|&id| texts.get(ram, id).unwrap_or_default()).collect();
		Facts { cur, rows, descs, ..Facts::default() }
	} else if special::help_child(s.page_id) {
		special::guide(ram, &s, texts)?
	} else {
		special::read(ram, &s, texts).or_else(|| special::goodies::read(ram, &s, texts))?
	};
	// Do not carry queued pointer clicks, including a held Cross, into another
	// list. The id remains 9 even as the retail page record changes.
	if g.page != s.page {
		g.page = s.page;
		g.child = None;
		g.drive = Drive::default();
		g.seq = SEQ.load(Ordering::Relaxed);
		PEND.set(None);
	}
	f.record = s.page;
	if f.kind == Kind::Ship {
		g.ship = ship_model::read(ram, s.page, g.ship.as_ref());
		f.ship = g.ship.clone();
		if f.ship.is_some() {
			if let Some(rotate) = texts.get(ram, 0x13db).filter(|s| !s.is_empty()) {
				f.summary = format!("RS   {rotate}");
			}
		}
	} else {
		g.ship = None;
	}
	f.tabs = PAUSE_IDS.iter().map(|&id| texts.get(ram, id).filter(|t| !t.is_empty())).collect::<Option<Vec<_>>>()?;
	f.site = site_id(rd(ram, crate::disc_usa::va(LEVEL))).and_then(|id| texts.get(ram, id)).unwrap_or_default();
	f.bolts = rd(ram, crate::disc_usa::va(BOLTS)) as i32;
	Some(f)
}

static GAME: Mutex<Option<Game>> = Mutex::new(None);
static FACTS: Mutex<Option<Facts>> = Mutex::new(None);
struct Click {
	record: u32,
	row: usize,
	pick: bool,
	back: bool,
}

impl Click {
	fn applies(&self, f: &Facts) -> bool {
		self.record == f.record && (self.back || self.row < f.rows.len())
	}
}

static REQ: Mutex<Option<Click>> = Mutex::new(None);
static SEQ: AtomicU32 = AtomicU32::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn set_ready(ok: bool) {
	READY.store(ok, Ordering::Relaxed);
}

pub fn facts() -> Option<Facts> {
	lock(&FACTS).clone()
}

/// [PC] nav lane: the row a mouse request is taking the cursor to (drawn selected at once; modern_jump.rs `Pend`).
static PEND: crate::modern_jump::Pend<(u32, usize)> = crate::modern_jump::Pend::new();

pub fn pending(record: u32) -> Option<usize> {
	PEND.get().and_then(|(p, row)| (record == p).then_some(row))
}

/// Use the record actually on screen. The game can be one page ahead
/// when a click arrives after the new menu's first field.
pub fn request(record: u32, row: usize, pick: bool, back: bool) {
	*lock(&REQ) = Some(Click { record, row, pick, back });
	PEND.set((!back).then_some((record, row)));
	SEQ.fetch_add(1, Ordering::Relaxed);
}

fn child_request(child: &mut Option<crate::modern_walk::Walk>, kind: Kind, row: usize, pick: bool) {
	use crate::modern_screen::{DOWN, UP};
	use rac_engine::input::binds::{BIT, CROSS};
	let walk = child.get_or_insert_with(|| crate::modern_walk::Walk::new(UP, DOWN));
	walk.to(row, if pick && kind.selects() { BIT[CROSS] } else { 0 });
}

fn request_row(child: &mut Option<crate::modern_walk::Walk>, f: &Facts, row: usize, pick: bool) {
	use crate::modern_screen::{DOWN, UP};
	// Both albums wrap at their ends. Walk a single step even when the
	// corresponding button is on the other side of the list.
	if f.kind.album() && row < f.rows.len() && f.cur.abs_diff(row) + 1 == f.rows.len() {
		let walk = child.get_or_insert_with(|| crate::modern_walk::Walk::new(UP, DOWN));
		walk.press(if f.cur == 0 { UP } else { DOWN });
	} else {
		child_request(child, f.kind, row, pick);
	}
}

/// Game thread, once per field after `modern_qs::filter`: the buttons the game gets. Without a modern Help page the pad is
/// returned unchanged, bit for bit.
pub fn filter(ram: &[u8], b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	let b = challenge::filter(ram, b, &mut g.texts);
	let f = if rac_engine::ui::is_open() { None } else { read(ram, g) };
	let Some(f) = f else {
		*lock(&FACTS) = None;
		g.ship = None;
		g.child = None;
		(g.drive, g.seq, g.last) = (Drive::default(), SEQ.load(Ordering::Relaxed), b);
		PEND.set(None);
		return (b, s);
	};
	let seq = SEQ.load(Ordering::Relaxed);
	if seq != g.seq {
		g.seq = seq;
		if let Some(Click { row, pick, back, .. }) = lock(&REQ).take().filter(|c| c.applies(&f)) {
			let mut d = Drive::default();
			(d.target, d.confirm, d.back) = (Some(row), pick && f.kind.selects(), back);
			if f.kind == Kind::Help {
				d.at = crate::modern_jump::at(crate::modern_jump::manager(ram), crate::modern_screen::mgr_off(CURSOR));
			} else if f.kind == Kind::Special {
				let off = crate::modern_screen::mgr_off(crate::modern_optlist::LIST_OFF) + 0x1c0;
				d.at = crate::modern_jump::at(crate::modern_jump::manager(ram), off);
			}
			if !back && !matches!(f.kind, Kind::Help | Kind::Special) {
				// Nested pages can clamp instead of wrapping. Walk monotonically
				// and only confirm once the real cursor reaches the target.
				request_row(&mut g.child, &f, row, pick);
				g.drive = Drive::default();
			} else {
				g.child = None;
				g.drive = d;
			}
		}
	}
	// [b126 Q2d] rac-rs2#28: L1 / R1 switch to the previous / next tab here too (the shell shows LB / RB).
	let b = crate::modern_tabs::bumpers(f.kind.tab(), b);
	// [PC] nav lane: a tab clicked on the tab bar (modern_tabs.rs): back to the root first.
	if crate::modern_tabs::want_back_on(f.kind.tab(), g.page) {
		let mut d = Drive::default();
		d.back = true;
		g.child = None;
		g.drive = d;
	}
	// On the Goodies picture viewers retail uses Circle for Previous.
	let mut out = if f.kind.album() { b } else { crate::modern_screen::circle_back(b) };
	if let Some(walk) = g.child.as_mut().filter(|w| w.busy()) {
		let w = if walk.at_start() && g.last & crate::modern_open::MENU_BTNS != 0 { 0 } else { walk.step(f.cur, f.rows.len(), true) };
		out = (out & !crate::modern_open::MENU_BTNS) | f.kind.pulse(w);
	} else if g.drive.busy() {
		let w = if g.drive.phase == 0 && g.last & crate::modern_open::MENU_BTNS != 0 { 0 } else { g.drive.step(f.cur, f.rows.len()) };
		out = (out & !crate::modern_open::MENU_BTNS) | f.kind.pulse(w);
	}
	g.last = out;
	if SEQ.load(Ordering::Relaxed) == g.seq {
		let target = g.drive.target.filter(|_| !g.drive.back).or_else(|| g.child.as_ref().and_then(|w| w.target()));
		PEND.set(target.map(|row| (f.record, row)));
	}
	*lock(&FACTS) = Some(f);
	(out, s)
}

#[cfg(test)]
#[path = "modern_help_tests.rs"]
mod tests;
