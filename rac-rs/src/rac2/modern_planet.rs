//! [b103 P2, ledger R49] R&C2's planet panel (the page the Galactic Map opens on Cross: planet + area, spinning planet, missions,
//! Platinum Bolts, Exit / Play Movie / Blast Off) in Modern 2.0: the game-thread reader. The game keeps running its own (Classic)
//! panel; this file only READS it and turns a mouse click on a button of the modern frame into one press of that button (Triangle /
//! Circle / Cross) for the game. Keys and the pad reach the game unchanged, bit for bit. Game RAM is never written.
//! Facts [C] (b103 handoff_P.md, boot ELFs PAL SCES_516.07 / USA SCUS_972.68):
//! - The panel is a page record with page id 0x10 whose parent (+0xe0) is the Galactic Map record (page id 0xf); the menu mode
//!   word is the map's (3). (corrected b103 K3b: the ELF addresses below are where the boot ELF's front-end copy keeps them; in a
//!   level the menu code and its data run from the level's own copy at other addresses [C, PAL Tabora dumps
//!   `b103\K3b\dumps1`: panel record 0x291600, map record 0x291408, mission list 0x28bd80, title table 0x28bf50; ELF 0x25e420 /
//!   0x258ba0 / 0x258d70 hold 0 there, ELF 0x1c51d0 a float]. So nothing below is read at a fixed address.)
//! - The shown planet [C K3b]: the map record's word +0x1e0 (`SHOWN_OFF`) = the planet under the map cursor, kept while the panel is
//!   up (the cursor +0x180 turns -1); 7 / 8 in the Siberius / Tabora runs.
//! - Titles: boot table 0x258d70 = {name id, area id} per level (0xb45 + l / 0xb2b + l for 0..=24; 25 = 0x1b23 / none; 26 = 0x1b24 /
//!   0x1b22); "Planet %s" except for levels 2, 5, 10, 23..=26 (`FUN_002dffc8`).
//! - Missions of the shown planet: table pointer u32 at mission list + 4 l (ELF PAL 0x258ba0, USA 0x258b20); the list sits 0x1d0
//!   before the title table (`TITLES_OFF`) and is found by the title table's first ids (`find_list`); records 0x28 bytes (+0 u16 name,
//!   +0x10 u16 flags, +0x24 i16 status 0 not given / 1 open / 2 done); row rule `FUN_0029e4c0` (`rows`).
//! - Input (update PAL 0x2d6548): Triangle back to the map, Cross Blast Off, Circle Play Movie [I: through the widget].
use crate::modern_screen::{untid, Texts, LEVEL};
use crate::modern_walk::Walk;
use rac_engine::input::binds::{BIT, CIRCLE, CROSS, TRIANGLE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const PANEL_ID: u32 = 0x10;
pub const MAP_ID: u32 = 0xf;
/// [b103 K3b] The map record's word holding the planet the panel shows.
pub const SHOWN_OFF: u32 = 0x1e0;
/// [b103 K3b] The title table (ELF 0x258d70) lies this far after the mission list (ELF 0x258ba0) [C both images].
pub const TITLES_OFF: u32 = 0x1d0;
pub const SCAN_LO: u32 = 0x10_0000;
pub const SCAN_HI: u32 = 0x60_0000;
/// Fields between two scans that found no mission list.
pub const LIST_WAIT: u32 = 60;
pub const REC: u32 = 0x28;
pub const MAX_RECS: usize = 16;
pub const LEVELS: u32 = 27;
pub const CROSS_B: u16 = BIT[CROSS];
pub const CIRCLE_B: u16 = BIT[CIRCLE];
pub const TRIANGLE_B: u16 = BIT[TRIANGLE];

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Mission {
	pub name: String,
	pub done: bool,
}

/// The panel's words (PAL text ids; English backstops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
	pub planet: String,
	pub missions: String,
	pub plat: String,
	pub found: String,
	pub used: String,
	pub remain: String,
	pub exit: String,
	pub play_movie: String,
	pub blast_off: String,
}

impl Default for Words {
	fn default() -> Self {
		let s = |t: &str| t.to_string();
		Words {
			planet: s("Planet"),
			missions: s("Missions"),
			plat: s("Platinum Bolts"),
			found: s("Found"),
			used: s("Used"),
			remain: s("Remain"),
			exit: s("Exit"),
			play_movie: s("Play Movie"),
			blast_off: s("Blast Off"),
		}
	}
}

/// The (PAL) text ids of the words, in `Words` field order.
pub const WORD_IDS: [u32; 9] = [0xb44, 0xbd6, 0xad3, 0xbcc, 0xbcd, 0xbce, 0xb60, 0x1b61, 0xbe2];

/// A game string without the button glyph in front ("\x12 Exit") and the colon behind ("Found:").
pub fn clean(s: &str) -> String {
	s.trim_start_matches(|c: char| !c.is_alphanumeric()).trim_end_matches(|c: char| c == ':' || c.is_whitespace()).to_string()
}

