//! [PC] The modern Options page's door in R&C2 (parity wave 2 B; R&C1's twin is rac1/retail/modern_swallow.rs): Cross on the Camera
//! row of the retail Options list (Pause -> Options) opens the engine's modern page on its Camera tab instead of the retail Camera
//! page; the press is swallowed (the game never sees it), and Triangle / Esc on the modern page returns to the retail Options list.
//! Open with every menu style (Original / Classic = retail pause / title / vendor only; [b87 N] Original also opens the page on
//! its Display tab from the title Options list's PS2 screen row, `title_decide`); off with the UI pipes refused, or while the page
//! is already up: then the pad is returned unchanged, bit for bit.
//!
//! The menu facts [C] (par-w2c/par-w2d RAM dumps of Pause -> Options on levels 26 (st17/0110) and 23 (st23/0329), disassembly of
//! the Options page handler, descriptor word 0):
//! - The menu globals block G moves per level (0x1fea40 on 26, 0x1ff9c0 on 23): it is found by the shape of the Options handler's
//!   Triangle branch, `andi v0,a0,0x10; beqz; lui v0,HI; addiu v0,v0,LO; lw v1,0x14(v0); lw v1,0xe0(v1)` (`find`). G+0x14 = the
//!   current menu page record (0 with no menu up); record +0xe0 = parent page, +0xe4 = page id (pause list 2, Options 8).
//! - The menu list object L = *B + 0x3c210, B found by `lui v0,HI; lw v0,LO(v0); .. lui a0,3; ori a0,a0,0xc210` (0x1a90cc on both
//!   levels). L+0x31c = list depth (the Options list is depth 1), the row index at L+0x1b8 + 4 x depth, the row table at L+0x310 +
//!   4 x depth for depth 0 and 1 (0x318 deeper; the item getter 0x42ee80 on level 26). Row records are 0x14 bytes: +4 text id
//!   (Camera 0xba9), +0xc the page the row opens (the Camera page: id 29, parent = the Options record).
//! - L keeps its last row after the menu closes (stale): the page id gates it.
//! - [b71 M] USA (SCUS-97268 v2.00): the code forms L as `ori a0,a0,0xc160` (L = *B + 0x3c160: the manager's object is 0xb0 shorter
//!   there, `modern_screen::mgr_off`) [C: 15 sites on each disc, b71/m/offs.py]; text ids are USA's (`modern_screen::untid`); the
//!   manager word holds a boot string at the title (`modern_screen::mgr_word`).
//!
//! `decide` is the pure core (no RAM) so the tests need no game; `filter` is the game thread's call once per field.
use rac_engine::input::binds::{BIT, CROSS};
use rac_engine::ui::menu_host;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

/// Page ids [C]: the Options list, and the Camera page its Camera row opens.
pub const OPTIONS_PAGE: u32 = 8;
pub const CAMERA_PAGE: u32 = 29;
/// The Camera row's text id [C].
pub const CAMERA_TEXT: u32 = 0xba9;
/// The face buttons, Select, Start and the d-pad: what a swallowed press clears.
pub const MENU_BTNS: u16 = 0xf9f0;

/// Where the menu facts live on the level in RAM (`find`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locs {
	/// The menu globals block G.
	pub g: u32,
	/// The word holding the menu list object's base (L = *base + 0x3c210).
	pub base: u32,
	/// Where G's code shape was found (checked again before the next use: a new level moves it).
	pub at: u32,
	/// [b103 M2] Where the base word's code shape was found (checked again too).
	pub base_from: u32,
}

