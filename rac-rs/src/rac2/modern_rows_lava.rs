//! [PC] [b133 LV2] R&C2's "Lava" row (Graphics > Effects): Original / Enhanced, default Enhanced. Key `lavalook` (an extra key), live in
//! engine lava_option (the Enhanced lava effect, engine viewer/lavafx). Modelled on the Weapon effects row (rac2/modern_rows_wfx.rs).
use crate::modern_rows::{row, CH};
use rac_engine::lava_option;
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow, T5};

const VALUES: &[T5] = &[
	["Original", "Original", "Original", "Original", "Originale"],
	["Enhanced", "Am\u{e9}lior\u{e9}", "Verbessert", "Mejorado", "Migliorato"],
];

pub const LAVA: UiRow = row(
	"lavalook",
	CH,
	["Lava", "Lave", "Lava", "Lava", "Lava"],
	[
		"Glowing cracks, embers, smoke and light on rock around lava. Original is the game's own look.",
		"Fissures lumineuses, braises, fum\u{e9}e et lumi\u{e8}re sur la roche autour de la lave. Original est l'aspect du jeu.",
		"Gl\u{fc}hende Risse, Funken, Rauch und Licht auf dem Fels um die Lava. Original ist der Look des Spiels.",
		"Grietas brillantes, brasas, humo y luz sobre la roca alrededor de la lava. Original es el aspecto del juego.",
		"Crepe luminose, braci, fumo e luce sulla roccia attorno alla lava. Originale \u{e8} l'aspetto del gioco.",
	],
	VALUES,
	1,
	Cost::Low,
	None,
);

/// The engine's live choice from the file (rac2/options.rs `apply`; no key = Enhanced).
pub fn init(o: &PcOptions) {
	lava_option::init(o);
}

/// `get` / `set` of the row (modern_menu.rs); None / false = not this row.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	(id == lava_option::KEY).then(|| lava_option::from_opts(o) as i32)
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != lava_option::KEY {
		return false;
	}
	lava_option::set_from_ui(o, v);
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn lavalook_defaults_enhanced_and_round_trips() {
		let mut o = PcOptions::parse("");
		assert_eq!(value(&o, "lavalook"), Some(1));
		assert_eq!((LAVA.def, LAVA.values.len()), (1, lava_option::NAMES.len()));
		assert!(apply(&mut o, "lavalook", 0));
		assert_eq!(o.extra_get("lavalook"), Some("original"));
		assert_eq!(value(&PcOptions::parse(&o.to_text()), "lavalook"), Some(0));
		assert!(!apply(&mut o, "snow", 1) && value(&o, "snow").is_none());
	}

	#[test]
	fn lavalook_is_an_effect_and_in_every_preset() {
		assert!(crate::modern_rows_metal::EFFECTS.iter().any(|r| r.id == "lavalook"));
		let m = crate::modern_menu::menu();
		let v: Vec<i32> = m.presets.iter().map(|p| p.sets.iter().find(|(id, _)| *id == "lavalook").unwrap().1).collect();
		assert_eq!(v, [0, 1, 1], "Low Original, Medium and High Enhanced");
	}
}
