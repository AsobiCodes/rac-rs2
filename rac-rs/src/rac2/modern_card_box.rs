//! [PC] [b57 NG, ledger R10] The title's memory-card message boxes with the modern menu. Retail opens them through its generic dialog
//! (boot FUN_00286180(type, arg): [0x1bacc0] = type; type 1 = card message with its sub-state [0x1a74a0]; draw 0x286338): they are no menu
//! page (G+0x14 stays the title root), so the modern root stayed drawn and frozen: it stripped Circle (`modern_screen::title_pad`) and
//! the box was never shown [C dumps b57\ng\find*, decomp SCES_516.07.c 37875..38281]. Here the box is read from RAM, drawn as a modern
//! dialog over the title root with the game's own text, and its buttons press Circle / Cross / Triangle (the glyph byte of the label
//! text: 0x10 Cross, 0x11 Circle, 0x12 Triangle). A dialog type without a builder = the classic picture (`active`, no modern root).
//! Nothing is written to game RAM; with the classic menu style or refused UI pipes the pad passes bit for bit.
use crate::modern_load::{split_lines, text_bytes, CIRCLE_BIT, CROSS_BIT, TRIANGLE_BIT};
use crate::modern_pages::{self, Look};
use crate::modern_screen::{self as scr, Facts, Kind, Quit, Texts};
use rac_engine::ui::keycaps::{self, Cap};
use rac_engine::ui::kit::page::{Dialog, DialogButton, PageScreen};
use rac_engine::ui::prim::Symbol;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

const TYPE: u32 = 0x1bacc0;
const STATE: u32 = 0x1a74a0;
const DRAWN: u32 = 0x1bacdc;

/// What retail draws for the dialog of this field (pure, `plan`).
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
	/// No dialog, or one retail draws nothing for yet.
	Off,
	/// A dialog without a modern builder: retail's own picture.
	Classic,
	/// Text ids (joined by a blank line) and button label ids.
	Show { msgs: Vec<u32>, labels: Vec<u32> },
}

/// The words the dialog code reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct Card {
	pub ty: u32,
	pub state: u32,
	pub drawn: u32,
	pub hold: u32,
	pub a4: u32,
	pub c4: u32,
	pub d00: u32,
	pub e7c14: u32,
	pub e1a3c: u32,
	pub s8d38: u32,
	pub s8d3c: u32,
	pub f29a0: u32,
	/// [0x1bace0]: the stepper ignores Circle (state 0xd) and both answers (0x17 / 0x18) while it is not 0.
	pub e0: u32,
}

