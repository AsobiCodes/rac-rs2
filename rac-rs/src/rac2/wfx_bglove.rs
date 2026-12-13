//! [PC] [b133 WA] Bomb Glove / Mega Bomb Glove weapon effects (engine viewer/wfx look_blast.rs `bomb`; points: wfx_shells.rs).
//! Retail [C fx_shots.rs b47 X1c, wfx\INVENTORY_RC2.md run_bglove]: bomb moby 0x79 (3 alive, lobbed and bouncing, 21..46 fields); its
//! blast = orange type 11 + black smoke core in one pool flipbook, type 4, a dome moby 0x4a8 [C b126 inventory] (fire burst: fx_shots.rs
//! zone). Mega (item 115) [I] the same class. The kit: the Gravity Bomb's look, smaller.
use rac_engine::viewer::wfx::look_blast::{self, Blast, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_BGLOVE: u8 = 0x45;
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::BOMB_GLOVE, T_BGLOVE)];
pub const BLAST: Blast = Blast { r: 4.5, fireball: false, ground: true, smoke: 0.8 };

/// The rows (knobs `bglove_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| vec![WfxRow { src: Src::Point(T_BGLOVE), look: look_blast::bomb("bglove", "bomb glove bomb", FIRE, BLAST, true), hide: false }])
}

#[cfg(test)]
mod tests {
	use super::*;

	/// [b133 WA] One row, smaller than the Gravity Bomb, fire burst kept.
	#[test]
	fn bglove_row() {
		assert_eq!(rows().len(), 1);
		assert!(BLAST.r < crate::wfx_gbomb::GBOMB.r && !BLAST.fireball);
	}
}
