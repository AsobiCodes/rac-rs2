//! [PC] R&C2's Snow & sand row: footprints and kicked-up powder on the snow and sand terrain of rac2/ground_table.rs (engine
//! viewer/groundfx). Off / Low / Medium / High, default High, no Lighting Enhanced needed. Key `snow` (an extra key), live in engine
//! snow_option.
use crate::modern_rows::{row, CH, Q4};
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow};

pub const SNOW: UiRow = row(
	"snow",
	CH,
	["Snow & sand", "Neige et sable", "Schnee und Sand", "Nieve y arena", "Neve e sabbia"],
	[
		"Knee-deep snow and sand that take footprints and kick up powder. Fire melts snow, rockets leave craters in sand. Off is the original ground.",
		"Neige profonde et sable qui gardent les empreintes et soul\u{e8}vent de la poudre. Le feu fait fondre la neige, les roquettes creusent le sable. Avec Non, c'est le sol d'origine.",
		"Kniehoher Schnee und Sand mit Fu\u{df}abdr\u{fc}cken und aufgewirbeltem Pulver. Feuer schmilzt Schnee, Raketen rei\u{df}en Krater in den Sand. Aus ist der Originalboden.",
		"Nieve hasta la rodilla y arena con huellas y polvo levantado. El fuego derrite la nieve y los cohetes abren cr\u{e1}teres en la arena. Con No se mantiene el suelo original.",
		"Neve alta fino al ginocchio e sabbia con impronte e polvere sollevata. Il fuoco scioglie la neve, i razzi scavano crateri nella sabbia. Con No resta il terreno originale.",
	],
	Q4,
	3,
	Cost::Low,
	None,
);

/// The engine's live level from the file (rac2/options.rs `apply`; no key = High).
pub fn init(o: &PcOptions) {
	rac_engine::snow_option::init(o);
	crate::modern_rows_crater::init(o); // [b88 D3a] the fine knobs + the Sand craters row
}

/// `get` / `set` of the row (modern_menu.rs); None / false = not this row.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	(id == "snow").then(|| rac_engine::snow_option::from_opts(o) as i32)
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != "snow" {
		return false;
	}
	rac_engine::snow_option::set_from_ui(o, v);
	crate::modern_rows_crater::refresh_dim(o); // [b88 D3a] Sand craters is greyed while this row is Off
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn snow_defaults_high_and_round_trips() {
		let mut o = PcOptions::parse("");
		assert_eq!(value(&o, "snow"), Some(3));
		assert!(apply(&mut o, "snow", 1));
		assert_eq!(value(&o, "snow"), Some(1));
		assert!(!apply(&mut o, "fire", 1) && value(&o, "fire").is_none());
		assert_eq!(SNOW.id, "snow");
	}
}
