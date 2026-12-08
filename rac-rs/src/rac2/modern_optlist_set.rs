//! [b74 O2] The in-place rows of R&C2's modern Options list (pause and title, both discs; `modern_optlist::set`; replaces build 73's
//! `modern_optlist_subs.rs`, the USA Subtitles row, with one mechanism for every such row). Retail's Options rows open a sub page in
//! the old PS2 look whose only job is a game byte (two at most), a list of languages, or a setting with no PC meaning. With Modern menus
//! these rows show their value in the list and Cross / a click changes it in place: the sub page never opens (the Cross is kept from
//! the game while held, also one held INTO the row at the end of a walk or a key step: REVIEW_A m2). Pages with two settings give a
//! host row for the second one (`Pc::Toggle`, right after the retail row; retail's cursor stays on its row meanwhile). Settings with no
//! PC meaning open the PC Display tab instead. Classic menu style: retail's pages (`modern_optlist::read` reads nothing there).
//!
//! Facts [C] (boot ELF rac2/decomp/out/SCES_516.07.c; rac2/notes_menus.md "OPTIONS SUB PAGES"; b74/handoff_O.md table): every page
//! changes its byte with `byte = byte == 0` on Cross (new press 0x40) and plays FUN_002e6c28(4,0,0).
//! - title Vibration 0xbab (page 28, FUN_0033fb00): byte 0x1a7c3a. Title 16:9 0x10fc (FUN_0033e160): byte 0x1a7c39 (`addrs::WIDE`)
//!   + the projection FUN_0027af28 (DAT_001b90f4 = DAT_001b90f0 * 0.756 PAL / 0.775, * 0.75 when wide; title image words).
//! - pause Controls 0xb72 (page 22, FUN_0033f738): row 0 Vibration 0x1a7c3a, row 1 "Quick Select Pause" 0x10fb byte 0x1a7c3b.
//! - pause Help Desk 0xba4 (page 19, FUN_0033e9e8 / draw FUN_0033eaf0): row 0 "Text" 0xbf0 byte 0x1a7c1d, row 1 "Voice" 0xbef byte
//!   0x1a7c1c (page "HelpDesk: Text: on / Voice: on", b74/o/hd73.jpg on build 73); Up / Down pick the row, Cross flips only its
//!   byte and plays the sound, nothing else (no help voice stopped) [C b75 O: the page code read].
//! - title Language 0xbb1 (PAL only; page 48 list FUN_00340348, dispatcher FUN_002d6730 case 9): byte 0x1a7c3c = the row's code,
//!   rows English 0xbb2 = 0, French 0xbb3 = 2, German 0xbb5 = 3, Spanish 0xbb4 = 4, Italian 0xbb6 = 5 (in this order).
//! - title Adjust screen 0x1b73 (PAL; FUN_0033ddc0 = the PS2 display offset 0x1a6668 / 0x1a666a) and USA Progressive Scan 0x10fd (the
//!   PS2 video mode): no setting a PC picture uses -> the PC Display tab.
//! - USA Subtitles 0xbaa (b73 S): byte `addrs::SUBS_ON` (subs_sync.rs turns the PC key `subtitles` after it).
//! - USA: the same Options block at PAL - 0x80 (`disc_usa::va`, boot data; checked in the tests).
//! The byte is written through `modern_jump::queue` (before the next field; a pc_rec session records it, a replay brings it): PAL RAM
//! changes only when such a row is pressed; the acts of one field are folded per word (`Writes`, REVIEW_A O-m1). Not done: retail's
//! toggle sound. 16:9 [b75 O, C RAM, rac2/notes_menus.md "OPTIONS SUB PAGES"]: retail's page also calls FUN_0027af28 at once; the
//! port writes the byte only. A level computes its own projection (level image 0x1bd3b0 / 0x1bd3b4) from the byte (Aranos after a
//! New Game: x 0.756 x 0.75 with the byte 1, x 0.756 after an in-place flip to 0), so nothing is owed in a level; the title image's
//! words (0x1b90f0 / 0x1b90f4) keep the old aspect until their next caller; [I] the title draws nothing with them (retail's title is
//! black behind its menu, host/screens.rs b55 N4).
use super::{Pc, Req, Row};
use crate::modern_rows::{OFF, ON};
use crate::modern_screen::{Kind, Texts};

/// What Cross does on a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
	/// A game byte (PAL address): `byte = byte == 0`, as retail's pages.
	Byte(u32),
	/// The title's language byte `addrs::LANG`: the next language of the retail list.
	Lang,
	/// No setting a PC picture uses: open this PC row's tab.
	Door(Pc),
}

/// One in-place setting; `label` names it when it is not the retail row's own text (a page with two settings), `with_row` = the label
/// follows the retail row's text ("HelpDesk: Voice").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
	pub how: How,
	pub label: Option<u32>,
	pub with_row: bool,
}

