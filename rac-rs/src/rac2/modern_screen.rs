//! [PC] R&C2's modern PAUSE and TITLE screens, GAME-THREAD side (lane scr, R&C1's `modern_menu/pause.rs` + `title.rs` + `title_quit.rs`
//! twins): which retail screen is up (`read`), the facts the page shows (the game's own texts, cursor, bolts, planet), and the pad
//! the game gets while the modern page is drawn (`filter`). The page itself is drawn by `host/screens.rs` (window thread) from
//! `modern_pages.rs` (pure builders). The retail menu keeps running underneath: choosing a row sends the game D-pad / Cross pulses
//! (`Drive`), so retail's code does the work; nothing is written to game RAM. Classic menu style, refused UI pipes or no world drawn
//! behind the pause: `filter` returns the pad bit for bit and nothing is drawn.
//!
//! Facts [C] (rac2/notes_modern_screens.md 2nd pass, RAM of runs\screens\ta + fg1 0262 / 0110, checked 2026-11-11):
//! - the menu globals block G (`modern_open::find`; G = 0x1f2840 at the title, per level in game): G+0x14 = the current page record,
//!   record +0xe4 page id (2 = the root of both the pause and the title menu), +0xe0 parent (0 for both roots).
//! - the menu manager word 0x1a90cc: 0x1fb8000 in game, 0 at the title. Pause root cursor = [0x1a90cc] + 0x39160 + 0x4ac (0..6:
//!   Weapons Gadgets Quick Select Items Help Options Special, wraps); title cursor 0x1ff6ae8 (0 New Game, 1 Load, 2 Options, wraps).
//! - G+0 at the title: 2 during the logos, 4 once the menu panels show [I: meaning; values C].
//! - Up 0x1000 / Down 0x4000 on the new-press word move both cursors; Cross 0x40 picks; Triangle 0x10 backs out of the pause, Start
//!   0x800 closes it (handler 0x38a540).
//! - Texts: the game's text records (16 bytes: +0 string pointer, +4 id) sit in one table that moves per level; found by the pair of
//!   records 0xb62 "Weapons" / 0xb63 next to each other (`Texts`). Planet names 0xb45 + level for levels 0..=23 [C names, order I],
//!   0x1b23 Wupash Nebula (25), 0x1b22 Jamming Array (26).
use crate::modern_open;
pub use text_ids::{tid, untid};
use rac_engine::input::binds::{BIT, CIRCLE, CROSS, DPAD, L1, R1, TRIANGLE};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};
use std::sync::Mutex;

pub const UP: u16 = BIT[DPAD];
pub const DOWN: u16 = BIT[DPAD + 1];
pub const LEFT: u16 = BIT[DPAD + 2];
pub const RIGHT: u16 = BIT[DPAD + 3];
pub const START: u16 = 0x800;
/// Menu manager word and the pause cursor's offset in its object [C].
pub const MANAGER: u32 = 0x1a90cc;
pub const PAUSE_CURSOR_OFF: u32 = 0x39160 + 0x4ac;
/// [b71 M] The lowest PAL offset in the menu manager's object proven to sit 0xb0 lower on USA (the weapons cursor).
pub const MGR_MOVED_FROM: u32 = 0x39b90;

/// [b71 M] An offset in the menu manager's object (PAL) on the disc that runs. On USA the object is 0xb0 shorter from the weapons
/// cursor up: every `lui rX,3; ori/addiu` offset the code forms from 0x39ba0 to 0x3fbd0 (52 offsets) is 0xb0 lower, 0x38000 /
/// 0x39160 / 0x39620 are the same [C b71/m/offs.py on both pause dumps], and the pause pages' cursors read as on PAL at -0xb0
/// (weapons 0x39b90, gadgets 0x3a098, items 0x3a558, Quick Select 0x3ad3c / 0x3ad80, list 0x3c210, help 0x3c3c8, sound 0x3db28) while
/// the root cursor 0x3960c is unmoved [C RAM b71/m/mgrcmp.py, fields 3100..3600]. PAL: `pal` unchanged.
#[inline]
pub fn mgr_off(pal: u32) -> u32 {
	if crate::disc_usa::ntsc_line() && pal >= MGR_MOVED_FROM { pal - 0xb0 } else { pal } // [J2T] JP = USA's object
}

/// [b71 M] A word that should hold a menu manager pointer: on USA a value that is no RAM pointer counts as 0 (at the title USA's
/// [0x1a9054] holds the boot string "...IOPRP255.IMG" where PAL's [0x1a90cc] is 0 [C RAM tdump 520 / 600 / 760]). PAL: `m` unchanged.
/// [b71 M3] (corrected 2026-11-28: was a test of `m & 0x1ff_ffff` only) The word there is "PR55" = 0x35353250 at fields 520..960
/// of the boot title [C RAM b70\c\tdump_usa, b71\m\d_ng_usa, `b71\m\m3_words.py`]: masked to 25 bits it is 0x1353250, a "pointer",
/// so `gate` called the USA title a Pause and the card box's title test failed (the classic root and boxes of build 71's find-out
/// f71). A pointer is now word aligned, below 32 MB after its segment bits, with a segment the EE uses (kuseg 0, uncached 2 / 3,
/// kseg0 8, kseg1 0xa).
#[inline]
pub fn mgr_word(m: u32) -> u32 {
	if crate::disc_usa::ntsc_line() && !is_ram_ptr(m) { 0 } else { m } // [J2T] JP: "m0:\\" (0x5c3a306d) at the title
}