/// The menu as one field sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snap {
	pub page_id: u32,
	pub depth: u32,
	/// The current row's text id and the page id it opens (0 = none) and that page's parent record.
	pub text: u32,
	pub target_id: u32,
	pub target_parent: u32,
	/// The current page record.
	pub page: u32,
	/// The menu manager word at `Locs::base` (0x1a90cc on most levels, 0x1a910c on levels 1 and 25: the level's code names it).
	pub manager: u32,
	/// Where that word is (`Locs::base`): the level's block of menu globals moves with it (Quick Select's ring pointer, 0x1a91a0 /
	/// 0x1a91e0 on level 1 [C RAM 2026-11-12]).
	pub base: u32,
	/// The menu globals block G (`Locs::g`; 0x1f2840 at the title, elsewhere per level).
	pub g: u32,
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn imm(w: u32) -> i32 {
	(w & 0xffff) as u16 as i16 as i32
}

/// Whether G's code shape starts at `a`.
fn g_at(ram: &[u8], a: u32) -> Option<u32> {
	let w = |k: u32| rd(ram, a + k);
	let ok = w(0) == 0x3082_0010 && w(4) >> 16 == 0x1040 && w(8) >> 16 == 0x3c02 && w(12) >> 16 == 0x2442 && w(16) == 0x8c43_0014 && w(20) == 0x8c63_00e0;
	ok.then(|| (((w(8) & 0xffff) << 16) as i32 + imm(w(12))) as u32)
}

fn base_at(ram: &[u8], a: u32) -> Option<u32> {
	let w = |k: u32| rd(ram, a + k);
	if w(0) >> 16 != 0x3c02 || w(4) >> 16 != 0x8c42 {
		return None;
	}
	let ori = 0x3484_0000 | (crate::modern_screen::mgr_off(0x3c210) & 0xffff); // [b71 M] USA 0xc160
	(8..28).step_by(4).any(|k| w(k) == 0x3c04_0003 && w(k + 4) == ori).then(|| (((w(0) & 0xffff) << 16) as i32 + imm(w(4))) as u32)
}

/// Scans the level's code (0x200000..0x600000) for both shapes.
pub fn find(ram: &[u8]) -> Option<Locs> {
	let (mut g, mut base) = (None, None);
	for a in (0x20_0000u32..0x60_0000).step_by(4) {
		if g.is_none() {
			g = g_at(ram, a).map(|v| (v, a));
		}
		if base.is_none() {
			base = base_at(ram, a).map(|v| (v, a));
		}
		if g.is_some() && base.is_some() {
			break;
		}
	}
	let ((g, at), (base, base_from)) = (g?, base?);
	Some(Locs { g, base, at, base_from })
}

/// The menu of this field (None: no menu page is current).
pub fn snap(ram: &[u8], l: &Locs) -> Option<Snap> {
	let page = rd(ram, l.g + 0x14);
	if page == 0 {
		return None;
	}
	let manager = crate::modern_screen::mgr_word(rd(ram, l.base)); // [b71 M] USA title: no pointer = 0
	let list = manager.wrapping_add(crate::modern_screen::mgr_off(0x3c210));
	let depth = rd(ram, list + 0x31c);
	let idx = rd(ram, list + 0x1b8 + 4 * depth.min(15));
	let table = rd(ram, list + 0x310 + 4 * depth.min(2));
	let item = table.wrapping_add(idx.min(255) * 0x14);
	let target = rd(ram, item + 0xc);
	let (target_id, target_parent) = if target == 0 { (0, 0) } else { (rd(ram, target + 0xe4), rd(ram, target + 0xe0)) };
	let text = crate::modern_screen::untid(rd(ram, item + 4)).unwrap_or(0); // [b71 M] PAL id (0 = no known text)
	Some(Snap { page_id: rd(ram, page + 0xe4), depth, text, target_id, target_parent, page, manager, base: l.base, g: l.g })
}

/// Whether the press `pad` on this menu opens the modern page: the Options list current, its cursor on the Camera row, Cross down,
/// the Modern menu style, the UI pipes working.
pub fn decide(s: Option<&Snap>, pad: u16, modern: bool, gpu_ok: bool) -> bool {
	if !modern || !gpu_ok || pad & crate::modern_screen::confirm_mask() == 0 { // [J2W] JP: Circle too
		return false;
	}
	let Some(s) = s else { return false };
	s.page_id == OPTIONS_PAGE && s.depth == 1 && s.text == CAMERA_TEXT && s.target_id == CAMERA_PAGE && s.target_parent == s.page
}

