//! [PC] [b104 BM-2] R&C2's Surface detail row (rac-rs2#10): a fine grain and bump relief on walls and floors (engine viewer/detailfx).
//! Off / Detail / Detail + Bump, default Detail + Bump. Key `surfdetail` (an extra key), live in engine detail_option. Modelled on
//! the Snow & sand row (rac2/modern_rows_snow.rs).
use crate::modern_rows::{row, CH, LIGHT, OFF};
use rac_engine::detail_option;
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow, T5};

/// The row's values, by `detail_option` level (0 Off, 1 Detail, 2 Detail + Bump).
const SURF: &[T5] = &[
	OFF,
	["Detail", "D\u{e9}tail", "Detail", "Detalle", "Dettaglio"],
	["Detail + Bump", "D\u{e9}tail + relief", "Detail + Relief", "Detalle + relieve", "Dettaglio + rilievo"],
];

pub const DETAIL: UiRow = row(
	"surfdetail",
	CH,
	["Surface detail", "D\u{e9}tail des surfaces", "Oberfl\u{e4}chendetail", "Detalle de superficies", "Dettaglio superfici"],
	[
		"Fine grain and relief on walls and floors. Off is the original look.",
		"Grain fin et relief sur les murs et les sols. Avec Non, c'est l'aspect d'origine.",
		"Feine K\u{f6}rnung und Relief auf W\u{e4}nden und B\u{f6}den. Aus ist das Originalbild.",
		"Grano fino y relieve en paredes y suelos. Con No se mantiene el aspecto original.",
		"Grana fine e rilievo su pareti e pavimenti. Con No resta l'aspetto originale.",
	],
	SURF,
	detail_option::MAX as i32,
	Cost::Low,
	LIGHT, // [b105] drawn only with Lighting Enhanced (engine viewer/detailfx.rs `uniform`): greyed under Classic
);

/// The engine's live level from the file (rac2/options.rs `apply`; no key = Detail + Bump).
pub fn init(o: &PcOptions) {
	detail_option::init(o);
}

/// `get` / `set` of the row (modern_menu.rs); None / false = not this row.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	(id == detail_option::KEY).then(|| detail_option::from_opts(o) as i32)
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != detail_option::KEY {
		return false;
	}
	detail_option::set_from_ui(o, v);
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn surfdetail_defaults_bump_and_round_trips() {
		let mut o = PcOptions::parse("");
		assert_eq!(value(&o, "surfdetail"), Some(2));
		assert_eq!(DETAIL.def, 2);
		assert_eq!(DETAIL.values.len(), detail_option::NAMES.len());
		for v in 0..=2 {
			assert!(apply(&mut o, "surfdetail", v));
			let back = PcOptions::parse(&o.to_text());
			assert_eq!(value(&back, "surfdetail"), Some(v), "value {v} through the file");
		}
		assert!(apply(&mut o, "surfdetail", 0));
		assert_eq!(o.extra_get("surfdetail"), Some("off"));
		assert!(!apply(&mut o, "snow", 1) && value(&o, "snow").is_none());
	}

	#[test]
	fn surfdetail_is_an_effect_and_in_every_preset() {
		assert!(crate::modern_rows_metal::EFFECTS.iter().any(|r| r.id == "surfdetail"));
		let m = crate::modern_menu::menu();
		let v: Vec<i32> = m.presets.iter().map(|p| p.sets.iter().find(|(id, _)| *id == "surfdetail").unwrap().1).collect();
		assert_eq!(v, [0, 1, 2], "Low Off, Medium Detail, High Detail + Bump");
	}
}
