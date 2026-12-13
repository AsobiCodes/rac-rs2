//! [PC] [b126 O] R&C2's "Weapon effects" row (Graphics > Effects): Original / Enhanced, default Enhanced (b133 WD: the v0.4 test builds show the looks; release default with the user). Key `weaponfx` (an extra key),
//! live in engine wfx_option; the rows the kit draws come from rac2/wfx_rows.rs. Modelled on the Surface detail row.
use crate::modern_rows::{row, CH};
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow, T5};
use rac_engine::wfx_option;

const VALUES: &[T5] = &[
	["Original", "Original", "Original", "Original", "Originale"],
	["Enhanced", "Am\u{e9}lior\u{e9}", "Verbessert", "Mejorado", "Migliorato"],
];

pub const WEAPONFX: UiRow = row(
	"weaponfx",
	CH,
	["Weapon effects", "Effets des armes", "Waffeneffekte", "Efectos de armas", "Effetti delle armi"],
	[
		"New looks for weapon shots, flames and impacts. Original is the game's own look.",
		"Nouveaux aspects pour les tirs, les flammes et les impacts. Original est l'aspect du jeu.",
		"Neue Optik f\u{fc}r Waffensch\u{fc}sse, Flammen und Einschl\u{e4}ge. Original ist der Look des Spiels.",
		"Nuevos aspectos para disparos, llamas e impactos. Original es el aspecto del juego.",
		"Nuovi aspetti per colpi, fiamme e impatti. Originale \u{e8} l'aspetto del gioco.",
	],
	VALUES,
	wfx_option::DEFAULT as i32,
	Cost::Low,
	None, // [b130 W] not hidden under Lighting Classic: greyed through `modern_dead::DEAD` (the kit draws only with Lighting Enhanced, host/ov_fire.rs gate)
);

/// The engine's live choice from the file (rac2/options.rs `apply`; no key = Enhanced).
pub fn init(o: &PcOptions) {
	wfx_option::init(o);
}

/// `get` / `set` of the row (modern_menu.rs); None / false = not this row.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	(id == wfx_option::KEY).then(|| wfx_option::from_opts(o) as i32)
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != wfx_option::KEY {
		return false;
	}
	wfx_option::set_from_ui(o, v);
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn weaponfx_defaults_enhanced_and_round_trips() {
		let mut o = PcOptions::parse("");
		assert_eq!(value(&o, "weaponfx"), Some(1), "no key = Enhanced (b133 WD)");
		assert_eq!((WEAPONFX.def, WEAPONFX.values.len()), (1, wfx_option::NAMES.len()));
		assert!(apply(&mut o, "weaponfx", 0));
		assert_eq!(o.extra_get("weaponfx"), Some("original"));
		assert_eq!(value(&PcOptions::parse(&o.to_text()), "weaponfx"), Some(0));
		assert!(apply(&mut o, "weaponfx", 1));
		assert_eq!(value(&PcOptions::parse(&o.to_text()), "weaponfx"), Some(1));
		assert!(!apply(&mut o, "snow", 1) && value(&o, "snow").is_none());
	}

	#[test]
	fn weaponfx_is_an_effect_and_in_every_preset() {
		assert!(crate::modern_rows_metal::EFFECTS.iter().any(|r| r.id == "weaponfx"));
		let m = crate::modern_menu::menu();
		let got: Vec<i32> = m.presets.iter().map(|p| p.sets.iter().find(|(id, _)| *id == "weaponfx").expect("weaponfx in every preset").1).collect();
		assert_eq!(got, vec![0, 1, 1], "b133 WD: Low = Original, Medium / High = Enhanced");
	}
}