/// The open request for the window thread (the tab id).
static REQUEST: Mutex<Option<&'static str>> = Mutex::new(None);
static LOCS: Mutex<LocsCache> = Mutex::new(LocsCache::new());
/// The window's verdict on the UI pipes (`ui::gpu::refused()`), set each display frame.
static GPU_REFUSED: AtomicBool = AtomicBool::new(false);
/// The retail Options list is still the current page (the modern page lives while it is).
static OPTIONS_UP: AtomicBool = AtomicBool::new(true);
/// The game thread's raw pad of the newest field (buttons << 32 | sticks), for the page's pad input.
static PAD: AtomicU64 = AtomicU64::new(0x8080_8080);

/// A left click in the window since the last field (window thread sets it, `filter` takes it).
static CLICK: AtomicBool = AtomicBool::new(false);

/// Window thread: a left mouse press (cursor free, page down): the next field's door treats it as Cross on the Camera row.
pub fn note_click() {
	CLICK.store(true, Ordering::Relaxed);
}

pub fn set_gpu_refused(r: bool) {
	GPU_REFUSED.store(r, Ordering::Relaxed);
}

// [b45 P4B] The visible PC rows of the modern Options list (modern_optlist.rs: Display, Graphics, title Camera) open the page on
// their tab; `front` = from the title's Options (R&C1 rac1/modern_menu/host.rs `open(o.front, ..)`). Game thread.
static FRONT: AtomicBool = AtomicBool::new(false);
pub fn request_tab(tab: &'static str, front: bool) {
	FRONT.store(front, Ordering::Relaxed);
	if let Ok(mut r) = REQUEST.lock() {
		r.get_or_insert(tab);
	}
	OPTIONS_UP.store(true, Ordering::Relaxed);
}
/// [b45 P4B] Window thread, at the open: whether the request came from the title (read once; the door's own requests are not).
pub fn take_front() -> bool {
	FRONT.swap(false, Ordering::Relaxed)
}

/// Window thread: the pending open request.
pub fn take_open() -> Option<&'static str> {
	REQUEST.lock().ok().and_then(|mut r| r.take())
}

pub fn options_up() -> bool {
	OPTIONS_UP.load(Ordering::Relaxed)
}

// [b46 U6] Item 1: the PC Options page's device follows the REAL controller. The engine page marks the pad as the device on every
// button edge of the pad it is handed, and the field's merged pad holds the keys and clicks too (kbm_table), so a key turned into
// Cross flipped the hint bar to pad glyphs. A played session hands the page only the connected controller's report (R&C1's rule,
// rac1/host/handler/frame_ui.rs pad_peek); scripted runs (dev feed, window shots, replays) keep the merged pad, their only input.
static REAL_PAD: AtomicU64 = AtomicU64::new(0x8080_8080);
static DRIVEN: AtomicBool = AtomicBool::new(false);

/// Window thread, every poll: the connected controller's report in the standard layout (None = no controller: idle).
pub fn note_real_pad(p: Option<&rac_engine::input::pad::PadState>) {
	let v = p.map_or(0x8080_8080, |p| (p.buttons as u64) << 32 | u32::from_le_bytes(p.sticks) as u64);
	REAL_PAD.store(v, Ordering::Relaxed);
}

/// Scripted input (dev feed, window shots, a replay): the page reads the merged pad.
pub fn set_driven(on: bool) {
	DRIVEN.store(on, Ordering::Relaxed);
}

/// The pad the Options page reads (window thread, host/menu.rs).
pub fn page_pad() -> (u16, [u8; 4]) {
	if DRIVEN.load(Ordering::Relaxed) {
		return pad();
	}
	let p = REAL_PAD.load(Ordering::Relaxed);
	((p >> 32) as u16, (p as u32).to_le_bytes())
}