/// [b71 M3] Pure: `m` is a pointer into the EE's 32 MB of RAM above the kernel (see `mgr_word`).
pub fn is_ram_ptr(m: u32) -> bool {
	m & 3 == 0 && matches!(m >> 28, 0 | 2 | 3 | 8 | 0xa) && (0x10_0000..0x200_0000).contains(&(m & 0x0fff_ffff))
}

/// [b71 M] The menu manager word [`MANAGER`] on the disc that runs (`mgr_word`).
pub fn manager_word(ram: &[u8]) -> u32 {
	mgr_word(rd(ram, crate::disc_usa::va(MANAGER)))
}
pub const TITLE_CURSOR: u32 = 0x1ff6ae8;
/// The title's state word (= G at the title): 4 once the panels show.
pub const TITLE_STATE: u32 = 0x1f2840;
/// [hf011 2] The boot ELF's main-loop mode word (DAT_001a8c60 [C SCES_516.07.c main loop]: 3 = the title menu runs, 4 = a title
/// dialog, 6 = the flight into the game); a level's own program keeps other data at this address.
pub const TITLE_MODE: u32 = 0x1a8c60;
pub const BOLTS: u32 = 0x1a7a80;
pub const LEVEL: u32 = 0x1a7a78;
/// The language word (0 English, 2 French, 3 German, 4 Spanish, 5 Italian) [C rac2/notes_gamefacts.md].
pub const LANG_WORD: u32 = 0x1a7c3c;
/// The pause root's rows (text ids) and the title root's.
pub const PAUSE_IDS: [u32; 7] = [0xb62, 0xb63, 0xb64, 0xb65, 0xb66, 0xb67, 0xbc4];
pub const TITLE_IDS: [u32; 3] = [0xbb0, 0xba6, 0xba3];
/// The title's virtual fourth entry, Quit to Desktop (host-owned, R&C1 `title_quit::ROW`).
pub const QUIT_ROW: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
	#[default]
	Pause,
	Title,
}

/// What the modern page shows this field.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Facts {
	pub kind: Kind,
	/// The game's cursor row.
	pub cur: usize,
	/// The root's row words, the game's own texts.
	pub rows: Vec<String>,
	pub site: String,
	pub bolts: i32,
}

/// The menu manager of this field for the pause pages: [0x1a90cc] (`MANAGER`), or where that word is 0 outside the title, the
/// word the level's own code names (`Snap::manager`). Levels 1 and 25 keep it 0x40 higher, at 0x1a910c [C: RAM of fg1 0025 with the
/// pause up on level 1, 2026-11-12: [0x1a90cc] = 0, [0x1a910c] = 0x1fb8000, cursor offsets as on the other levels]; with the
/// constant alone every modern pause page stayed classic there (user report, Oozla). At the title [0x1a90cc] is 0 and the code's
/// word is not (the title's own manager, 0x1fb8000 at 0x1a8dac [C fg1 0000]), also during the logos: the title's G (= 0x1f2840, no
/// level's G is there [C fg1 levels 1-12, 22, 24-26]) and the title state word keep it out, so `gate` still sees the title.
pub fn manager(ram: &[u8], s: &modern_open::Snap) -> u32 {
	let m = manager_word(ram);
	if m != 0 || s.g == title_state_addr(ram) || rd(ram, title_state_addr(ram)) == 4 {
		m
	} else {
		s.manager
	}
}

/// [hf011 2] The title state word for `gate`, 0 while the title's main loop runs neither its menu nor a dialog. After New Game on a
/// card without save data, "No" and "Continue anyway? Yes", retail starts the intro flight with the state word still 4 and the root
/// still the current page (mode word 6; the Save page's two exits set the state word to 1) [C RAM dumps hf1/fo2/dumps_no 830..1300,
/// dumps_yes 1000..1450]: the modern root stayed drawn over the first ~8 s of the intro.
pub fn title_state(ram: &[u8]) -> u32 {
	title_state_of(rd(ram, title_state_addr(ram)), rd(ram, crate::front_copy::addr(crate::disc_usa::va(TITLE_MODE), ram))) // [b58 Q] the copy after Quit Game keeps it 0x10 higher
}

/// Pure half of `title_state`.
pub fn title_state_of(state: u32, mode: u32) -> u32 {
	if state == 4 && !matches!(mode, 3 | 4) {
		0
	} else {
		state
	}
}

/// Which root is up: page id / parent of the current record, the manager word, the title state word. Pure.
pub fn gate(page_id: u32, parent: u32, manager: u32, title_state: u32) -> Option<Kind> {
	if page_id != 2 || parent != 0 {
		return None;
	}
	if manager != 0 {
		return Some(Kind::Pause);
	}
	(title_state == 4).then_some(Kind::Title)
}