fn rd(ram: &[u8], a: u32) -> u32 {
	let a = (a & 0x1ff_fffc) as usize;
	ram.get(a..a + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

impl Card {
	pub fn read(ram: &[u8]) -> Card {
		Card { ty: rd(ram, crate::disc_usa::va(TYPE)), state: rd(ram, crate::disc_usa::va(STATE)), drawn: rd(ram, crate::disc_usa::va(DRAWN)), hold: rd(ram, crate::disc_usa::va(0x1bacfc)), a4: rd(ram, crate::disc_usa::va(0x1a74a4)), c4: rd(ram, crate::disc_usa::va(0x1bacc4)), d00: rd(ram, crate::disc_usa::va(0x1bad00)), e7c14: rd(ram, crate::disc_usa::va(0x1a7c14)), e1a3c: rd(ram, crate::disc_usa::va(0x1b1a3c)), s8d38: rd(ram, crate::front_copy::addr(crate::disc_usa::va(0x1a8d38), ram)), s8d3c: rd(ram, crate::front_copy::addr(crate::disc_usa::va(0x1a8d3c), ram)), /* [b58 Q] */ f29a0: rd(ram, crate::front_copy::addr(crate::disc_usa::va(0x1f29a0), ram)), e0: rd(ram, crate::disc_usa::va(0x1bace0)) }
	}
}

const CONTINUE: u32 = 0x1137;
const YES_X: u32 = 0x113b;
const YES_O: u32 = 0x113c;
const NO_T: u32 = 0x1138;
const BACK_T: u32 = 0xbf9;
/// [b57 M, hotfix review minor 1] Flag on a label id: the label shows its own glyph but the stepper takes Cross (state 0x13 with
/// [0x1a8d3c] set draws "(Circle) Yes" and reads only Cross, decomp SCES_516.07.c 38495..38518).
const AS_CROSS: u32 = 1 << 31;

fn show(msgs: &[u32], labels: &[u32]) -> Plan {
	Plan::Show { msgs: msgs.to_vec(), labels: labels.to_vec() }
}

/// Text and buttons of the card message (type 1) by its sub-state: retail's switch at 0x286a00..0x286f1c [C decomp].
fn card_plan(c: &Card) -> Plan {
	if c.e7c14 != 0 || (c.a4 & 0x600 != 0 && c.e1a3c != 0) {
		return show(&[0xc15], &[CONTINUE]);
	}
	let go = if c.c4 != 0 { vec![] } else { vec![CONTINUE] };
	match c.state {
		2 => show(&[0xbf6], &go),
		3 | 4 if c.s8d38 != 0 && c.f29a0 == 0 => show(&[0xbfd], &[YES_X, NO_T]),
		3 | 4 if c.s8d3c != 0 => show(&[0xbfd], &[YES_X]),
		3 | 4 => show(&[if c.f29a0 == 0 { 0xbff } else { 0xbf7 }], &[BACK_T]),
		5 => show(&[0xbf7], &[BACK_T]),
		6 => show(&[0xc05], &[YES_O, NO_T]),
		7 | 8 => show(&[0xc0f], &[]),
		10 | 11 => show(&[0xc11], &[]),
		12 if c.f29a0 != 0 => show(&[0xbf7], &[BACK_T]),
		12 | 13 => show(&[0xc01], &[YES_O, NO_T]),
		14 | 15 => show(&[0xc10], &[]),
		0x11 => show(&[0xc12], &[CONTINUE]),
		0x12 => show(&[0xc14], &[CONTINUE]),
		0x13 if c.f29a0 != 0 => show(&[0xbf7], &[BACK_T]),
		0x13 if c.s8d38 != 0 => show(&[0xbfa, 0xbfc], &[YES_X, NO_T]),
		0x13 => show(&[0xbfa, 0xbfc], &[if c.s8d3c != 0 { YES_O | AS_CROSS } else { YES_X }]),
		0x14 => show(&[0xc13], &[CONTINUE]),
		0x15 => show(&[0xc14], &[CONTINUE]),
		0x17 => show(&[0xc07], &[YES_X, NO_T]),
		0x18 => show(&[0xc03, 0xbfc], &[YES_X, NO_T]),
		_ => Plan::Off,
	}
}

/// The dialog of this field (pure). Types 4 / 5: autosave off / save failed; nothing is drawn before the dialog's counter is 1.
pub fn plan(c: &Card) -> Plan {
	if c.ty == 0 || c.drawn < 1 || c.hold != 0 {
		return Plan::Off;
	}
	match c.ty {
		1 => card_plan(c),
		4 => show(&[0xbf6], &if c.c4 != 0 { vec![] } else { vec![CONTINUE] }),
		5 => show(&[if c.d00 == 0 { 0xc14 } else { 0xc15 }], &if c.c4 != 0 { vec![] } else { vec![CONTINUE] }),
		_ => Plan::Classic,
	}
}

/// [b57 M, hotfix review minor 3] The buttons the stepper ignores in this field (0xd: Circle while [0x1bace0] != 0, Triangle while
/// [0x1bacc4] != 0; 0x17 / 0x18: every answer while [0x1bace0] != 0 [decomp 38418..38431, 38545..38563]). A press on one waits.
pub fn ignored_bits(c: &Card) -> u16 {
	if c.ty != 1 {
		return 0;
	}
	match c.state {
		0xd => (if c.e0 != 0 { CIRCLE_BIT } else { 0 }) | (if c.c4 != 0 { TRIANGLE_BIT } else { 0 }),
		0x17 | 0x18 if c.e0 != 0 => CROSS_BIT | CIRCLE_BIT | TRIANGLE_BIT,
		_ => 0,
	}
}

/// The pad bit of a label's glyph byte.
pub fn glyph_bit(g: u8) -> u16 {
	match g {
		0x10 => CROSS_BIT,
		0x11 => CIRCLE_BIT,
		0x12 => TRIANGLE_BIT,
		_ => 0,
	}
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Btn {
	pub bit: u16,
	pub text: String,
}

/// A button from its label's bytes (glyph byte, then the word).
pub fn button(bytes: &[u8]) -> Option<Btn> {
	let bit = glyph_bit(*bytes.first()?);
	// The other languages put a colon after the glyph byte (German: glyph, colon, Ja): it belongs to the glyph, not to the word.
	(bit != 0).then(|| Btn { bit, text: scr::decode(&bytes[1..]).trim_start_matches(':').trim().to_string() })
}

/// [J2T] The disc's own Yes / No words: the create box's labels YES_O (0x113c, "(Circle) Yes") and NO_T (0x1138, "(Triangle) No")
/// with the glyph byte stripped as `button` does. None when either is missing or empty.
pub fn yes_no_of(yes: &[u8], no: &[u8]) -> Option<(String, String)> {
	let (y, n) = (button(yes)?.text, button(no)?.text);
	(!y.is_empty() && !n.is_empty()).then_some((y, n))
}

/// [J2T] The disc's Yes / No words, read once on the game thread (`pre`, Japanese disc only).
static DISC_YES_NO: Mutex<Option<(String, String)>> = Mutex::new(None);

/// [J2T] The Yes / No words of a modern box the port draws itself (the Save page's overwrite box, the Quit Game box): on the
/// Japanese disc the disc's own (the create box's labels: the PC words are English there, `options::ui_lang`), else the PC words
/// in `lang`. PAL / USA: the PC words, as before.
pub fn yes_no_words(lang: usize) -> (String, String) {
	if !crate::disc_usa::jp() {
		return yes_no_for(false, None, lang); // PAL / USA: the PC words, no lock (JP4 #14)
	}
	yes_no_for(true, lock(&DISC_YES_NO).as_ref(), lang)
}

/// `yes_no_words` with the disc and the cached words given (pure).
pub fn yes_no_for(jp: bool, disc: Option<&(String, String)>, lang: usize) -> (String, String) {
	match disc {
		Some((y, n)) if jp => (y.clone(), n.clone()),
		_ => (modern_pages::word(&modern_pages::YES, lang).to_string(), modern_pages::word(&modern_pages::NO, lang).to_string()),
	}
}

/// [b129 R m2] The back-off of `note_yes_no` (pure): false = wait this field. A valid text table already known costs nothing to read, so it
/// never waits (and clears a back-off built up while the table did not exist yet: boot, logos, intro).
fn yn_wait(table_known: bool, retry: &mut u32) -> bool {
	if table_known {
		*retry = 0;
		return true;
	}
	if *retry > 0 {
		*retry -= 1;
		return false;
	}
	true
}

/// [J2T] Game thread (`pre`): on the Japanese disc read the Yes / No words once, as soon as the text table is found.
fn note_yes_no(ram: &[u8], g: &mut Game) {
	if !crate::disc_usa::jp() || lock(&DISC_YES_NO).is_some() {
		return;
	}
	// Own back-off (not `texts`'s), so a miss here never delays the first box's own find.
	let own = g.texts.filter(|t| t.still(ram));
	if !yn_wait(own.is_some(), &mut g.yn_retry) {
		return;
	}
	let found = if own.is_some() { own } else { Texts::find(ram) };
	let Some(t) = found else {
		g.yn_miss = (g.yn_miss + 1).min(5);
		g.yn_retry = 50 << (g.yn_miss - 1);
		return;
	};
	if let (Some(y), Some(n)) = (crate::modern_load::text_bytes(ram, &t, YES_O, 64), crate::modern_load::text_bytes(ram, &t, NO_T, 64)) {
		*lock(&DISC_YES_NO) = yes_no_of(y, n);
	}
	if lock(&DISC_YES_NO).is_none() {
		g.yn_miss = (g.yn_miss + 1).min(5);
		g.yn_retry = 50 << (g.yn_miss - 1);
	}
}

/// The box the window draws, with the title root behind it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CardBox {
	/// The box's identity (opening count, sub-state, buttons): a request made for another box is dropped.
	pub key: u32,
	pub lines: Vec<String>,
	pub buttons: Vec<Btn>,
	pub rows: Vec<String>,
	pub cur: usize,
}

/// The button Enter presses (the first) and the one Esc / a right click presses (Triangle, else a sole button).
pub fn confirm_bit(b: &CardBox) -> Option<u16> {
	b.buttons.first().map(|x| x.bit)
}
pub fn cancel_bit(b: &CardBox) -> Option<u16> {
	b.buttons.iter().find(|x| x.bit == TRIANGLE_BIT).or(if b.buttons.len() == 1 { b.buttons.first() } else { None }).map(|x| x.bit)
}

/// The modern page: the title root, inert, with the dialog.
pub fn screen(b: &CardBox, look: Look) -> PageScreen {
	let f = Facts { kind: Kind::Title, cur: b.cur, rows: b.rows.clone(), site: String::new(), bolts: 0 };
	let mut s = modern_pages::title(&f, Quit::default(), look);
	s.menu.iter_mut().for_each(|m| m.live = false);
	let symbol = |bit| match bit {
		CROSS_BIT => Symbol::Cross,
		CIRCLE_BIT => Symbol::Circle,
		_ => Symbol::Triangle,
	};
	let buttons = b.buttons.iter().enumerate().map(|(i, x)| DialogButton { symbol: symbol(x.bit), key: keycaps::name(if i == 0 { Cap::Enter } else { Cap::Esc }).to_string(), text: x.text.clone() }).collect();
	s.dialog = Some(Dialog { lines: b.lines.clone(), buttons });
	s
}

#[derive(Default)]
struct Game {
	texts: Option<Texts>,
	retry: u32,
	opened: u32,
	up: bool,
	seq: u32,
	/// A pulse under way: (button, field of 4, box key).
	pulse: Option<(u16, u8, u32)>,
	/// [b57 M] The buttons retail ignores this field (`ignored_bits`), a press made on one: (button, box key, fields left to wait).
	locked: u16,
	pending: Option<(u16, u32, u8)>,
	/// The last box shown and the fields since retail stopped drawing one while its dialog mode goes on.
	last: Option<CardBox>,
	gap: u8,
	/// [J2T] Fields until `note_yes_no` looks for the text table again.
	yn_retry: u32,
	yn_miss: u32, // [b128 M] RV127_F n2: misses in a row; the back-off grows (50 .. 800 fields)
}

/// Fields a box is kept over a state retail draws nothing for (the stepper passes such states between two shown ones).
const GAP_FIELDS: u8 = 20;
/// Fields a press on a button the stepper ignores waits for it.
const WAIT_FIELDS: u8 = 60;

static GAME: Mutex<Option<Game>> = Mutex::new(None);
static BOX: Mutex<Option<CardBox>> = Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static READY: AtomicBool = AtomicBool::new(false);
static REQ: Mutex<Option<(u16, u32)>> = Mutex::new(None);
static SEQ: AtomicU32 = AtomicU32::new(0);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Window thread, each display frame: the UI pipes can draw.
pub fn set_ready(r: bool) {
	READY.store(r, Ordering::Relaxed);
}

/// The box of the newest field (window reads).
pub fn facts() -> Option<CardBox> {
	lock(&BOX).clone()
}

/// A title dialog is up (modern box or classic fallback): the modern roots and slot pages stand aside this field.
pub fn active() -> bool {
	ACTIVE.load(Ordering::Relaxed)
}

/// Window thread: press `bit` on the box `key` (dropped when the box is another one by then).
pub fn request(bit: u16, key: u32) {
	*lock(&REQ) = Some((bit, key));
	SEQ.fetch_add(1, Ordering::Relaxed);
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

fn build(ram: &[u8], t: &Texts, msgs: &[u32], labels: &[u32]) -> Option<(Vec<String>, Vec<Btn>)> {
	let mut lines = Vec::new();
	for (i, &id) in msgs.iter().enumerate() {
		if i > 0 {
			lines.push(String::new());
		}
		lines.extend(split_lines(text_bytes(ram, t, id, 700)?));
	}
	let buttons = labels
		.iter()
		.filter_map(|&id| {
			let mut b = text_bytes(ram, t, id & !AS_CROSS, 64).and_then(button)?;
			if id & AS_CROSS != 0 {
				b.bit = CROSS_BIT;
			}
			Some(b)
		})
		.collect();
	Some((lines, buttons))
}

/// Game thread, once per field BEFORE the other modern filters: reads the dialog (sets `active` and the box).
pub fn pre(ram: &[u8]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	note_yes_no(ram, g); // [J2T] the disc's Yes / No words for the overwrite and Quit Game boxes
	let title = scr::title_state(ram) == 4 && scr::manager_word(ram) == 0; // [b71 M] USA: a boot string there at the title
	// [b58 M3, review C1] `inputs_ok`: the box may be up at all; a `Plan::Off` for any other cause (the PC Options page opened, Classic
	// style, not READY) must not keep the old box through the gap below.
	let inputs_ok = READY.load(Ordering::Relaxed) && crate::modern_open::modern() && !rac_engine::ui::is_open();
	let p = if inputs_ok && title { plan(&Card::read(ram)) } else { Plan::Off };
	let shown = match &p {
		Plan::Show { msgs, labels } => texts(ram, g).and_then(|t| build(ram, &t, msgs, labels).map(|(l, b)| (l, b, t))),
		_ => None,
	};
	let Some((lines, buttons, t)) = shown else {
		// [b57 M, hotfix review minor 4] Dialog mode goes on but retail draws nothing for this state: keep the last box a while
		// instead of flashing the modern root between two shown states.
		let card = Card::read(ram);
		if inputs_ok && title && card.ty != 0 && matches!(p, Plan::Off) && g.gap < GAP_FIELDS {
			if let Some(last) = g.last.clone() {
				g.gap += 1;
				g.pulse = None;
				g.locked = CROSS_BIT | CIRCLE_BIT | TRIANGLE_BIT;
				ACTIVE.store(true, Ordering::Relaxed);
				*lock(&BOX) = Some(last);
				return;
			}
		}
		ACTIVE.store(matches!(p, Plan::Classic | Plan::Show { .. }), Ordering::Relaxed);
		*lock(&BOX) = None;
		g.up = false;
		g.pulse = None;
		g.pending = None;
		g.last = None;
		g.gap = 0;
		return;
	};
	g.gap = 0;
	g.locked = ignored_bits(&Card::read(ram));
	if !g.up {
		g.opened += 1;
	}
	g.up = true;
	let bits = buttons.iter().fold(0u32, |a, b| a | u32::from(b.bit));
	let key = (g.opened << 20) | (rd(ram, crate::disc_usa::va(STATE)) & 0xff) << 12 | bits;
	let rows = scr::TITLE_IDS.iter().map(|&id| t.get(ram, id).unwrap_or_default()).collect();
	let cur = (rd(ram, crate::disc_usa::va(scr::TITLE_CURSOR)) as usize).min(scr::TITLE_IDS.len() - 1);
	ACTIVE.store(true, Ordering::Relaxed);
	let bx = CardBox { key, lines, buttons, rows, cur };
	g.last = Some(bx.clone());
	*lock(&BOX) = Some(bx);
}

/// Game thread, once per field AFTER the other filters: a pending window request becomes a 2-field press (2 released), so it is a
/// new edge for retail. Without a box the pad is returned unchanged.
pub fn post(b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	let mut gg = lock(&GAME);
	let g = gg.get_or_insert_with(Game::default);
	let Some(bx) = lock(&BOX).clone() else {
		g.seq = SEQ.load(Ordering::Relaxed);
		return (b, s);
	};
	let seq = SEQ.load(Ordering::Relaxed);
	if seq != g.seq {
		g.seq = seq;
		if let Some((bit, key)) = lock(&REQ).take() {
			let ok = key == bx.key && bx.buttons.iter().any(|x| x.bit == bit);
			g.pulse = (ok && bit & g.locked == 0).then_some((bit, 0, key));
			g.pending = (ok && bit & g.locked != 0).then_some((bit, key, WAIT_FIELDS));
		}
	}
	// A press the stepper ignored when it was made starts as soon as it takes that button (minor 3), or is dropped.
	if let Some((bit, key, left)) = g.pending {
		g.pending = None;
		if key == bx.key && g.pulse.is_none() {
			if bit & g.locked == 0 {
				g.pulse = Some((bit, 0, key));
			} else if left > 0 {
				g.pending = Some((bit, key, left - 1));
			}
		}
	}
	let Some((bit, ph, key)) = g.pulse else { return (b, s) };
	if key != bx.key {
		g.pulse = None;
		return (b, s);
	}
	g.pulse = (ph < 3).then_some((bit, ph + 1, key));
	((b & !crate::modern_open::MENU_BTNS) | if ph < 2 { bit } else { 0 }, s)
}

#[cfg(test)]
#[path = "modern_card_box_tests.rs"]
mod tests;