pub const VIBRATION: u32 = 0x1a7c3a;
pub const QS_PAUSE: u32 = 0x1a7c3b;
pub const HELP_TEXT: u32 = 0x1a7c1d;
pub const HELP_VOICE: u32 = 0x1a7c1c;
/// Retail row texts (PAL ids; `untid` gives them on USA).
pub const ID_VIBRATION: u32 = 0xbab;
pub const ID_WIDE: u32 = 0x10fc;
pub const ID_LANGUAGE: u32 = 0xbb1;
pub const ID_ADJUST: u32 = 0x1b73;
pub const ID_PROGRESSIVE: u32 = 0x10fd;
pub const ID_CONTROLS: u32 = 0xb72;
pub const ID_HELP_DESK: u32 = 0xba4;
pub const ID_SUBTITLES: u32 = 0xbaa;
pub const ID_QS_PAUSE: u32 = 0x10fb;
pub const ID_TEXT: u32 = 0xbf0;
pub const ID_VOICE: u32 = 0xbef;
/// The language list: (code, text id) in retail's order.
pub const LANGS: [(u8, u32); 5] = [(0, 0xbb2), (2, 0xbb3), (3, 0xbb5), (4, 0xbb4), (5, 0xbb6)];

const fn one(how: How) -> Set {
	Set { how, label: None, with_row: false }
}
const fn named(a: u32, label: u32, with_row: bool) -> Set {
	Set { how: How::Byte(a), label: Some(label), with_row }
}

static S_VIB: [Set; 1] = [one(How::Byte(VIBRATION))];
static S_WIDE: [Set; 1] = [one(How::Byte(crate::addrs::WIDE))];
static S_LANG: [Set; 1] = [one(How::Lang)];
static S_DOOR: [Set; 1] = [one(How::Door(Pc::Display))];
static S_SUBS: [Set; 1] = [one(How::Byte(crate::addrs::SUBS_ON))];
static S_CONTROLS: [Set; 2] = [named(VIBRATION, ID_VIBRATION, false), named(QS_PAUSE, ID_QS_PAUSE, false)];
static S_HELP: [Set; 2] = [named(HELP_TEXT, ID_TEXT, true), named(HELP_VOICE, ID_VOICE, true)];

/// The settings of retail row `id` in list `kind` on the disc that runs (`usa`); empty = retail's own row (its own page). Pure.
pub fn sets(id: u32, kind: Kind, usa: bool) -> &'static [Set] {
	match (id, kind) {
		(ID_VIBRATION, _) => &S_VIB,
		(ID_WIDE, _) => &S_WIDE,
		(ID_LANGUAGE, Kind::Title) if !usa => &S_LANG,
		(ID_ADJUST | ID_PROGRESSIVE, _) => &S_DOOR,
		(ID_SUBTITLES, _) if usa => &S_SUBS, // [b73 S] PAL v1.00 lists no Subtitles row [C notes_menus item 5]
		_ => pages(id, kind),
	}
}

/// The two-setting pages (the same on both discs).
fn pages(id: u32, kind: Kind) -> &'static [Set] {
	match (id, kind) {
		(ID_CONTROLS, Kind::Pause) => &S_CONTROLS,
		(ID_HELP_DESK, Kind::Pause) => &S_HELP,
		_ => &[],
	}
}

/// The host rows that follow retail row `id` (its page's further settings). Pure.
pub fn extra(id: u32, kind: Kind) -> impl Iterator<Item = Pc> {
	pages(id, kind).iter().skip(1).filter_map(|s| match s.how {
		How::Byte(a) => Some(Pc::Toggle(a, s.label.unwrap_or(0))),
		_ => None,
	})
}

/// A row's value as the list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Val {
	None,
	OnOff(bool),
	Text(String),
}

impl Val {
	/// The words (`lang` = the PC words' language).
	pub fn words(&self, lang: usize) -> String {
		match self {
			Val::None => String::new(),
			Val::OnOff(on) => crate::modern_pages::word(if *on { &ON } else { &OFF }, lang).to_string(),
			Val::Text(s) => s.clone(),
		}
	}
}

/// An in-place row of this field: the row, what Cross does, its label (None: the row's own words) and value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
	pub row: Row,
	pub how: How,
	pub label: Option<String>,
	pub val: Val,
}

/// The game byte at PAL address `pal` on the disc that runs.
fn byte(ram: &[u8], pal: u32) -> u8 {
	let a = (crate::disc_usa::va(pal) & 0x1ff_ffff) as usize;
	ram.get(a).copied().unwrap_or(0)
}

/// The text id of language code `code` (None: no row of the list).
pub fn lang_text(code: u8) -> Option<u32> {
	LANGS.iter().find(|l| l.0 == code).map(|l| l.1)
}

/// The language after `code` in retail's list (wraps; an unknown code goes to the first). Pure.
pub fn next_lang(code: u8) -> u8 {
	LANGS.iter().position(|l| l.0 == code).map_or(LANGS[0].0, |i| LANGS[(i + 1) % LANGS.len()].0)
}

/// The aligned word `w` (at `a & !3`) with the byte at `a` set to `v`. Pure.
pub fn with_byte(w: u32, a: u32, v: u8) -> u32 {
	let sh = (a & 3) * 8;
	(w & !(0xff << sh)) | ((v as u32) << sh)
}