// Level 6 PAL 386f78 also dispatches a five-planet chooser (mode 8) with
// id 2 and no parent. Its sibling has only Oozla. Both have a ring of
// type-84 widgets with a type-3 planet label. Init can disable it (type
// zero). Both stay out of pause even then. modern_alternate reads the ring.
pub(crate) fn planet_chooser(ram: &[u8], page: u32) -> bool {
	if !is_ram_ptr(page) || rd(ram, page + 0xe4) != 2 || rd(ram, page + 0xe0) != 0 { return false }
	let first = rd(ram, page + 0xec);
	if !is_ram_ptr(first) || rd(ram, first + 0x30) != 0x84 { return false }
	let label = rd(ram, first + 0x34);
	let row = rd(ram, label);
	is_ram_ptr(label) && matches!(row >> 16, 0 | 3) && row & 0xffff == tid(0xb46)
}

/// [PC] Whether the pause root is the current page in `ram` (read only; either menu style). The game shows it from the field it
/// re-points its camera at [C: fg1 0357 RAM dumps, Esc at 300: page 2 / parent 0 from field 302 to 330, the camera's re-point at
/// 302, the GS's frozen run from 304]: host/freeze.rs holds the world from that field on.
pub fn pause_up(ram: &[u8]) -> bool {
	modern_open::snap_now(ram).is_some_and(|s| !planet_chooser(ram, s.page) && matches!(gate(s.page_id, rd(ram, s.page + 0xe0), manager(ram, &s), rd(ram, title_state_addr(ram))), Some(Kind::Pause)))
}

/// [b71 C] Where the title state word / the title's G is in `ram`: the USA copy of the front end after Quit Game moves it by -0x4000
/// (0x1f27c0 -> 0x1ee7c0 [C b71\h dumps, front_copy RUNS_USA]); the PAL copy leaves it in place.
pub fn title_state_addr(ram: &[u8]) -> u32 {
	crate::front_copy::addr(crate::disc_usa::va(TITLE_STATE), ram)
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A game string as the PC font shows it (`rac_formats::font_bytes`; control bytes and button glyphs dropped), trimmed.
/// [J2T] JP: the kana sheet's bytes through `modern_text_jp::decode` (Japanese text, pad pictures as inline chips).
pub fn decode(bytes: &[u8]) -> String {
	if crate::disc_usa::jp() {
		return text_jp::decode(bytes);
	}
	let s: String = bytes.iter().take_while(|&&b| b != 0).filter_map(|&b| if (0x20..0x7f).contains(&b) { Some(b as char) } else { rac_formats::font_bytes::font_char(b) }).collect();
	s.trim().to_string()
}

/// The game's text table: first record and record count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texts {
	pub start: u32,
	pub n: u32,
	anchor: u32,
	/// The language byte the table was chosen for.
	lang: u8,
	/// [b103 M2] The level key when found and the hash of sampled records + strings (`modern_text_check`): `still` needs both.
	key: u32,
	print: u64,
}

fn rec_ok(ram: &[u8], a: u32) -> bool {
	let p = rd(ram, a);
	(0x10_0000..0x200_0000).contains(&p) && rd(ram, a + 4) < 0x1_0000
}

impl Texts {
	fn anchor_ok(ram: &[u8], a: u32) -> bool {
		rd(ram, a + 4) == tid(0xb62) && rd(ram, a + 20) == tid(0xb63) && rec_ok(ram, a) // [b71 M] USA 0x2be7 / 0x2be8
	}

	/// The text table column of the language word: 0 English, 1 French, 2 German, 3 Spanish, 4 Italian (0 or > 5 = English) [C: boot
	/// ELF script column rule, rac2/notes_menus.md "LANGUAGE TEXT TABLES"].
	pub fn column(lang: u8) -> usize {
		if (2..=5).contains(&lang) { lang as usize - 1 } else { 0 }
	}

	/// Scans RAM for the anchor pair and walks out to the table's ends. [b49 Z3] At the title all five languages' tables are in RAM
	/// (English, French, German, Spanish, Italian, in this order of address): the one of the language word's column is taken (the
	/// first would be English in every language). In a level RAM holds the selected language's table alone: that one.
	/// [b50 V4] The full-RAM scan runs only when needed: the anchors found last time are checked first, and a miss is remembered
	/// until the language, level or menu mode changes (`Finder`, one per thread).
	pub fn find(ram: &[u8]) -> Option<Texts> {
		FINDER.with(|f| f.borrow_mut().find(ram))
	}

	/// The anchors of intact tables in address order, up to `want` of them: the scan stops at the want-th. [b103 M2] A table whose
	/// strings are not intact (a dead table left over a level change) is skipped. [b103 K2] (review M1) There is no fallback to such a
	/// table any more: no intact table = no table (the pause root shows retail's classic page, as before build 103 when none was found).
	fn scan(ram: &[u8], want: usize) -> Vec<u32> {
		let top = (ram.len() as u32).min(0x200_0000).saturating_sub(32);
		let mut live = Vec::new();
		for a in (0x10_0000..top).step_by(4).filter(|&a| Texts::anchor_ok(ram, a)) {
			if Texts::around(ram, a, 0).intact(ram) {
				live.push(a);
				if live.len() >= want {
					break;
				}
			}
		}
		live
	}