impl Words {
	pub fn read(get: &dyn Fn(u32) -> Option<String>) -> Words {
		let mut w = Words::default();
		let fields: [&mut String; 9] = [&mut w.planet, &mut w.missions, &mut w.plat, &mut w.found, &mut w.used, &mut w.remain, &mut w.exit, &mut w.play_movie, &mut w.blast_off];
		for (id, dst) in WORD_IDS.iter().zip(fields) {
			if let Some(s) = get(*id).map(|s| clean(&s)).filter(|s| !s.is_empty()) {
				*dst = s;
			}
		}
		w
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planet {
	pub level: u32,
	/// The header title ("Planet Grelbin", or the name alone for the levels retail shows without "Planet").
	pub title: String,
	pub name: String,
	pub loc: String,
	pub rows: Vec<Mission>,
	/// Platinum Bolts found / used / remaining (`modern_items::platinum`).
	pub plat: (u32, u32, u32),
	pub words: Words,
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn rd16(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffe) as usize;
	ram.get(a..a + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as u32)
}

/// Whether the page record `page` (id `page_id`) is the planet panel: id 0x10 under the Galactic Map record (id 0xf).
pub fn gate(ram: &[u8], page_id: u32, page: u32) -> bool {
	if page_id != PANEL_ID {
		return false;
	}
	let parent = rd(ram, page.wrapping_add(0xe0));
	parent != 0 && rd(ram, parent.wrapping_add(0xe4)) == MAP_ID
}

/// [b103 K3b] The mission list: the title table's first two rows (ids `tid`-mapped for the running disc) found in RAM, then
/// TITLES_OFF back; every listed pointer must be 0 or a RAM address.
pub fn find_list(ram: &[u8], tid: &dyn Fn(u32) -> u32) -> Option<u32> {
	let sig = [tid(0xb45), tid(0xb2b), tid(0xb46), tid(0xb2c)];
	let hi = SCAN_HI.min(ram.len() as u32);
	let mut a = SCAN_LO + TITLES_OFF;
	while a + 16 <= hi {
		if rd(ram, a) == sig[0] && rd(ram, a + 4) == sig[1] && rd(ram, a + 8) == sig[2] && rd(ram, a + 12) == sig[3] {
			let list = a - TITLES_OFF;
			if (0..LEVELS).all(|l| matches!(rd(ram, list + 4 * l), 0 | 0x10_0000..=0x1ff_ffff)) {
				return Some(list);
			}
		}
		a += 4;
	}
	None
}

/// The planet name and area text ids of `level` (the boot table 0x258d70).
pub fn title_ids(level: u32) -> (Option<u32>, Option<u32>) {
	match level {
		0..=24 => (Some(0xb45 + level), Some(0xb2b + level)),
		25 => (Some(0x1b23), None),
		26 => (Some(0x1b24), Some(0x1b22)),
		_ => (None, None),
	}
}

/// Whether retail writes "Planet <name>" (true) or the name alone (`FUN_002dffc8`).
pub fn planet_word(level: u32) -> bool {
	!matches!(level, 2 | 5 | 10 | 23..=26)
}

/// The header title from the word "Planet" (or a "Planet %s" form) and the name.
pub fn title(level: u32, word: &str, name: &str) -> String {
	if !planet_word(level) || word.is_empty() {
		return name.to_string();
	}
	if word.contains("%s") { word.replacen("%s", name, 1) } else { format!("{word} {name}") }
}

/// The listed missions of the table at `table` (`FUN_0029e4c0`): a record is skipped with flags & 2, with status 0, or with flags
/// & 1 once done; the list ends when the NEXT record's name is 0 (an empty table: the first name is 0). Name ids read from RAM are
/// USA ids on the USA disc (`untid`).
pub fn rows(ram: &[u8], table: u32, name: &dyn Fn(u32) -> Option<String>) -> Vec<Mission> {
	let mut out = Vec::new();
	if table == 0 || rd16(ram, table) == 0 {
		return out;
	}
	let mut a = table;
	for _ in 0..MAX_RECS {
		let id = rd16(ram, a);
		let flags = rd16(ram, a + 0x10);
		let status = rd16(ram, a + 0x24) as i16;
		let skip = flags & 2 != 0 || status == 0 || (flags & 1 != 0 && status == 2);
		if !skip {
			out.push(Mission { name: untid(id).and_then(name).unwrap_or_default(), done: status == 2 });
		}
		if rd16(ram, a + REC) == 0 {
			break;
		}
		a += REC;
	}
	out
}

/// [b103 K2] What the cached panel words depend on.
type WordsKey = (u32, bool, u8);

#[derive(Default)]
struct Game {
	texts: Option<Texts>,
	retry: u32,
	/// [b103 K2] (review m1) The words and their key (level, text table found, language byte): an English backstop read before the
	/// table was found never sticks, and an in-level Language change re-reads.
	words: Option<(WordsKey, Words)>,
	walk: Option<Walk>,
	/// [b103 K3b] The mission list found for a level key (`disc_usa::level_key`), and fields to wait after a miss.
	list: Option<(u32, u32)>,
	list_wait: u32,
}

/// The mission list of this level (scanned once per level key; a miss waits LIST_WAIT fields).
fn list(ram: &[u8], g: &mut Game, key: u32) -> Option<u32> {
	if let Some((k, a)) = g.list {
		if k == key {
			return Some(a);
		}
		g.list = None;
		g.list_wait = 0;
	}
	if g.list_wait > 0 {
		g.list_wait -= 1;
		return None;
	}
	match find_list(ram, &crate::modern_screen::tid) {
		Some(a) => {
			g.list = Some((key, a));
			Some(a)
		}
		None => {
			g.list_wait = LIST_WAIT;
			None
		}
	}
}

static GAME: Mutex<Option<Game>> = Mutex::new(None);
static PLANET: Mutex<Option<Planet>> = Mutex::new(None);
static ASK: Mutex<Option<u16>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn set_ready(ok: bool) {
	READY.store(ok, Ordering::Relaxed);
}

/// The panel of this field (None: not showing).
pub fn planet() -> Option<Planet> {
	lock(&PLANET).clone()
}

/// Window thread: one press of `bit` (Triangle / Circle / Cross) for the game (the newest wins).
pub fn ask(bit: u16) {
	*lock(&ASK) = Some(bit);
}

fn texts(ram: &[u8], g: &mut Game) -> Option<Texts> {
	if g.texts.is_some_and(|t| t.still(ram)) {
		return g.texts;
	}
	if g.retry > 0 {
		g.retry -= 1;
		return None;
	}
	g.texts = Texts::find(ram);
	if g.texts.is_none() {
		g.retry = 50;
	}
	g.texts
}

/// Reads the panel (None: not up). The text table is looked up only once the mode word and the page say the panel is up.
fn read_page(ram: &[u8], g: &mut Game) -> Option<Planet> {
	let here = rd(ram, crate::disc_usa::va(LEVEL));
	let mode = rd(ram, crate::disc_usa::va(if here == 1 { crate::modern_map::MODE_L1 } else { crate::modern_map::MODE }));
	if mode != crate::modern_map::MAP_MODE {
		return None;
	}
	let s = crate::modern_open::snap_now(ram)?;
	if !gate(ram, s.page_id, s.page) {
		return None;
	}
	let level = rd(ram, rd(ram, s.page + 0xe0) + SHOWN_OFF);
	if level >= LEVELS {
		return None;
	}
	let mtab = list(ram, g, crate::disc_usa::level_key(here));
	let t = texts(ram, g);
	let get = |id: u32| t.and_then(|t| t.get(ram, id)).filter(|x| !x.is_empty());
	let (en_name, en_loc) = crate::modern_map::english(level).unzip();
	let (name_id, loc_id) = title_ids(level);
	let name = name_id.and_then(get).or_else(|| en_name.map(str::to_string)).unwrap_or_else(|| format!("{level}"));
	let loc = loc_id.and_then(get).or_else(|| en_loc.map(str::to_string)).unwrap_or_default();
	let key: WordsKey = (here, t.is_some(), ram.get(crate::disc_usa::va(crate::modern_screen::LANG_WORD) as usize).copied().unwrap_or(0));
	if g.words.as_ref().map(|w| w.0) != Some(key) {
		g.words = Some((key, Words::read(&get)));
	}
	let words = g.words.as_ref().map(|w| w.1.clone()).unwrap_or_default();
	let rows = mtab.map_or_else(Vec::new, |m| rows(ram, rd(ram, m + 4 * level), &get));
	Some(Planet { level, title: title(level, &words.planet, &name), name, loc, rows, plat: crate::modern_items::platinum(ram), words })
}

/// Game thread, once per field: reads the panel; the pad goes to the game unchanged but for the one press a click asked for.
pub fn filter(ram: &[u8], b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	let on = READY.load(Ordering::Relaxed) && crate::modern_open::modern() && rac_engine::ui::skin::v2() && !rac_engine::ui::is_open();
	let p = if on { read_page(ram, g) } else { None };
	let Some(p) = p else {
		*lock(&PLANET) = None;
		*lock(&ASK) = None;
		g.walk = None;
		return (b, s);
	};
	let mut out = b;
	if let Some(bit) = lock(&ASK).take() {
		g.walk.get_or_insert_with(|| Walk::new(0, 0)).press(bit);
	}
	if let Some(w) = g.walk.as_mut().filter(|w| w.busy()) {
		out = (out & !crate::modern_open::MENU_BTNS) | w.step(0, 1, true);
	}
	*lock(&PLANET) = Some(p);
	(out, s)
}

#[cfg(test)]
#[path = "modern_planet_tests.rs"]
mod tests;
