//! R&C2 in-level Map / Missions pages for Modern 2.0 [b102 M3/M4, ledger R36]: the display-only reader. The game keeps running its
//! own Classic pages (every key and click reaches it unchanged); this file only READS the page the game has open (page id 0xb = the
//! level map, 0xc = its mission list) and the host draws a modern frame round the pictures retail renders. Game RAM is never written.
//! Facts: `rac2/notes_area_map.md`.
use crate::modern_screen::{untid, Texts, LEVEL};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const MAP_ID: u32 = 0xb;
pub const MISSIONS_ID: u32 = 0xc;
/// The cursor's mission index on the missions page, the shown description id.
pub const CUR_OFF: u32 = 0x180;
pub const SHOWN_DESC_OFF: u32 = 0x27c;
/// One mission record (0x28 bytes): +0 name id, +0x10 index << 16, +0x14 description id, +0x24 status (0 hidden, 1 open, 2 done).
pub const REC: u32 = 0x28;
pub const NO_MISSION: u32 = 0xffff_ffff;
pub const SLIM_LEVEL: u32 = 24;
pub const DONE_TEXT: u32 = 0x112d;
pub const MAX_RECS: usize = 48;
pub const SCAN_LO: u32 = 0x10_0000;
pub const SCAN_HI: u32 = 0x60_0000;
const ID_LO: u32 = 0x1000;
const ID_HI: u32 = 0x1600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	Map,
	Missions,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Mission {
	pub name: String,
	pub done: bool,
}

/// The page's words (PAL text ids; English backstops when a table does not hold them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
	pub map: String,
	pub missions: String,
	pub planet: String,
	pub no_map: String,
	pub view_missions: String,
	pub play_movie: String,
	pub prev_map: String,
	pub next_map: String,
	pub track_zoom: String,
	pub exit: String,
}

impl Default for Words {
	fn default() -> Self {
		let s = |t: &str| t.to_string();
		Words {
			map: s("Map"),
			missions: s("Missions"),
			planet: s("Planet"),
			no_map: s("No Map Available"),
			view_missions: s("View Missions"),
			play_movie: s("Play Movie"),
			prev_map: s("Previous Map"),
			next_map: s("Next Map"),
			track_zoom: s("Track/Zoom"),
			exit: s("Exit"),
		}
	}
}

