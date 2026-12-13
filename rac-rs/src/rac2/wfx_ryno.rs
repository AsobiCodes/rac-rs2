//! [PC] [b133 WA] RYNO II weapon effects (engine viewer/wfx look_blast.rs `rocket`, blue; points: wfx_shells.rs).
//! Retail [C fx_shots.rs b49 Z1, wfx\INVENTORY_RC2.md run_ryno]: rocket moby 0xed7 (4 alive, accelerating 1.2 -> 50 per field, flights
//! of 20..42 fields); blast = BLUE type 97 (00 20 ff / 40 7f ff) + grey type 13 shock-wave smoke in 5 sizes; the blue rocket light is
//! fx_shots.rs'. Not a zone: the retail blue plasma blast stays as it is (no kit fireball). The kit adds a blue-white flame core, a blue
//! exhaust streak, a pale smoke ribbon, a blue launch flash, and at the blast a blue flash, a shock ring and blue sparks.
use rac_engine::viewer::wfx::look_blast::{self, Blast, Tint};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_RYNO: u8 = 0x49;
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::RYNO, T_RYNO)];
pub const BLAST: Blast = Blast { r: 4.0, fireball: false, ground: false, smoke: 0.3 };
/// The blue of its blast sprites (fx_shots.rs `RYNO_RGB` 0.25 0.5 1.0) with a white-hot core.
pub const BLUE: Tint = Tint { core: [0.8, 0.9, 1.0], glow: [0.25, 0.5, 1.0], spark: [0.5, 0.75, 1.0], smoke: [0.32, 0.34, 0.4] };

/// The rows (knobs `ryno_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| vec![WfxRow { src: Src::Point(T_RYNO), look: rac_engine::viewer::wfx::look_signature::ryno_launch(look_blast::rocket("ryno", "ryno ii rocket", BLUE, BLAST, true), "ryno"), hide: false }])
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::When;

	/// [b133 WA] Blue, a smoke ribbon (the game leaves none), the retail blue blast kept (no kit fireball, no zone).
	#[test]
	fn ryno_row_is_blue_and_keeps_the_retail_blast() {
		let look = rows()[0].look;
		assert!(look.parts.iter().any(|p| p.when == When::Live && !p.additive), "smoke ribbon");
		assert!(look.parts.iter().filter(|p| p.additive && p.when == When::Live).all(|p| p.colour[0][2] >= p.colour[0][0]), "blue");
		assert!(!BLAST.fireball && crate::fx_shots::of([(1, crate::fx_shots::RYNO, [0.0; 3])].into_iter()).zones.is_empty());
	}
}
