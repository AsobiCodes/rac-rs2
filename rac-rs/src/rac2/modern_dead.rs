//! [b127 PA] Rows greyed in R&C2's modern Options screen because they do nothing in the situation the menu itself shows (user 2026-11-13:
//! "if something is obsolete in a particular situation like that it should be greyed out"). Same rules as R&C1
//! (`rac1/modern_menu/dead.rs`; the engine's `ui::Dead` table): a greyed row stays in place with its value kept, is drawn dim, ignores
//! left / right / click / drag / Reset, and its detail panel names the reason. Same three rules as R&C1 since [b127 P4] added Lock-on.
//! Lock-on strength: lock-on acts only through strafe aim; R&C2's Strafe aiming row: 0 Raised, 1 Shoulder, 2 Off (R&C1's Off is 3).
//! Render scale: the render size comes from the upscaler while one runs (engine `gpu/rscale.rs` `plan`). Upscaler row: 0 Off, 1 FSR, 2 DLSS.
//! Fur style: read only with Fur above Off (`viewer/furfx.rs` `fur_draw`: `q > 0`). Fur row: 0 Off .. 3 High.
use rac_engine::ui::{dead_rule, Dead};

pub static DEAD: [Dead; 5] = [
	Dead {
		row: "rscale",
		by: "upscaler",
		min: 1,
		max: i32::MAX,
		why: [
			"Not used while an upscaler runs: the Upscaler sets the render size.",
			"Inutilis\u{e9} quand une mise \u{e0} l'\u{e9}chelle est active : elle fixe la taille du rendu.",
			"Wird nicht genutzt, solange hochskaliert wird: Die Hochskalierung legt die Render-Gr\u{f6}\u{df}e fest.",
			"No se usa mientras hay escalado: el escalado fija el tama\u{f1}o del render.",
			"Non usata con l'upscaling attivo: \u{e8} lui a fissare la dimensione del rendering.",
		],
	},
	Dead {
		row: "furstyle",
		by: "fur",
		min: 0,
		max: 0,
		why: [
			"No effect while Fur is Off.",
			"Sans effet tant que la fourrure est d\u{e9}sactiv\u{e9}e.",
			"Ohne Wirkung, solange Fell aus ist.",
			"Sin efecto mientras el pelo est\u{e1} desactivado.",
			"Nessun effetto finch\u{e9} il pelo \u{e8} disattivato.",
		],
	},
	Dead {
		row: "lockon_strength",
		by: "strafe",
		min: 2,
		max: 2,
		why: [
			"No effect while Strafe aiming is Off.",
			"Sans effet tant que la vis\u{e9}e en strafe est d\u{e9}sactiv\u{e9}e.",
			"Ohne Wirkung, solange das Zielen beim Strafen aus ist.",
			"Sin efecto mientras la punter\u{ed}a de strafe est\u{e1} desactivada.",
			"Nessun effetto finch\u{e9} la mira in strafe \u{e8} disattivata.",
		],
	},
	// [b130 W] Weapon effects was hidden under Lighting Classic (never seen greyed): the kit draws only with Enhanced lighting.
	Dead {
		row: "weaponfx",
		by: "lighting",
		min: 0,
		max: 0,
		why: [
			"Needs Lighting set to Enhanced.",
			"Demande l'\u{e9}clairage am\u{e9}lior\u{e9}.",
			"Braucht die verbesserte Beleuchtung.",
			"Necesita la iluminaci\u{f3}n mejorada.",
			"Richiede l'illuminazione migliorata.",
		],
	},
	// [b134 F2] The lava look (lavafx) draws only with the post passes, i.e. Enhanced lighting, like Weapon effects.
	Dead {
		row: "lavalook",
		by: "lighting",
		min: 0,
		max: 0,
		why: [
			"Needs Lighting set to Enhanced.",
			"Demande l'\u{e9}clairage am\u{e9}lior\u{e9}.",
			"Braucht die verbesserte Beleuchtung.",
			"Necesita la iluminaci\u{f3}n mejorada.",
			"Richiede l'illuminazione migliorata.",
		],
	},
];

