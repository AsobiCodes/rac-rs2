//! [JP] The R&C2 pack's Japanese for its PC-added words on the Japanese disc (engine `ui::ja`: the swap happens where the engine
//! measures, wraps and draws a UI text; this file only hands in the table and the switch). Table: `ja_ui.tsv` (TSV, `en<TAB>ja`).
pub const TSV: &str = include_str!("ja_ui.tsv");

/// Hands the table to the engine and turns the swap on for a Japanese disc (off = PAL / USA, every text as it is).
pub fn register(jp: bool) {
	rac_engine::ui::ja::set_pack_table(TSV);
	rac_engine::ui::ja::set_on(jp);
}

#[cfg(test)]
mod tests {
	use rac_engine::ui::ja::{Table, ENGINE_TSV};

	/// Tour b14 faults A / F: the eyebrow parts and the Ship Shack's cost + currency word have rows.
	#[test]
	fn tour_b14_rows() {
		let t = Table::from_tsvs(&[ENGINE_TSV, super::TSV]);
		for (en, ja) in [("15 Raritanium", "15 ラリタニウム"), ("1,000 Raritanium", "1,000 ラリタニウム"), ("Raritanium", "ラリタニウム"), ("Display", "ディスプレイ"), ("Default", "デフォルト"), ("Keyboard + mouse", "キーボード+マウス"), ("Mods", "MOD")] {
			assert_eq!(t.get(en), ja, "{en}");
		}
	}
}

#[cfg(test)]
#[path = "ja_ui_tests.rs"]
mod complete; // [JP b18 X] completeness of the Japanese table