	/// The table around `anchor`, for the language `lang`.
	fn around(ram: &[u8], anchor: u32, lang: u8) -> Texts {
		let (mut s, mut e) = (anchor, anchor);
		while s >= 16 && rec_ok(ram, s - 16) {
			s -= 16;
		}
		while rec_ok(ram, e + 16) {
			e += 16;
		}
		let n = (e - s) / 16 + 1;
		let (key, print) = (text_check::level_key_now(ram), text_check::print(ram, s, n, anchor));
		Texts { start: s, n, anchor, lang, key, print }
	}

	/// [b103 M2] Whether this table's sampled strings have the packed shape of a live table (`modern_text_check::intact`).
	fn intact(&self, ram: &[u8]) -> bool {
		text_check::intact(ram, self.start, self.n, self.anchor)
	}

	/// [b50 V4] Still the table of the current language word (a language change at the title moves the column). [b103 M2] And of
	/// the same level key, with the sampled records and strings unchanged since the find (R42 / R48: a dead table whose anchor
	/// records survived a level change while its strings were overwritten).
	pub fn still(&self, ram: &[u8]) -> bool {
		Texts::anchor_ok(ram, self.anchor)
			&& lang_of(ram) == self.lang
			&& text_check::level_key_now(ram) == self.key
			&& text_check::print(ram, self.start, self.n, self.anchor) == self.print
	}

	/// The text of `id` (None: no record).
	pub fn get(&self, ram: &[u8], id: u32) -> Option<String> {
		self.get_n(ram, id, 120)
	}

	/// `get` for long texts (descriptions): reads up to `n` bytes of the record's string.
	pub fn get_n(&self, ram: &[u8], id: u32, n: usize) -> Option<String> {
		let id = tid(id); // [b71 M] the pack names PAL ids
		let a = (0..self.n).map(|k| self.start + 16 * k).find(|&a| rd(ram, a + 4) == id)?;
		let p = (rd(ram, a) & 0x1ff_ffff) as usize;
		ram.get(p..(p + n).min(ram.len())).map(decode)
	}
}

fn lang_of(ram: &[u8]) -> u8 {
	ram.get(crate::disc_usa::va(LANG_WORD) as usize).copied().unwrap_or(0)
}

/// [b50 V4] What `Texts::find` remembers between calls (it is called by every page reader on every cache miss).
#[derive(Default)]
pub struct Finder {
	/// Anchors of the last scan, in address order; `complete` = the scan ran to the end of RAM (no more exist).
	anchors: Vec<u32>,
	complete: bool,
	/// (language, level key, title state, manager) of the last scan that found no intact table, the field of that scan and the
	/// fields it is trusted for (`wait`: [b103 K2] doubles per repeated miss of the same key, `MISS_FIELDS`..`MISS_FIELDS_MAX`).
	miss: Option<[u32; 4]>,
	miss_at: u64,
	wait: u64,
	/// Full-RAM scans made (tests).
	pub scans: u32,
}

/// [b103 M2] (R42) Fields after which a remembered miss is scanned again under the same key. A debug warp clears the old table and
/// the new level's table arrives later under the SAME key [C b103/M/dumps_w1, warp 19 -> 20: no table at fields 140..600, level
/// 20's at 800; the pause stayed classic at 1300 / 1600 on rc2_b102_1.exe while its texts were all in RAM].
pub const MISS_FIELDS: u64 = 30;
/// [b103 K2] (review M1) The longest wait between two scans of one unchanged key: each further miss doubles the wait up to this, so
/// a key with no intact table for good (a layout the rule does not judge) costs one full-RAM scan per ~4 s with a page up, not per
/// 0.5 s. A level-key / language / menu change scans at once.
pub const MISS_FIELDS_MAX: u64 = 240;

impl Finder {
	fn key(ram: &[u8]) -> [u32; 4] {
		[lang_of(ram) as u32, text_check::level_key_now(ram), rd(ram, title_state_addr(ram)), manager_word(ram)]
	}

	pub fn find(&mut self, ram: &[u8]) -> Option<Texts> {
		self.find_at(ram, ee_oracle::cold::FIELD.load(Ordering::Relaxed))
	}

	/// `find` at game field `field`.
	pub fn find_at(&mut self, ram: &[u8], field: u64) -> Option<Texts> {
		let lang = lang_of(ram);
		let col = Texts::column(lang);
		// The known place first: every anchor of the last scan must still be one, and [b103 M2] the chosen table intact.
		if !self.anchors.is_empty() && self.anchors.iter().all(|&a| Texts::anchor_ok(ram, a)) && (self.complete || self.anchors.len() > col) {
			let t = Texts::around(ram, *self.anchors.get(col).unwrap_or(&self.anchors[0]), lang);
			if t.intact(ram) {
				return Some(t);
			}
		}
		let key = Finder::key(ram);
		if self.miss == Some(key) && field.wrapping_sub(self.miss_at) < self.wait {
			return None;
		}
		self.scans += 1;
		self.anchors = Texts::scan(ram, col + 1);
		self.complete = self.anchors.len() < col + 1;
		if self.anchors.is_empty() {
			self.wait = if self.miss == Some(key) { (self.wait * 2).clamp(MISS_FIELDS, MISS_FIELDS_MAX) } else { MISS_FIELDS };
			self.miss = Some(key);
			self.miss_at = field;
			return None;
		}
		self.miss = None;
		Some(Texts::around(ram, *self.anchors.get(col).unwrap_or(&self.anchors[0]), lang))
	}
}