/// The value of setting `how` now.
fn value(ram: &[u8], t: &Texts, how: How) -> Val {
	match how {
		How::Byte(a) => Val::OnOff(byte(ram, a) != 0),
		How::Lang => Val::Text(lang_text(byte(ram, crate::addrs::LANG)).and_then(|id| t.get(ram, id)).unwrap_or_default()),
		How::Door(_) => Val::None,
	}
}

/// The in-place rows of the list `ids` (retail's texts `retail`) this field. Game thread, from `modern_optlist::read`.
pub fn shown(ram: &[u8], t: &Texts, ids: &[u32], retail: &[String], kind: Kind, usa: bool) -> Vec<Shown> {
	let mut v = Vec::new();
	for (k, &id) in ids.iter().enumerate() {
		for (i, s) in sets(id, kind, usa).iter().enumerate() {
			let row = match (i, s.how) {
				(0, _) => Row::Retail(k),
				(_, How::Byte(a)) => Row::Pc(Pc::Toggle(a, s.label.unwrap_or(0))),
				_ => continue,
			};
			let own = retail.get(k).cloned().unwrap_or_default();
			let label = s.label.map(|l| {
				let w = t.get(ram, l).filter(|x| !x.is_empty()).unwrap_or_default();
				if s.with_row { format!("{own}: {w}") } else if w.is_empty() { own.clone() } else { w }
			});
			v.push(Shown { row, how: s.how, label, val: value(ram, t, s.how) });
		}
	}
	v
}

/// The retail rows of `sets` that act in place (Cross is the host's there).
pub fn retail_rows(sets: &[Shown]) -> Vec<Row> {
	sets.iter().filter(|s| matches!(s.row, Row::Retail(_))).map(|s| s.row).collect()
}

/// A click on an in-place retail row (`ins`): the walk goes there without the Cross (the act is the host's); Some(row) = act on it.
/// Other requests unchanged. Pure.
pub fn click(r: Req, rows: &[Row], ins: &[Row], ask: bool) -> (Req, Option<Row>) {
	match r {
		Req::Row(m, true) if !ask && rows.get(m).is_some_and(|x| ins.contains(x)) => (Req::Row(m, false), Some(rows[m])),
		_ => (r, None),
	}
}

/// [b75 O] One field's in-place writes, folded per aligned word: (word address on the disc that runs, value). REVIEW_A O-m1: each
/// act queued its whole word from the same pre-field read, so two acts on bytes of one word in one field (0x1a7c38: 16:9 /
/// Vibration / Quick Select Pause; 0x1a7c1c: Help Desk Voice / Text, USA Subtitles) put the earlier byte back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Writes(pub Vec<(u32, u32)>);

impl Writes {
	/// The word at `wa` (aligned) as RAM plus this field's writes leave it.
	fn word(&self, ram: &[u8], wa: u32) -> u32 {
		self.0.iter().find(|w| w.0 == wa).map_or_else(|| super::rd(ram, wa), |w| w.1)
	}

	/// The byte at `a` (the disc's address) as RAM plus this field's writes leave it.
	pub fn byte(&self, ram: &[u8], a: u32) -> u8 {
		(self.word(ram, a & !3) >> ((a & 3) * 8)) as u8
	}

	/// Byte `a` becomes `v` (folded into its word's write).
	pub fn set(&mut self, ram: &[u8], a: u32, v: u8) {
		let wa = a & !3;
		let w = with_byte(self.word(ram, wa), a, v);
		match self.0.iter_mut().find(|x| x.0 == wa) {
			Some(x) => x.1 = w,
			None => self.0.push((wa, w)),
		}
	}

	/// Game thread: the writes go to `modern_jump::queue` (made before the next field; a pc_rec session records them, a replay
	/// brings them).
	pub fn queue(self) {
		for (a, v) in self.0 {
			crate::modern_jump::queue(a, v);
		}
	}
}

/// Game thread: act on in-place row `row` of `sets` (shown at once; the byte goes into `w`, `Writes::queue` sends it). Some(pc) =
/// open that PC row's tab. Pure apart from the log line and the Subtitles note (`subs_sync::note_list`).
pub fn act(ram: &[u8], sets: &mut [Shown], row: Row, w: &mut Writes) -> Option<Pc> {
	let s = sets.iter_mut().find(|s| s.row == row)?;
	let pal = match s.how {
		How::Door(p) => return Some(p),
		How::Byte(a) => a,
		How::Lang => crate::addrs::LANG,
	};
	let a = crate::disc_usa::va(pal);
	let old = w.byte(ram, a);
	let v = if s.how == How::Lang { next_lang(old) } else { (old == 0) as u8 };
	w.set(ram, a, v);
	if a == crate::disc_usa::va(crate::addrs::SUBS_ON) {
		crate::subs_sync::note_list(v); // [b75 O] item 8: the row's own write is no "game changed the byte" line
	}
	eprintln!("rac2: Options list: {:?} {} byte 0x{a:x} {old} -> {v}", s.row, s.label.as_deref().unwrap_or(""));
	if let Val::OnOff(on) = &mut s.val {
		*on = v != 0;
	}
	None
}

#[cfg(test)]
#[path = "modern_optlist_set_tests.rs"]
mod tests;