/// Is `row` greyed for the row values `get` answers (row id -> value, None = unknown)? Pure.
pub fn dead(row: &str, get: &dyn Fn(&str) -> Option<i32>) -> bool {
	dead_rule(&DEAD, row, get).is_some()
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::ui::model::Model;
	use std::collections::BTreeMap;

	fn state(pairs: &[(&'static str, i32)]) -> impl Fn(&str) -> Option<i32> {
		let m: BTreeMap<&'static str, i32> = pairs.iter().copied().collect();
		move |k| m.get(k).copied()
	}

	#[test]
	fn every_greyed_row_with_its_situation() {
		assert!(!dead("rscale", &state(&[("upscaler", 0)])));
		assert!(dead("rscale", &state(&[("upscaler", 1)])));
		assert!(dead("rscale", &state(&[("upscaler", 2)])));
		assert!(dead("furstyle", &state(&[("fur", 0)])));
		for fur in 1..=3 {
			assert!(!dead("furstyle", &state(&[("fur", fur)])), "fur {fur}");
		}
		assert!(!dead("rscale", &state(&[])) && !dead("furstyle", &state(&[])), "an unknown state greys nothing");
		assert!(!dead("fps", &state(&[("upscaler", 2), ("fur", 0)])));
		assert!(dead("lockon_strength", &state(&[("strafe", 2)])), "[b127] Strafe aiming Off");
		for strafe in 0..=1 {
			assert!(!dead("lockon_strength", &state(&[("strafe", strafe)])), "strafe {strafe}");
		}
		assert!(dead("weaponfx", &state(&[("lighting", 0)])) && !dead("weaponfx", &state(&[("lighting", 1)])), "[b130] Lighting Classic");
		assert!(dead("lavalook", &state(&[("lighting", 0)])) && !dead("lavalook", &state(&[("lighting", 1)])), "[b134 F2] Lava look needs Enhanced lighting");
	}

	/// The table names real rows of R&C2's menu, with a reason text in every language.
	#[test]
	fn the_table_matches_the_rows() {
		let menu = crate::modern_menu::menu();
		assert!(!menu.dead.is_empty(), "the menu carries the table");
		for d in menu.dead {
			assert!(menu.find(d.row).is_some() && menu.find(d.by).is_some(), "{} / {}", d.row, d.by);
			assert!(d.why.iter().all(|s| !s.is_empty() && s.len() <= 130), "{}", d.row);
		}
	}

	/// A fresh install (every row at its table default) greys nothing.
	#[test]
	fn a_fresh_install_greys_only_the_lighting_rows() {
		let m = Model::new(crate::modern_menu::menu(), 0);
		let all: Vec<&str> = (0..m.rows.len()).filter(|&i| m.dead(i)).map(|i| m.rows[i].row.id).collect();
		assert_eq!(all, ["lavalook", "weaponfx"], "[b130 W] only Lava look + Weapon effects: Lighting defaults to Classic, which it needs Enhanced for");
	}

	/// Render scale follows the Upscaler row at once, ignores every input while greyed, keeps its value, and reacts again later.
	#[test]
	fn render_scale_follows_the_upscaler_and_keeps_its_value() {
		let mut m = Model::new(crate::modern_menu::menu(), 0);
		let (rs, up) = (m.row_index("rscale").unwrap(), m.row_index("upscaler").unwrap());
		m.set_value(rs, 4);
		m.take_changes();
		assert!(!m.dead(rs));
		m.set_value(up, 1);
		m.take_changes();
		assert!(m.dead(rs), "greyed at once");
		m.focus = rs;
		m.step_row(rs, 1);
		m.step_row(rs, -1);
		m.confirm();
		m.step(1);
		m.reset();
		assert_eq!((m.value(rs), m.take_changes().len()), (4, 0), "no input reaches a greyed row; the value is kept");
		m.set_value(up, 0);
		m.take_changes();
		assert!(!m.dead(rs));
		assert_eq!(m.value(rs), 4);
		m.step_row(rs, 1);
		assert_eq!(m.value(rs), 5);
	}

	/// Fur style is greyed with Fur Off and keeps its value.
	#[test]
	fn fur_style_is_greyed_with_fur_off() {
		let mut m = Model::new(crate::modern_menu::menu(), 0);
		let (fs, fur) = (m.row_index("furstyle").unwrap(), m.row_index("fur").unwrap());
		m.set_value(fur, 0);
		m.take_changes();
		assert!(m.dead(fs));
		assert_eq!(m.dead_rule_of(fs).map(|d| d.row), Some("furstyle"));
		m.set_value(fur, 2);
		m.take_changes();
		assert!(!m.dead(fs));
	}
}