thread_local! {
	static FINDER: std::cell::RefCell<Finder> = std::cell::RefCell::new(Finder::default());
}

/// The planet name's text id of a level (None: no name known).
pub fn site_id(level: u32) -> Option<u32> {
	match level {
		0..=23 => Some(0xb45 + level),
		25 => Some(0x1b23),
		26 => Some(0x1b22),
		_ => None,
	}
}

#[derive(Default)]
struct Game {
	texts: Option<Texts>,
	/// Fields until the next table scan after a failed one.
	retry: u32,
	drive: Drive,
	prev: u16,
	/// The request sequence `drive` was made for.
	seq: u32,
	/// [PC] nav lane: the pad this filter returned last field (the edge rule of `filter`).
	last: u16,
	/// [b126 Q2b] The achievements list was open last field (its close hands the highlight back to the extra tab).
	list_open: bool,
}

/// The pulses that bring the game's cursor to a row (and pick it): two fields pressed, two released, so every press is a new edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drive {
	pub target: Option<usize>,
	pub confirm: bool,
	pub back: bool,
	pub phase: u8,
	held: u16,
	/// [PC] nav lane: the game's cursor word (0 = presses only): a move is one field (modern_jump.rs `list_preset`).
	pub at: u32,
	/// [PC] nav lane: a tab switch (modern_tabs.rs): write the cursor to the target and press Cross in the same field.
	pub direct: bool,
	/// [b45 P3] B21: walk presses sent for `target`; after `n + 2` the walk gives up (no Cross, the player's buttons free again).
	pub walked: u8,
}

impl Drive {
	/// One field: the menu buttons to press. `cur` = the game's row, `n` = rows (the cursor wraps).
	pub fn step(&mut self, cur: usize, n: usize) -> u16 {
		if self.phase % 4 == 0 {
			self.held = self.next(cur, n);
		}
		if self.held == 0 && self.phase % 4 == 0 {
			return 0;
		}
		let out = if self.phase % 4 < 2 { self.held } else { 0 };
		self.phase = (self.phase + 1) % 4;
		if self.phase == 0 && self.held & (BIT[CROSS] | BIT[TRIANGLE]) != 0 {
			(self.confirm, self.back, self.target) = (false, false, None);
		}
		out
	}

	fn next(&mut self, cur: usize, n: usize) -> u16 {
		if self.back {
			return BIT[TRIANGLE];
		}
		let Some(t) = self.target.filter(|&t| t < n) else { return 0 };
		if t != cur && self.at != 0 {
			if self.direct && self.confirm {
				crate::modern_jump::queue(self.at, t as u32);
				return BIT[CROSS];
			}
			if let Some((pre, p)) = crate::modern_jump::list_preset(n, cur, t) {
				if pre != cur {
					crate::modern_jump::queue(self.at, pre as u32);
				}
				return p;
			}
		}
		if t != cur {
			if self.walked as usize >= n + 2 {
				// A row retail's cursor never stops on: give the walk up without a press (sweep B21).
				(self.target, self.confirm, self.walked) = (None, false, 0);
				return 0;
			}
			self.walked = self.walked.saturating_add(1);
			let fwd = (t + n - cur) % n;
			return if fwd <= n - fwd { DOWN } else { UP };
		}
		self.walked = 0;
		if self.confirm {
			return BIT[CROSS];
		}
		self.target = None;
		0
	}

	pub fn busy(&self) -> bool {
		self.target.is_some() || self.back || self.phase != 0
	}
}

use rac_engine::ui::kit::pause_tabs::{self, Extra};
use std::sync::atomic::AtomicUsize;
static EXTRA_SEL: AtomicUsize = AtomicUsize::new(usize::MAX);

fn store_extra(t: Option<Extra>) {
	EXTRA_SEL.store(t.map_or(usize::MAX, |t| t.index(0)), Ordering::Relaxed);
}

pub fn extra_selected() -> Option<Extra> {
	Extra::at(EXTRA_SEL.load(Ordering::Relaxed), 0)
}

fn open_extra(t: Extra) {
	match t {
		Extra::Pc => modern_open::request_tab("display", false),
		Extra::Achievements => crate::ach::open(),
	}
}

/// [b59 M1] Buttons the extra tab's moves ate: kept from the game until they are released (a held arrow is no new press).
static EATEN: AtomicU16 = AtomicU16::new(0);

/// Pure: (eaten buttons still held, the pad the game gets) from the old eaten set, this field's new mask and the pad.
pub fn eat_held(eaten: u16, mask: u16, b: u16) -> (u16, u16) {
	let e = (eaten | mask) & b;
	(e, b & !e)
}