/// The newest field's raw pad (buttons, sticks rx ry lx ly).
pub fn pad() -> (u16, [u8; 4]) {
	let p = PAD.load(Ordering::Relaxed);
	((p >> 32) as u16, (p as u32).to_le_bytes())
}

/// [b87 N] The menu style (Options -> Display -> System -> Menu style; key `menustyle`). Modern = the game's screens redrawn
/// (the default, no key). Original = every game screen retail (pause, title, shop, map, card boxes, as Classic), the PC options
/// still on the modern page: its door on the pause Options list's Camera row and on the title Options list's PS2 screen row
/// (`title_decide`). Classic = the same retail screens; the title keeps retail's PS2 screen page (the Camera door stays: R&C2 has
/// no classic PC option pages).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
	#[default]
	Modern,
	Original,
	Classic,
	/// [b100 R2a] Modern 1.0 (file word `modern1`, set in the launcher): the modern screens in the old look; every `modern()` gate
	/// treats it as Modern. The in-game row has no value for it (the row shows "Modern 1.0" while the file holds it, index 0).
	Modern1,
}

impl Style {
	/// The Menu style row's value (0 Modern, 1 Original, 2 Classic).
	pub fn index(self) -> i32 {
		match self {
			Style::Modern | Style::Modern1 => 0,
			Style::Original => 1,
			Style::Classic => 2,
		}
	}
	/// The row value `i` (out of range = Modern).
	pub fn from_index(i: i32) -> Style {
		match i {
			1 => Style::Original,
			2 => Style::Classic,
			_ => Style::Modern,
		}
	}
	/// The options file's word (Modern = no key).
	pub fn key(self) -> Option<&'static str> {
		match self {
			Style::Modern => None,
			Style::Original => Some("original"),
			Style::Classic => Some("classic"),
			Style::Modern1 => Some("modern1"),
		}
	}
	/// A file or env word (trimmed, any case); None for an unknown word.
	pub fn parse(v: &str) -> Option<Style> {
		let v = v.trim();
		[Style::Modern, Style::Original, Style::Classic, Style::Modern1].into_iter().find(|s| v.eq_ignore_ascii_case(s.key().unwrap_or("modern")))
	}
}

/// The style the options file holds (what the Menu style row shows; `RAC_MENU_STYLE` is not part of it).
pub fn file_style(o: &rac_engine::pcopts::PcOptions) -> Style {
	o.extra_get("menustyle").and_then(Style::parse).unwrap_or_default()
}

/// The style in force: RAC_MENU_STYLE wins (an unknown word = Modern), else the options file.
pub fn style() -> Style {
	let o = crate::options::get(); // [b101 R2a] read ONCE per call (also feeds the skin sync)
	let s = match std::env::var("RAC_MENU_STYLE") {
		Ok(v) => Style::parse(&v).unwrap_or_default(),
		Err(_) => file_style(&o),
	};
	#[cfg(not(test))]
	sync_skin_with(s, &o);
	s
}

/// Whether the game's screens are redrawn (Modern 2.0 and Modern 1.0).
pub fn modern() -> bool {
	matches!(style(), Style::Modern | Style::Modern1)
}

/// [b100 R2a] The Menu style row's value 0 reads "Modern 1.0" while the file holds `modern1` (the row has no value of its own for it).
pub fn sync_row_label(o: &rac_engine::pcopts::PcOptions) {
	if file_style(o) == Style::Modern1 {
		rac_engine::ui::live::set("menustyle", 0, "Modern 1.0".to_string());
	} else {
		rac_engine::ui::live::clear("menustyle", 0);
	}
}

/// [b100 R2a] The engine skin of style `s`: Modern 1.0 = V1, every other style V2 (Original and Classic keep the engine Options
/// pages in the 2.0 look); the weapon grid shape from the file key `menugrid` (`cards`). Set when the style changes (and at the
/// first call), so a change of the row or the file follows within a frame.
pub fn sync_skin(s: Style) {
	sync_skin_with(s, &crate::options::get());
}

