//! Game rows and localized confirmations for the shared title and pause screens.
//! Each child page gets the same navigation bar, including Help and Special.
use crate::modern_screen::{Facts, Kind, Quit, QUIT_ROW};
use rac_engine::ui::input::Device;
use rac_engine::ui::keycaps::{self, Cap};
use rac_engine::ui::kit::data::{Hint, HintKind};
use rac_engine::ui::kit::page::{Dialog, DialogButton, MenuButton, PageScreen};
use rac_engine::ui::prim::Symbol;
use rac_engine::ui::T5;

// R&C1's words (rac1/modern_menu/pause.rs PAUSED / SITE, title.rs SELECT / BACK, pcext/texts.rs Quit to Desktop).
pub use rac_engine::ui::kit::roots::{Look, PAUSED, SITE, SELECT, BACK};
pub const QUIT: T5 = ["Quit to Desktop", "Quitter vers le bureau", "Zum Desktop beenden", "Salir al escritorio", "Esci sul desktop"];
pub const QUIT_ASK: T5 = [
	"Quit to the desktop? Unsaved progress is lost.",
	"Retour au bureau ? Progression non sauvegard\u{e9}e perdue.",
	"Zum Desktop beenden? Nicht Gespeichertes geht verloren.",
	"Salir al escritorio? Se perder\u{e1} el progreso sin guardar.",
	"Uscire al desktop? I progressi non salvati andranno persi.",
];
// R&C1 takes Yes / No from its own text table (0x524f / 0x524b); R&C2's ids for them are not known [?]: PC words.
pub const YES: T5 = ["Yes", "Oui", "Ja", "S\u{ed}", "S\u{ec}"];
pub const NO: T5 = ["No", "Non", "Nein", "No", "No"];

pub fn word(t: &T5, lang: usize) -> &'static str {
	t[lang.min(4)]
}

/// The hint kind that shows the button retail's lists back out with [b46 W4]: Triangle (0x10 [C notes_menus]), not the kit's Back
/// glyph (Circle on a pad). On a pad the kit's Peek kind draws Triangle; the keyboard keeps Back (Esc). ENGINE NEEDED: a Back kind with a
/// Triangle lead in `engine/ui/kit/layout.rs leads`, then this goes back to HintKind::Back.
/// On a Circle-confirm disc (JP) the kit's Back lead IS Triangle (`input::back_shown_for`; its Peek lead is Select there).
pub fn back_kind(device: Device) -> HintKind {
	back_kind_on(device, rac_engine::ui::input::circle_confirms())
}

/// `back_kind` for a disc that confirms with Circle or not.
pub fn back_kind_on(device: Device, circle_confirms: bool) -> HintKind {
	if matches!(device, Device::Pad) && !circle_confirms {
		HintKind::Peek
	} else {
		HintKind::Back
	}
}

/// Select + Back hints for `look` (the Back lead is the true button, see `back_kind`).
pub fn hints_for(look: Look) -> Vec<Hint> {
	look.hints(back_kind(look.device))
}

/// The pause root: the shell (label, planet, bolts), one tab per root row, the game's cursor row selected, no panel.
pub fn pause(f: &Facts, look: Look) -> PageScreen {
	let mut menu: Vec<MenuButton> = f.rows.iter().enumerate().map(|(i, t)| MenuButton { text: t.clone(), selected: i == f.cur, live: true }).collect();
	crate::modern_ach::push_extra(&mut menu, f.kind, look.lang, true); // [b85 N] rac-rs2#22: the Achievements tab is on every pause page
	let site = if f.site.is_empty() { "?".into() } else { f.site.clone() };
	let shell = rac_engine::ui::kit::roots::header(look.lang, site, f.bolts as u32);
	PageScreen { hints: hints_for(look), ..look.pause(menu, shell) }
}

/// The question's two answers: Circle = Yes (Enter), Triangle = No (Esc), as R&C1's title.
/// The answers' words are the disc's own on JP (`modern_card_box::yes_no_words`), else YES / NO in `lang`.
pub fn quit_dialog(lang: usize) -> Dialog {
	quit_dialog_with(lang, crate::modern_card_box::yes_no_words(lang))
}

/// `quit_dialog` with the Yes / No words given (pure).
pub fn quit_dialog_with(lang: usize, (yes, no): (String, String)) -> Dialog {
	let b = |symbol, cap, text: String| DialogButton { symbol, key: keycaps::name(cap).to_string(), text };
	Dialog { lines: vec![word(&QUIT_ASK, lang).to_string()], buttons: vec![b(Symbol::Circle, Cap::Enter, yes), b(Symbol::Triangle, Cap::Esc, no)] }
}

/// The title root: New Game, Load, Options (the game's texts) and Quit to Desktop; the question over it while asked.
pub fn title(f: &Facts, q: Quit, look: Look) -> PageScreen {
	let sel = if q.focus || q.ask { QUIT_ROW } else { f.cur };
	let live = !q.ask;
	let labels = f.rows.iter().cloned().chain(std::iter::once(word(&QUIT, look.lang).to_string()));
	PageScreen { dialog: q.ask.then(|| quit_dialog(look.lang)), hints: hints_for(look), ..look.title(labels, sel, live) }
}

pub fn build(f: &Facts, q: Quit, look: Look) -> PageScreen {
	match f.kind {
		Kind::Pause => pause(f, look),
		Kind::Title => title(f, q, look),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The PC Quit to Desktop box: Circle Yes / Triangle No on every disc; the words are the given ones (the disc's on JP), and
	/// PAL / USA (the Circle switch is never set in tests, no disc words cached) keep the PC words.
	#[test]
	fn quit_dialog_takes_the_given_words_and_keeps_its_leads() {
		let disc = ("\u{306f}\u{3044}".to_string(), "\u{3044}\u{3044}\u{3048}".to_string());
		let d = quit_dialog_with(0, disc.clone());
		assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.clone())).collect::<Vec<_>>(), vec![(Symbol::Circle, disc.0), (Symbol::Triangle, disc.1)]);
		for lang in 0..5 {
			let d = quit_dialog(lang);
			assert_eq!(d.lines, vec![word(&QUIT_ASK, lang).to_string()]);
			assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.as_str())).collect::<Vec<_>>(), vec![(Symbol::Circle, word(&YES, lang)), (Symbol::Triangle, word(&NO, lang))]);
		}
	}

	#[test]
	fn back_kind_is_triangle_on_every_disc() {
		assert_eq!(back_kind_on(Device::Pad, false), HintKind::Peek, "PAL / USA: the kit's Peek lead draws Triangle");
		assert_eq!(back_kind_on(Device::Pad, true), HintKind::Back, "JP: the kit's Back lead is Triangle");
		assert_eq!(back_kind_on(Device::Keyboard, false), HintKind::Back);
		assert_eq!(back_kind_on(Device::Keyboard, true), HintKind::Back);
	}
}