/// Interpret the game's confirm and back masks around the shared tab order.
pub fn extra_step(sel: Option<Extra>, cur: usize, rows: usize, avail: bool, new: u16) -> (Option<Extra>, bool, u16, Option<usize>) {
	let (up, down, cross) = (UP | LEFT, DOWN | RIGHT, confirm_mask());
	if sel.is_some() && new & cross != 0 {
		return (sel, true, cross, None);
	}
	if new & (BIT[CIRCLE] | BIT[TRIANGLE] | START) & !cross != 0 {
		return (None, false, 0, None);
	}
	if new & (up | down) == 0 { return (sel, false, 0, None); }
	let forward = new & up == 0;
	let (next, eat, row) = pause_tabs::walk(sel, cur, rows, avail, forward);
	(next, false, if eat { if forward { down } else { up } } else { 0 }, row)
}

/// [b85 N] L1 / R1 as Left / Right (the pause root's tab walk).
pub fn shoulders_as_dpad(b: u16) -> u16 {
	let mut o = b & !(BIT[L1] | BIT[R1]);
	if b & BIT[L1] != 0 {
		o |= LEFT;
	}
	if b & BIT[R1] != 0 {
		o |= RIGHT;
	}
	o
}

/// [b85 N] rac-rs2#22 ("B and Y act inconsistently"): retail's lists back out with Triangle only, the PC pages with Circle. With the
/// controller in use (a mouse click is the game's Circle in the keyboard table, so never with the keyboard) Circle on a modern
/// sub page is Triangle: one Back button everywhere.
pub fn circle_back(b: u16) -> u16 {
	// [J2V] JP retail confirms with Circle: a pad's Circle stays Circle (not Back) on the Japanese disc
	if b & BIT[CIRCLE] != 0 && !crate::disc_usa::jp() && !crate::pc_prompts::keyboard_in_use() {
		(b & !BIT[CIRCLE]) | BIT[TRIANGLE]
	} else {
		b
	}
}

/// [J2W] The player's confirm buttons on a modern page: Cross, and on the Japanese disc also Circle (JP retail confirms with Circle;
/// Cross keeps working there too). Triangle backs out on every disc.
pub fn confirm_mask() -> u16 {
	if crate::disc_usa::jp() {
		BIT[CROSS] | BIT[CIRCLE]
	} else {
		BIT[CROSS]
	}
}

/// The pause root's pad: Left / Right walk the rows like Up / Down (the tab bar runs across). PAL / USA: Circle is kept from the
/// game (a mouse click is the game's Circle in R&C2's keyboard table; the root ignores it [C handler 0x38a540], this keeps it so).
/// [J2V] JP: Circle reaches the game, JP retail's pause root confirms with it.
pub fn pause_pad(b: u16) -> u16 {
	// [J2V] JP retail's pause root confirms with Circle (as with Cross): keep it on the Japanese disc
	let strip = if crate::disc_usa::jp() { LEFT | RIGHT } else { LEFT | RIGHT | BIT[CIRCLE] };
	let mut o = b & !strip;
	if b & LEFT != 0 {
		o |= UP;
	}
	if b & RIGHT != 0 {
		o |= DOWN;
	}
	o
}

/// The title's Quit to Desktop entry (R&C1 `title_quit`): focus and question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quit {
	pub focus: bool,
	pub ask: bool,
}

/// What a title field's new presses `new` do to `q` with the game's cursor on `cur`; returns the pad the game gets (`b` = held) and
/// whether Yes was chosen. Down from Options focuses the entry; Up leaves it; Cross asks; Circle / Start = Yes, Triangle = No.
pub fn title_pad(q: &mut Quit, cur: usize, b: u16, new: u16) -> (u16, bool) {
	if q.ask {
		if new & BIT[CIRCLE] != 0 { // [b45 P4A] B20: Start no longer answers Yes (R&C1: Circle only)
			return (0, true);
		}
		if new & BIT[TRIANGLE] != 0 {
			q.ask = false;
		}
		return (0, false);
	}
	// [J2V] JP retail confirms with Circle: on the Japanese disc Circle asks on the entry and reaches the game at the root
	let jp = crate::disc_usa::jp();
	let ok = confirm_mask();
	if q.focus {
		if new & UP != 0 {
			q.focus = false;
		} else if new & ok != 0 {
			q.ask = true;
		}
		return (0, false);
	}
	if cur == TITLE_IDS.len() - 1 && new & DOWN != 0 {
		q.focus = true;
		return (b & !DOWN, false);
	}
	(if jp { b } else { b & !BIT[CIRCLE] }, false)
}

