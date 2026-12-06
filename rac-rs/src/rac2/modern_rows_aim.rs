//! [b60 R] The Camera tab's "Reticle aiming" row (section Aiming, after Strafe aiming; ledger R16): On (default) = while RMB / R2 is
//! held the covered weapons shoot through the circle at the screen centre (`aim_shot`, `aim_hero`), Off = retail's own strafe aim.
//! Saved as `reticle=on|off` in pc_options.txt (no key = On). It acts only with the Modern camera (Camera Static or Smooth:
//! `aim_shot::active` reads `modcam_ui::modern`) and Strafe aiming Raised or Shoulder: otherwise the row is greyed out (keeps its value) and its note says why. `RAC2_AIM` (0 / 1) still overrides it for tests.
use crate::modern_rows::{row, NO, TOG};
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow, T5};

/// The row id (also the `get` / `set` id).
pub const ID: &str = "aim_reticle";
/// The options-file key.
pub const KEY: &str = "reticle";

const NOTE: T5 = [
	"Works with Camera Static or Smooth and Strafe aiming Raised or Shoulder",
	"Fonctionne avec Cam\u{e9}ra Fixe ou Fluide et Vis\u{e9}e en d\u{e9}placement Sur\u{e9}lev\u{e9}e ou \u{c9}paule",
	"Wirkt mit Kamera Statisch oder Sanft und Zielen beim Strafen Erh\u{f6}ht oder Schulter",
	"Funciona con C\u{e1}mara Est\u{e1}tica o Suave y Apuntar al desplazarse Elevada u Hombro",
	"Funziona con Telecamera Statica o Fluida e Mira in movimento Rialzata o Spalla",
];

/// Listed in `modern_rows_input::AIMING` after Strafe aiming.
pub const RETICLE: UiRow = UiRow {
	note: Some(NOTE),
	..row(
		ID,
		TOG,
		["Reticle aiming", "Vis\u{e9}e au r\u{e9}ticule", "Zielen mit Fadenkreuz", "Apuntar con ret\u{ed}cula", "Mira con reticolo"],
		[
			"While you strafe, a circle shows the screen centre and the Lancer and Pulse Rifle shoot through it. Off keeps the original aim.",
			"Pendant la vis\u{e9}e en d\u{e9}placement, un cercle marque le centre de l'\u{e9}cran et le Lancer et le Fusil \u{e0} impulsions tirent \u{e0} travers. Non garde la vis\u{e9}e d'origine.",
			"Beim Strafen zeigt ein Kreis die Bildmitte, und Lancer und Pulsgewehr schie\u{df}en hindurch. Aus beh\u{e4}lt das urspr\u{fc}ngliche Zielen.",
			"Al desplazarte apuntando, un c\u{ed}rculo marca el centro de la pantalla y el Lancer y el Rifle de pulsos disparan a trav\u{e9}s de \u{e9}l. No mantiene la punter\u{ed}a original.",
			"Mentre miri in movimento, un cerchio segna il centro dello schermo e il Lancer e il Fucile a impulsi sparano attraverso. No mantiene la mira originale.",
		],
		NO,
		1,
		Cost::None,
		None,
	)
};

/// The option: no key or anything but off / 0 / false = On.
pub fn option_on(o: &PcOptions) -> bool {
	!o.extra_get(KEY).is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "0" | "false"))
}

/// The row has an effect: the Modern camera (Static or Smooth) and Strafe aiming Raised or Shoulder (both keep `strafe=on`).
pub fn live(o: &PcOptions) -> bool {
	o.camera_modern() && o.strafe_on()
}

/// `get` of the row (modern_menu.rs `value` through `modern_rows_input::value`); also greys it while it has no effect.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	if id != ID {
		return None;
	}
	rac_engine::ui::live::set_dim(ID, !live(o));
	Some(option_on(o) as i32)
}

/// `set` of the row; false = not this row. On is written as no key (the default).
pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != ID {
		return false;
	}
	o.extra_set(KEY, (v == 0).then(|| "off".to_string()));
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn aim_row_round_trips_and_defaults_on() {
		let mut o = PcOptions::default();
		assert!(option_on(&o), "no key = On");
		assert!(apply(&mut o, ID, 0) && !option_on(&o));
		assert_eq!(o.extra_get(KEY).map(str::trim), Some("off"));
		assert!(apply(&mut o, ID, 1) && option_on(&o) && o.extra_get(KEY).is_none(), "On = no key");
		assert!(!apply(&mut o, "strafe", 0), "not this row");
		assert_eq!(RETICLE.def, 1);
	}

	#[test]
	fn aim_row_is_live_only_with_the_modern_camera_and_raised_strafe() {
		let mut o = PcOptions::default();
		o.strafe = Some(false);
		assert!(!live(&o), "Off: greyed");
		o.strafe = Some(true);
		assert_eq!(live(&o), o.camera_modern());
		// [b87 S] Shoulder keeps strafe=on: live like Raised.
		assert!(crate::modern_rows_input::apply(&mut o, "strafe", 1) && crate::modcam_shoulder_side::from_opts(&o));
		assert_eq!(live(&o), o.camera_modern(), "Shoulder: live as Raised");
		assert!(crate::modern_rows_input::apply(&mut o, "strafe", 2) && !live(&o), "Off: greyed");
	}
}
