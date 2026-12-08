//! [b88 D3a] R&C2's Game-tab row "Craters" ([b103] R56: was "Sand craters"; dirt digs too): the crater collision of Snow & sand (engine ground_tune.rs, key `cratercoll`, On by
//! default). On: a crater an explosion digs in sand is real ground, you and the enemies step down into it. Off: craters stay a
//! picture. Greyed (value kept) while Snow & sand is Off or `craters=off` is in the file. Not in the presets. The fine knobs of Snow &
//! sand have no in-game rows: the launcher writes them (engine ground_tune.rs table).
use crate::modern_rows::{row, NO, TOG};
use rac_engine::pcopts::PcOptions;
use rac_engine::ui::{Cost, UiRow, UiSection, T5};

pub const ID: &str = "cratercoll";

pub const S_TERRAIN: T5 = ["Snow & sand", "Neige et sable", "Schnee und Sand", "Nieve y arena", "Neve e sabbia"];

pub static CRATERS: [UiRow; 1] = [row(
	ID,
	TOG,
	["Craters", "Crat\u{e8}res", "Krater", "Cr\u{e1}teres", "Crateri"],
	[
		"A crater an explosion digs in sand or dirt is real ground: you and the enemies step down into it. Off keeps craters a picture only. Needs Snow & sand on.",
		"Un crat\u{e8}re creus\u{e9} par une explosion dans le sable ou la terre est un vrai sol : vous et les ennemis y descendez. Avec Non, les crat\u{e8}res ne sont qu'une image. Demande Neige et sable activ\u{e9}.",
		"Ein Krater, den eine Explosion in Sand oder Erde gr\u{e4}bt, ist echter Boden: Du und die Gegner steigt hinein. Aus l\u{e4}sst Krater nur ein Bild sein. Braucht Schnee und Sand an.",
		"Un cr\u{e1}ter que abre una explosi\u{f3}n en la arena o la tierra es suelo real: t\u{fa} y los enemigos bajan a \u{e9}l. No deja los cr\u{e1}teres solo como imagen. Necesita Nieve y arena activado.",
		"Un cratere scavato da un'esplosione nella sabbia o nella terra \u{e8} terreno vero: tu e i nemici ci scendete. No lascia i crateri solo come immagine. Richiede Neve e sabbia attivo.",
	],
	NO,
	1,
	Cost::None,
	None,
)];

/// The Game tab's second section.
pub fn section() -> UiSection {
	UiSection { title: S_TERRAIN, rows: &CRATERS }
}

/// Options load and every change of the Snow & sand row: greys the row while it has no effect.
pub fn refresh_dim(o: &PcOptions) {
	rac_engine::ui::live::set_dim(ID, rac_engine::ground_tune::coll_dim(o));
}

pub fn init(o: &PcOptions) {
	rac_engine::ground_tune::init(o);
	refresh_dim(o);
}

pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	(id == ID).then(|| rac_engine::ground_tune::coll_setting(o) as i32)
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	if id != ID {
		return false;
	}
	rac_engine::ground_tune::set_coll_from_ui(o, v != 0);
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_row_defaults_on_round_trips_and_greys() {
		let mut o = PcOptions::parse("");
		assert_eq!(value(&o, ID), Some(1));
		assert!(apply(&mut o, ID, 0) && value(&o, ID) == Some(0) && o.extra_get("cratercoll") == Some("off"));
		assert!(apply(&mut o, ID, 1) && o.extra_get("cratercoll").is_none());
		assert!(!apply(&mut o, "snow", 1) && value(&o, "snow").is_none());
		let g = PcOptions::parse("snow=off\n");
		init(&g);
		assert!(rac_engine::ui::live::dim(ID), "snow off greys it");
		init(&PcOptions::parse(""));
		assert!(!rac_engine::ui::live::dim(ID));
		assert_eq!(CRATERS[0].id, ID);
	}
}