static GAME: Mutex<Option<Game>> = Mutex::new(None);
/// The facts of the newest field (window reads).
static FACTS: Mutex<Option<Facts>> = Mutex::new(None);
static QUIT: Mutex<Quit> = Mutex::new(Quit { focus: false, ask: false });
/// The window draws the page (UI pipes fine; for the pause also the world behind it).
static READY_PAUSE: AtomicBool = AtomicBool::new(false);
static READY_TITLE: AtomicBool = AtomicBool::new(false);
/// The window's request: row, pick, back (`request`), with a sequence number.
static REQ: Mutex<Option<(usize, bool, bool)>> = Mutex::new(None);
static SEQ: AtomicU32 = AtomicU32::new(0);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Window thread, each display frame: whether it can draw the pause page (UI pipes and the world) and the title page (UI pipes).
pub fn set_ready(pause: bool, title: bool) {
	READY_PAUSE.store(pause, Ordering::Relaxed);
	READY_TITLE.store(title, Ordering::Relaxed);
}

pub fn facts() -> Option<Facts> {
	lock(&FACTS).clone()
}

pub fn quit_state() -> Quit {
	*lock(&QUIT)
}

/// Window thread: go to `row` (and pick it); `back` = Triangle. The title's Quit row is the host's own (focus / ask, no pulse).
pub fn request(row: usize, pick: bool, back: bool) {
	let title = lock(&FACTS).as_ref().is_some_and(|f| f.kind == Kind::Title);
	if title {
		let mut q = lock(&QUIT);
		if q.ask {
			return;
		}
		q.focus = row == QUIT_ROW && !back;
		if q.focus {
			q.ask = pick;
			return;
		}
	}
	*lock(&REQ) = Some((row, pick, back));
	SEQ.fetch_add(1, Ordering::Relaxed);
}

/// Window thread: the Quit question's answer.
pub fn answer(yes: bool) {
	let mut q = lock(&QUIT);
	if !q.ask {
		return;
	}
	if yes {
		rac_engine::quit::request();
	} else {
		q.ask = false;
	}
}