impl Words {
	fn read(ram: &[u8], t: Option<Texts>) -> Words {
		let mut w = Words::default();
		let Some(t) = t else { return w };
		let g = |id: u32, dst: &mut String| {
			if let Some(s) = t.get(ram, id).filter(|s| !s.trim().is_empty()) {
				*dst = s;
			}
		};
		g(0xb76, &mut w.map);
		g(0xbd6, &mut w.missions);
		g(0xb44, &mut w.planet);
		g(0x1bd3, &mut w.no_map);
		g(0xb6e, &mut w.view_missions);
		g(0x1b61, &mut w.play_movie);
		g(0xb7a, &mut w.prev_map);
		g(0xb7b, &mut w.next_map);
		g(0xb7c, &mut w.track_zoom);
		g(0xb60, &mut w.exit);
		w
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
	pub kind: Kind,
	pub level: u32,
	pub planet: String,
	pub loc: String,
	pub rows: Vec<Mission>,
	pub cur: Option<usize>,
	pub desc: String,
	pub done_desc: bool,
	pub words: Words,
}

impl Area {
	/// Slim Cognito's Ship Shack (level 24): no map, no missions.
	pub fn slim(&self) -> bool {
		self.level == SLIM_LEVEL
	}
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Which page this is (None: neither).
pub fn kind_of(ram: &[u8], page_id: u32, page: u32) -> Option<Kind> {
	let parent = rd(ram, page.wrapping_add(0xe0));
	match page_id {
		MAP_ID if parent == 0 => Some(Kind::Map),
		MISSIONS_ID if parent != 0 && rd(ram, parent.wrapping_add(0xe4)) == MAP_ID => Some(Kind::Missions),
		_ => None,
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rec {
	pub name: u32,
	pub index: u32,
	pub desc: u32,
	pub status: u32,
}

fn id_ok(id: u32) -> bool {
	(ID_LO..ID_HI).contains(&id)
}

/// One mission record at `a`, if the words look like one.
pub fn rec_at(ram: &[u8], a: u32) -> Option<Rec> {
	let name = rd(ram, a) & 0xffff;
	let iw = rd(ram, a + 0x10);
	let desc = rd(ram, a + 0x14) & 0xffff;
	let status = rd(ram, a + 0x24);
	if iw & 0xffff != 0 || iw >> 16 >= 0x100 || status > 2 {
		return None;
	}
	let name = untid(name)?;
	let desc = untid(desc)?;
	(id_ok(name) && id_ok(desc)).then_some(Rec { name, index: iw >> 16, desc, status })
}

/// An all-zero record (the table has one between its groups).
pub fn zero_at(ram: &[u8], a: u32) -> bool {
	(0..10).all(|k| rd(ram, a + 4 * k) == 0)
}

/// Records from `start` forward (one zero record passed), at most MAX_RECS.
pub fn records(ram: &[u8], start: u32) -> Vec<Rec> {
	let mut out = Vec::new();
	let mut zero = false;
	let mut a = start;
	while out.len() < MAX_RECS {
		if let Some(r) = rec_at(ram, a) {
			out.push(r);
		} else if !zero && zero_at(ram, a) {
			zero = true;
		} else {
			break;
		}
		a += REC;
	}
	out
}

/// Finds the mission table: a word `index << 16` that is a record whose name passes `has`, then back to the table's first record.
/// [b102 review m2] For index 0 every zero word matches: a record needs a non-zero name word before `rec_at` is asked.
pub fn find_table(ram: &[u8], index: u32, has: &dyn Fn(u32) -> bool) -> Option<u32> {
	let want = index << 16;
	let mut a = SCAN_LO;
	while a < SCAN_HI.min(ram.len() as u32) {
		if rd(ram, a) == want && a >= 0x10 && (want != 0 || rd(ram, a - 0x10) & 0xffff != 0) {
			let r = a - 0x10;
			if rec_at(ram, r).is_some_and(|x| has(x.name)) {
				return Some(walk_back(ram, r));
			}
		}
		a += 4;
	}
	None
}

fn walk_back(ram: &[u8], mut first: u32) -> u32 {
	let mut zero = false;
	for _ in 0..MAX_RECS {
		let p = first.wrapping_sub(REC);
		if rec_at(ram, p).is_some() {
			first = p;
		} else if !zero && zero_at(ram, p) {
			zero = true;
			first = p;
		} else {
			break;
		}
	}
	first
}

/// The listed (status != 0) missions of a table and the cursor's position among them.
pub fn listed(ram: &[u8], start: u32, cursor: u32, name: &dyn Fn(u32) -> Option<String>) -> (Vec<Mission>, Option<usize>, Vec<Rec>) {
	let mut rows = Vec::new();
	let mut recs = Vec::new();
	let mut cur = None;
	for r in records(ram, start).into_iter().filter(|r| r.status != 0) {
		if r.index == cursor {
			cur = Some(rows.len());
		}
		rows.push(Mission { name: name(r.name).unwrap_or_default(), done: r.status == 2 });
		recs.push(r);
	}
	(rows, cur, recs)
}

#[derive(Default)]
struct Game {
	texts: Option<Texts>,
	retry: u32,
	table: Option<u32>,
	table_retry: u32,
	/// Scans that found no table since the page opened (`scan`: at most MAX_MISSES).
	table_misses: u32,
	/// [b104 FR RV5-B2] Keyed by the level and the text table they were read from (a Language change finds another table).
	words: Option<((u32, Option<Texts>), Words)>,
}

/// [b102 review m2] Table scans that may find nothing per page opening: a table that is never found (a name outside the found text
/// table, a USA id outside every `modern_text_ids` run) no longer rescans 0x100000..0x600000 every 60 fields while the page is up.
const MAX_MISSES: u32 = 3;
const MISS_WAIT: u32 = 60;

/// Looks for the mission table with `find` unless one is known, the last miss is under MISS_WAIT fields old or MAX_MISSES scans
/// found nothing since the page opened.
fn scan(g: &mut Game, find: impl FnOnce() -> Option<u32>) {
	if g.table.is_some() || g.table_misses >= MAX_MISSES {
		return;
	}
	if g.table_retry > 0 {
		g.table_retry -= 1;
		return;
	}
	g.table = find();
	if g.table.is_none() {
		g.table_retry = MISS_WAIT;
		g.table_misses += 1;
	}
}

/// No page this field: the next opening finds its table afresh.
fn closed(g: &mut Game) {
	(g.table, g.table_retry, g.table_misses) = (None, 0, 0);
}

static GAME: Mutex<Option<Game>> = Mutex::new(None);
static AREA: Mutex<Option<Area>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn set_ready(ok: bool) {
	READY.store(ok, Ordering::Relaxed);
}

/// The page of this field (None: not showing).
pub fn area() -> Option<Area> {
	lock(&AREA).clone()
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

/// Reads one page with the game's text table (PAL ids) and the table finder state in `g`. Pure over `ram` apart from `g`.
/// [b102 review n2] The text table is looked up only once the mode word and the page say a Map / Missions page is up.
fn read_page(ram: &[u8], g: &mut Game) -> Option<Area> {
	let level = rd(ram, crate::disc_usa::va(LEVEL));
	let mode = rd(ram, crate::disc_usa::va(if level == 1 { crate::modern_map::MODE_L1 } else { crate::modern_map::MODE }));
	if mode != crate::modern_map::MAP_MODE {
		return None;
	}
	let s = crate::modern_open::snap_now(ram)?;
	let kind = kind_of(ram, s.page_id, s.page)?;
	let t = texts(ram, g);
	let name = |id: u32| t.and_then(|t| t.get(ram, id)).filter(|x| !x.is_empty());
	let (en_planet, en_loc) = crate::modern_map::english(level).unzip();
	let planet = crate::modern_screen::site_id(level).and_then(name).or_else(|| en_planet.map(str::to_string)).unwrap_or_else(|| format!("Planet {level}"));
	let loc = (level <= 24).then(|| name(0xb2b + level)).flatten().or_else(|| en_loc.map(str::to_string)).unwrap_or_default();
	if g.words.as_ref().map(|w| w.0) != Some((level, t)) {
		g.words = Some(((level, t), Words::read(ram, t)));
	}
	let words = g.words.as_ref().map(|w| w.1.clone()).unwrap_or_default();
	let mut a = Area { kind, level, planet, loc, rows: Vec::new(), cur: None, desc: String::new(), done_desc: false, words };
	if kind == Kind::Missions && !a.slim() {
		read_missions(ram, g, t, s.page, &mut a);
	}
	Some(a)
}

fn read_missions(ram: &[u8], g: &mut Game, t: Option<Texts>, page: u32, a: &mut Area) {
	let cursor = rd(ram, page.wrapping_add(CUR_OFF));
	if cursor == NO_MISSION {
		return;
	}
	let name = |id: u32| t.and_then(|t| t.get(ram, id)).filter(|x| !x.is_empty());
	let has = |id: u32| name(id).is_some();
	// Keep the cached table only while it still holds a record with the cursor's index.
	if let Some(at) = g.table {
		if !records(ram, at).iter().any(|r| r.index == cursor) {
			g.table = None;
		}
	}
	scan(g, || find_table(ram, cursor, &has));
	let Some(at) = g.table else {
		a.desc = untid(rd(ram, page.wrapping_add(SHOWN_DESC_OFF)) & 0xffff).and_then(|d| t.and_then(|t| t.get_n(ram, d, 400))).unwrap_or_default();
		return;
	};
	let (rows, cur, recs) = listed(ram, at, cursor, &name);
	a.rows = rows;
	a.cur = cur;
	if let Some(r) = cur.and_then(|c| recs.get(c)) {
		if r.status == 2 {
			a.done_desc = true;
			a.desc = t.and_then(|t| t.get_n(ram, DONE_TEXT, 400)).unwrap_or_else(|| "Mission Completed.".to_string());
		} else {
			a.desc = t.and_then(|t| t.get_n(ram, r.desc, 400)).unwrap_or_default();
		}
	}
}

/// Game thread, once per field: reads the page (display only; the pad is returned unchanged, bit for bit).
pub fn filter(ram: &[u8], b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	let on = READY.load(Ordering::Relaxed) && crate::modern_open::modern() && rac_engine::ui::skin::v2() && !rac_engine::ui::is_open();
	let area = if on { read_page(ram, g) } else { None };
	if area.is_none() {
		closed(g);
	}
	*lock(&AREA) = area;
	(b, s)
}

#[cfg(test)]
#[path = "modern_area_tests.rs"]
mod tests;
