//! [PC] [b126 O] R&C2's weapon-effect rows for the kit (engine viewer/wfx, `Pack::wfx_rows`): the Meteor Gun's and the Lancer's rows
//! joined into one static slice, handed out only while the Graphics row "Weapon effects" is Enhanced (engine wfx_option; `RAC_WFX` wins).
//! Original = no rows = the kit stays off and the game's own effects are drawn.
use rac_engine::viewer::wfx::rows::WfxRow;
use std::sync::OnceLock;

/// Every R&C2 row, whatever the option says.
pub fn all() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v: Vec<WfxRow> = Vec::new();
		v.extend_from_slice(crate::wfx_meteor::rows());
		v.extend_from_slice(crate::wfx_lancer::rows());
		v.extend_from_slice(crate::wfx_shells::rows()); // [b133 WA] the explosives
		v.extend_from_slice(crate::wfx_guns::rows()); // [b133 WB] the guns / beams
		v.extend_from_slice(crate::wfx_more::rows()); // [b134 W3] units, Blitz Gun volley, Lava Gun polish
		v
	})
}

/// `Pack::wfx_rows`: the rows while the option is Enhanced, else none.
pub fn rows(_level: usize) -> &'static [WfxRow] {
	if rac_engine::wfx_option::enabled() {
		all()
	} else {
		&[]
	}
}

#[cfg(test)]
#[path = "wfx_light_table_tests.rs"]
mod light_table_tests; // [b137 G]