/// The facts of this field, or None when no modern root is up.
fn read(ram: &[u8], g: &mut Game) -> Option<Facts> {
	let s = modern_open::snap_now(ram).filter(|s| !planet_chooser(ram, s.page));
	let mgr = s.as_ref().map_or(0, |s| manager(ram, s));
	// [PC] The page the menu is on, for the window's hold over retail's short gaps (host/screens_hold.rs); no RAM write.
	let parent = |p: u32| if p == 0 { 0 } else { rd(ram, p + 0xe4) };
	// [b45 P3] B13: with the game mode word, so the vendor / Ship Shack / Galactic Map pages are held over short gaps too.
	let mode = rd(ram, if rd(ram, crate::disc_usa::va(LEVEL)) == 1 { crate::disc_usa::va(crate::modern_vendor::MODE_L1) } else { crate::disc_usa::va(crate::modern_vendor::MODE) });
	crate::host::screens_hold::note(s.as_ref().map_or(0, |s| s.page_id), s.as_ref().map_or(0, |s| parent(rd(ram, s.page + 0xe0))), mgr != 0, mode, crate::host::screens_hold::title_live(mgr, title_state(ram), crate::modern_card_box::active())); // [b125 R62] the title flag; [b126 m1] not under a card box
	if crate::modern_card_box::active() {
		return None; // [b57 NG] a title dialog is up: its own modern box (modern_card_box.rs) or retail's picture, never a frozen root
	}
	let s = s?;
	let page = s.page;
	let kind = gate(s.page_id, rd(ram, page + 0xe0), mgr, title_state(ram))?; // [hf011 2] not over the intro flight
	let ready = match kind {
		Kind::Pause => READY_PAUSE.load(Ordering::Relaxed),
		Kind::Title => READY_TITLE.load(Ordering::Relaxed),
	};
	if !ready || !modern_open::modern() {
		return None;
	}
	let texts = texts(ram, g)?;
	let (ids, cur): (&[u32], u32) = match kind {
		Kind::Pause => (&PAUSE_IDS, rd(ram, mgr.wrapping_add(PAUSE_CURSOR_OFF))),
		Kind::Title => (&TITLE_IDS, rd(ram, crate::disc_usa::va(TITLE_CURSOR))),
	};
	let rows = ids.iter().map(|&id| texts.get(ram, id).filter(|t| !t.is_empty())).collect::<Option<Vec<_>>>()?;
	if cur as usize >= rows.len() {
		return None;
	}
	let level = rd(ram, crate::disc_usa::va(LEVEL));
	let site = site_id(level).and_then(|id| texts.get(ram, id)).unwrap_or_default();
	Some(Facts { kind, cur: cur as usize, rows, site, bolts: rd(ram, crate::disc_usa::va(BOLTS)) as i32 })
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

/// [b128 M] The buttons the game gets with no pause root read: while a menu page is up (a sub page, Quick Select after a tab switch) the
/// eaten shoulder stays eaten until released (b126; else the held R1 / L1 is a new edge on Quick Select's ring); with no page up (pause
/// closed) the game gets the raw buttons (b127 R2: a shoulder held across the close is not stripped from play).
fn no_root_buttons(raw: u16, eaten: u16, page_up: bool) -> u16 {
	if page_up { eaten } else { raw }
}

/// Game thread, once per field after the Options door (`modern_open::filter`): the buttons and sticks the game gets.
pub fn filter(ram: &[u8], b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	let raw = b; // [b127 R2] no pause root: the game gets the unstripped buttons (a shoulder held across a menu close)
	let b = crate::modern_tabs::eat(b); // [b126 Q2d] a shoulder that switched a sub page's tab, held on, is no Left / Right here
	let new = b & !g.prev;
	g.prev = b;
	// [b126 Q2b] rac-rs2#28 "backing out highlights SPECIAL": the list that closed this field leaves the extra tab selected.
	let list_now = rac_engine::achievements::is_open();
	let list_closed = std::mem::replace(&mut g.list_open, list_now) && !list_now;
	let f = if rac_engine::ui::is_open() { None } else { read(ram, g) };
	let Some(f) = f else {
		*lock(&FACTS) = None;
		*lock(&QUIT) = Quit::default();
		store_extra(None);
		EATEN.store(0, Ordering::Relaxed);
		(g.drive, g.seq, g.last) = (Drive::default(), SEQ.load(Ordering::Relaxed), b);
		let page_up = modern_open::page_id_now(ram).is_some();
		crate::modern_tabs::root_gone(page_up); // [PC] nav lane
		return (no_root_buttons(raw, b, page_up), s);
	};
	let seq = SEQ.load(Ordering::Relaxed);
	if seq != g.seq {
		g.seq = seq;
		if let Some((row, pick, back)) = lock(&REQ).take() {
			if let Some(t) = Extra::at(row, PAUSE_IDS.len()).filter(|_| f.kind == Kind::Pause && !back) {
				g.drive = Drive::default();
				store_extra(Some(t));
				if pick { open_extra(t); }
			} else {
				store_extra(None);
				g.drive = Drive { target: Some(row), confirm: pick, back, at: cursor_at(ram, f.kind), ..Drive::default() };
			}
		}
	}
	// [PC] nav lane: a tab clicked on a sub page (modern_tabs.rs): the root cursor written to it and Cross, in one field.
	if f.kind == Kind::Pause && !g.drive.busy() {
		if let Some(tab) = crate::modern_tabs::take_root() {
			if tab >= PAUSE_IDS.len() {
				crate::modern_tabs::cancel();
				if let Some(t) = Extra::at(tab, PAUSE_IDS.len()) {
					store_extra(Some(t));
					open_extra(t);
				}
			} else {
				g.drive = Drive { target: Some(tab), confirm: true, at: cursor_at(ram, f.kind), direct: true, ..Drive::default() };
			}
		}
	}
	// [b85 N] rac-rs2#22: L1 / R1 walk the pause root's tabs like Left / Right (retail's root ignores them).
	let (b, new) = if f.kind == Kind::Pause { (shoulders_as_dpad(b), shoulders_as_dpad(new)) } else { (b, new) };
	if f.kind == Kind::Pause && list_closed && rac_engine::achievements::available() {
		store_extra(Some(Extra::Achievements));
	}
	let b = if f.kind == Kind::Pause && !g.drive.busy() {
		let (sel, open, mask, goto) = extra_step(extra_selected(), f.cur, f.rows.len(), rac_engine::achievements::available(), new);
		store_extra(sel);
		if let Some(t) = sel.filter(|_| open) { open_extra(t); }
		if let Some(t) = goto.filter(|&t| t != f.cur) {
			g.drive = Drive { target: Some(t), at: cursor_at(ram, f.kind), ..Drive::default() };
		}
		let (e, out) = eat_held(EATEN.load(Ordering::Relaxed), mask, b); // [b59 M1] until released
		EATEN.store(e, Ordering::Relaxed);
		out
	} else {
		store_extra(None);
		EATEN.store(0, Ordering::Relaxed);
		b
	};
	let mut out = match f.kind {
		Kind::Pause => pause_pad(b),
		Kind::Title => {
			let mut q = lock(&QUIT);
			let (o, yes) = title_pad(&mut q, f.cur, b, new);
			if yes {
				rac_engine::quit::request();
			}
			o
		}
	};
	if g.drive.busy() {
		// [PC] nav lane: a press held last field is no new edge (a new request mid-pulse): wait one field.
		let w = if g.drive.phase == 0 && g.last & modern_open::MENU_BTNS != 0 { 0 } else { g.drive.step(f.cur, f.rows.len()) };
		out = (out & !modern_open::MENU_BTNS) | w;
	}
	g.last = out;
	*lock(&FACTS) = Some(f);
	(out, s)
}

/// [PC] nav lane: the root's cursor word for one-field moves; 0 on the title (three rows: never more than one press away).
fn cursor_at(ram: &[u8], kind: Kind) -> u32 {
	if kind == Kind::Pause {
		crate::modern_jump::at(crate::modern_jump::manager(ram), PAUSE_CURSOR_OFF)
	} else {
		0
	}
}

/// [b71 M] PAL text ids -> the disc that runs.
#[path = "modern_text_ids.rs"]
pub mod text_ids;

/// [J2T] The Japan disc's text decoding.
#[path = "modern_text_jp.rs"]
pub mod text_jp;

/// [b103 M2] Is a cached text table still the live one.
#[path = "modern_text_check.rs"]
mod text_check;

#[cfg(test)]
#[path = "modern_screen_tests.rs"]
mod tests;