/// [b101 R2a] `sync_skin` with the options the caller already read. The skin and the cards flag are set and the code is stored
/// under one lock (compare and set inside it), so two threads asking with different styles cannot leave the skin of one under
/// the code of the other (review b100 E1); the unlocked fast path only trusts a code that was stored after the skin was set.
pub fn sync_skin_with(s: Style, o: &rac_engine::pcopts::PcOptions) {
	use rac_engine::ui::skin;
	let cards = o.extra_get("menugrid").is_some_and(|v| v.trim().eq_ignore_ascii_case("cards"));
	let code = (s == Style::Modern1) as u8 | (cards as u8) << 1 | 4;
	if SKIN_CODE.load(Ordering::Acquire) == code {
		return;
	}
	let _g = SKIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
	if SKIN_CODE.load(Ordering::Relaxed) == code {
		return;
	}
	skin::set(if s == Style::Modern1 { skin::Skin::V1 } else { skin::Skin::V2 });
	skin::set_cards(cards);
	SKIN_CODE.store(code, Ordering::Release);
}

static SKIN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static SKIN_CODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// [b87 N] The title Options list's current row (PAL text id) while the title's own Options list is the current page (None
/// elsewhere): its parent is the title root (`modern_screen::gate` = Title), and the list widget's table belongs to this page (its
/// first row opens a child of the Options record: modern_optlist.rs `list_of`).
pub fn title_row(ram: &[u8], s: &Snap) -> Option<u32> {
	if s.page_id != OPTIONS_PAGE {
		return None;
	}
	let parent = rd(ram, s.page + 0xe0);
	if parent == 0 {
		return None;
	}
	let kind = crate::modern_screen::gate(rd(ram, parent + 0xe4), rd(ram, parent + 0xe0), crate::modern_screen::manager(ram, s), crate::modern_screen::title_state(ram));
	if kind != Some(crate::modern_screen::Kind::Title) {
		return None;
	}
	let table = rd(ram, crate::modern_optlist::title_list_table());
	let first = rd(ram, table.wrapping_add(0xc));
	if first == 0 || rd(ram, first + 0xe0) != s.page {
		return None;
	}
	let cur = rd(ram, crate::modern_optlist::title_list_cursor());
	crate::modern_optlist::row_ids(ram, table)?.get(cur as usize).copied()
}

/// [b87 N] Whether the press `pad` on the title Options list row `row` opens the modern page on its Display tab: the Original
/// menu style, the UI pipes working, Cross down, the PS2 screen row (PAL Adjust screen, USA Progressive Scan: the row Modern maps
/// to the PC Display tab too, modern_optlist_set.rs `S_DOOR`). Pure.
pub fn title_decide(st: Style, row: Option<u32>, pad: u16, gpu_ok: bool) -> bool {
	use crate::modern_optlist::set::{ID_ADJUST, ID_PROGRESSIVE};
	st == Style::Original && gpu_ok && pad & crate::modern_screen::confirm_mask() != 0 && matches!(row, Some(ID_ADJUST | ID_PROGRESSIVE))
}

/// The doors for the Cross in `b` (the UI pipes working): the pause Options list's Camera row in every style, then (Original) the
/// title Options list's PS2 screen row. True = a request is posted: the press stays away from the game.
fn doors(ram: &[u8], b: u16) -> bool {
	let snap = snap_now(ram);
	if decide(snap.as_ref(), b, true, true) {
		if let Ok(mut r) = REQUEST.lock() {
			r.get_or_insert("camera");
		}
		OPTIONS_UP.store(true, Ordering::Relaxed);
		return true;
	}
	let st = style();
	if st == Style::Original && title_decide(st, snap.as_ref().and_then(|s| title_row(ram, s)), b, true) {
		request_tab("display", true);
		return true;
	}
	false
}

