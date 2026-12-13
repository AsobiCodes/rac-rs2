//! Slot-page hint tests (JP slot fix). Pure: the disc's convention is passed in, the process-wide `set_circle_confirms` is never
//! flipped (other tests read it).
use super::*;
use crate::modern_load::{Facts, Mode};
use rac_engine::ui::input::{Device, GlyphSet};

const NO_SAVE: &str = "\u{30bb}\u{30fc}\u{30d6}\u{3057}\u{306a}\u{3044}\u{3067} \u{3064}\u{3065}\u{3051}\u{308b}";

fn facts(title: bool, mode: Mode) -> Facts {
	Facts {
		mode,
		title,
		cur: 0,
		caption: "Save Game".into(),
		slots: vec![None, None, None, None],
		empty: "EMPTY".into(),
		no_save: (title && mode == Mode::Save).then(|| NO_SAVE.to_string()),
		rows: vec![],
		site: String::new(),
		bolts: 0,
		ask: None,
		pic: false,
		fade: 0.0,
	}
}

fn look(device: Device) -> Look {
	Look { lang: 0, device, glyphs: GlyphSet::PlayStation }
}

fn kinds(h: &[Hint]) -> Vec<HintKind> {
	h.iter().map(|h| h.kind).collect()
}

const PAGES: [(bool, Mode); 4] = [(true, Mode::Save), (true, Mode::Load), (false, Mode::Save), (false, Mode::Load)];

#[test]
fn pal_and_usa_keep_the_old_hints() {
	for (title, mode) in PAGES {
		for device in [Device::Pad, Device::Keyboard] {
			let old = vec![
				Hint { kind: HintKind::Change, text: modern_pages::word(&SELECT, 0).to_string() },
				Hint { kind: modern_pages::back_kind_on(device, false), text: modern_pages::word(&BACK, 0).to_string() },
			];
			assert_eq!(hints(&facts(title, mode), look(device), false), old, "{title} {mode:?} {device:?}");
		}
	}
}

#[test]
fn jp_selects_with_cross_on_every_slot_page() {
	for (title, mode) in PAGES {
		for device in [Device::Pad, Device::Keyboard] {
			let h = hints(&facts(title, mode), look(device), true);
			assert_eq!(h[0].kind, HintKind::Button(Symbol::Cross), "{title} {mode:?} {device:?}");
			assert_eq!(h[0].text, modern_pages::word(&SELECT, 0));
			assert_eq!(h.last().unwrap().kind, modern_pages::back_kind_on(device, true), "Back = Triangle");
			assert!(!kinds(&h).contains(&HintKind::Change), "never the Circle-remapped Change lead");
		}
	}
}

#[test]
fn jp_title_save_shows_retails_circle_hint_on_a_pad_only() {
	let h = hints(&facts(true, Mode::Save), look(Device::Pad), true);
	assert_eq!(kinds(&h), vec![HintKind::Button(Symbol::Cross), HintKind::Button(Symbol::Circle), HintKind::Back]);
	assert_eq!(h[1].text, NO_SAVE, "the disc's text 0xe55");
	// The keyboard has no Circle key in menus (the extra row stands for it); the other pages: Circle picks too on JP, no hint.
	assert_eq!(hints(&facts(true, Mode::Save), look(Device::Keyboard), true).len(), 2);
	for (title, mode) in [(true, Mode::Load), (false, Mode::Save), (false, Mode::Load)] {
		assert_eq!(hints(&facts(title, mode), look(Device::Pad), true).len(), 2, "{title} {mode:?}");
	}
	// No text read: no hint.
	let mut f = facts(true, Mode::Save);
	f.no_save = None;
	assert_eq!(hints(&f, look(Device::Pad), true).len(), 2);
}

#[test]
fn select_kind_by_disc() {
	assert_eq!(select_kind(false), HintKind::Change);
	assert_eq!(select_kind(true), HintKind::Button(Symbol::Cross));
}

#[test]
fn parentless_save_has_select_and_continue_without_exit() {
	let mut f = facts(false, Mode::Save);
	f.no_save = Some(NO_SAVE.into());
	for circle in [false, true] {
		let h = hints(&f, look(Device::Pad), circle);
		assert_eq!(kinds(&h), vec![select_kind(circle), HintKind::Button(Symbol::Circle)]);
		assert_eq!(kinds(&hints(&f, look(Device::Keyboard), circle)), vec![select_kind(circle)]);
	}
}