/// [b47 X3] (W6 U4) Calls left to skip after a failed `find`: the 4 MB scan runs once per ~16 calls while no menu page record
/// exists, not on every call (a menu opens at most a few calls later).
// [b48 Y3] Review minor 2: counted in game FIELDS (TICK is advanced once per field by `filter`), not in calls: one failed find
// blanks the readers for BACKOFF_FIELDS fields at most, however many callers ask in a field. BACKOFF_UNTIL = first tick that scans again.
static TICK: AtomicU64 = AtomicU64::new(1);
const BACKOFF_FIELDS: u64 = 3;
/// [b103 M2] After a level-key change `find` runs again every `SETTLE_EVERY` fields for `SETTLE_FIELDS` fields (a level's code
/// can arrive after the key changes, and the previous level's G / base shape can outlive the change above the new code: R42).
pub const SETTLE_FIELDS: u64 = 600;
pub const SETTLE_EVERY: u64 = 30;

/// [b103 M2] Whether a settle re-find is due at field `t` (the key changed at `changed`, the last find ran at `found`). Pure.
pub fn settle_due(t: u64, changed: u64, found: u64) -> bool {
	t.saturating_sub(changed) <= SETTLE_FIELDS && t.saturating_sub(found) >= SETTLE_EVERY
}

/// `LOCS` with what decides its re-finds (fields of `TICK`).
pub struct LocsCache {
	locs: Option<Locs>,
	/// [b48 Y3] First field that scans again after a failed find.
	backoff_until: u64,
	/// [b71 M3] The front end it was found in (USA: the copy after Quit Game; PAL: always false).
	post: bool,
	/// [b103 M2] The level key (`disc_usa::level_key`), the field it last changed and the field of the last find.
	key: Option<u32>,
	changed: u64,
	found: u64,
	/// Finds made (tests).
	pub finds: u32,
}

impl LocsCache {
	pub const fn new() -> LocsCache {
		LocsCache { locs: None, backoff_until: 0, post: false, key: None, changed: 0, found: 0, finds: 0 }
	}

	/// The menu places for field `t` on the level key `key`; `post` = the USA post-quit front end is loaded.
	pub fn get(&mut self, ram: &[u8], t: u64, key: u32, post: bool) -> Option<Locs> {
		// [b71 M3] USA: the front-end copy after Quit Game (linked at 0x34a990, `front_copy`) leaves the last level's G shape in
		// place (Aranos: 0x34f7e8 -> G 0x1febc0, its page word 0) [C RAM b71/fo/q/dumps_qm 4300..5500: both shapes there, the
		// copy's at 0x2d0f28 -> 0x1ee7c0 first]: the cached level G stayed "valid" and the title after Quit Game was never a menu
		// (classic root). A flip of the loaded front end drops the cache. PAL: never flips here (its copy overwrites the level's shape).
		let flipped = std::mem::replace(&mut self.post, post) != post;
		// [b103 M2] A level-key change drops the cache and starts the settle re-finds; G AND base are re-checked at their shapes.
		let rekey = self.key.replace(key) != Some(key);
		if rekey {
			self.changed = t;
		}
		let valid = self.locs.is_some_and(|x| g_at(ram, x.at) == Some(x.g) && base_at(ram, x.base_from) == Some(x.base));
		if flipped || rekey || !valid {
			if t < self.backoff_until {
				self.locs = None;
				return None;
			}
			self.locs = self.find_at(ram, t);
			if self.locs.is_none() {
				self.backoff_until = t + BACKOFF_FIELDS;
			}
		} else if settle_due(t, self.changed, self.found) {
			// A valid cache is kept when the find answers nothing; a different answer (an earlier shape) replaces it.
			self.locs = self.find_at(ram, t).or(self.locs);
		}
		self.locs
	}

	fn find_at(&mut self, ram: &[u8], t: u64) -> Option<Locs> {
		self.finds += 1;
		self.found = t;
		find(ram)
	}
}

pub(crate) fn snap_now(ram: &[u8]) -> Option<Snap> {
	let mut l = LOCS.lock().unwrap_or_else(|e| e.into_inner());
	// [J2T3] JP = USA's build line: its post-quit copy is relinked too (`front_copy::RUNS_JP`, -0x4000 as USA) [I], so it flips as USA.
	let post = crate::disc_usa::moved() && crate::front_copy::post_quit(ram);
	let key = crate::disc_usa::level_key(rd(ram, crate::disc_usa::va(crate::modern_screen::LEVEL)));
	let locs = l.get(ram, TICK.load(Ordering::Relaxed), key, post)?;
	snap(ram, &locs)
}

/// The current menu page id ([G+0x14] + 0xe4; None with no menu page up). Used by pc_menu_hover.rs.
pub fn page_id_now(ram: &[u8]) -> Option<u32> {
	snap_now(ram).map(|s| s.page_id)
}

/// Game thread, once per field before `set_pad`: the buttons and sticks the game gets. While the modern page is up (or a button
/// held when it closed is still down) the game gets a neutral pad; a Cross that opens the page is cleared with the other menu
/// buttons; everything else is returned unchanged.
pub fn filter(ram: &[u8], b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	PAD.store((b as u64) << 32 | u32::from_le_bytes(s) as u64, Ordering::Relaxed);
	TICK.fetch_add(1, Ordering::Relaxed); // [b48 Y3] one game field
	let (b, s) = crate::modern_optlist::filter(ram, b, s); // [b45 P4B] the modern Options list (its Cross on Camera still opens the door)
	if menu_host::pad_filter(b) {
		if rac_engine::ui::is_open() {
			OPTIONS_UP.store(snap_now(ram).is_some_and(|x| x.page_id == OPTIONS_PAGE || (style() != Style::Original &&
				crate::modern_screen::gate(x.page_id, rd(ram, x.page + 0xe0), crate::modern_screen::manager(ram, &x), crate::modern_screen::title_state(ram))
					== Some(crate::modern_screen::Kind::Pause))), Ordering::Relaxed);
		}
		return (0, [0x80; 4]);
	}
	// A request the window has not opened yet: the press stays away from the game until it has (the game thread can run ahead).
	if REQUEST.lock().is_ok_and(|r| r.is_some()) {
		return (b & !MENU_BTNS, s);
	}
	// [b47 X4] U5: a click is no Cross for the door any more (it opened the PC page from anywhere while retail's cursor sat on
	// Camera): the Classic mouse (pc_menu_hover.rs) presses Cross only on the row under the pointer, and `door_after` below opens
	// the door for that Cross.
	CLICK.store(false, Ordering::Relaxed);
	let door = b;
	if door & crate::modern_screen::confirm_mask() == 0 || rac_engine::pack::get().ui.is_none() {
		return (b, s);
	}
	// The Camera door stays open with every menu style: R&C2 has no classic PC option pages (R&C1 keeps its PC rows in the
	// classic pages), so Original / Classic mean only the retail pause / title / vendor screens (modern_screen.rs). [b87 N]
	// Original adds the title door (`doors`).
	if GPU_REFUSED.load(Ordering::Relaxed) {
		return (b, s);
	}
	if doors(ram, door) {
		return (b & !MENU_BTNS, s);
	}
	(b, s)
}

/// [b47 X4] The door for a Cross the Classic mouse added AFTER `filter` ran this field (pc_input.rs: a click on the Camera row, or the
/// walk's press on arrival; [b87 N] Original: also the title's PS2 screen row): the same decision as `filter`'s, so the click opens
/// the PC page and never retail's Camera / PS2 screen page.
pub fn door_after(ram: &[u8], b: u16) -> u16 {
	if b & BIT[CROSS] == 0 || rac_engine::pack::get().ui.is_none() || GPU_REFUSED.load(Ordering::Relaxed) {
		return b;
	}
	if doors(ram, b) {
		return b & !MENU_BTNS;
	}
	b
}

#[cfg(test)]
#[path = "modern_open_tests.rs"]
mod tests;
