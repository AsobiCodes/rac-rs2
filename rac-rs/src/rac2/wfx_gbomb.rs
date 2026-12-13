//! [PC] [b133 WA] Gravity Bomb / Mini-Nuke weapon effects (engine viewer/wfx look_blast.rs `bomb`; points: wfx_shells.rs).
//! Retail [C fx_shots.rs, wfx\INVENTORY_RC2.md run_gbomb]: Gravity Bomb (item 42, held 0xce3) throws bomb moby 0xce4 (lobbed, ~36
//! fields, goes the field its blast appears: 175 orange type-11 sprites + type 4 + type 15 embers, 6 m [C blast moby 0xce5]); Mini-Nuke
//! (item 71, its upgrade, Mega / Ultra the same class) throws 0xc07. Both blasts already get the simulated fire burst (fx_shots.rs zone,
//! fx_rows.rs `BLAST_11`), so the kit adds no fireball: shock ring, ground ring, white-hot dome, sparks, debris, embers, smoke, a light.
use rac_engine::viewer::wfx::look_blast::{self, Blast, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_GBOMB: u8 = 0x40;
pub const T_NUKE: u8 = 0x41;
/// (moby class, point tag).
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::GRAVITY_BOMB, T_GBOMB), (crate::fx_shots::MINI_NUKE, T_NUKE)];

/// The Gravity Bomb's blast (6 m [C 0xce5]); the Mini-Nuke's [I] half as big again.
pub const GBOMB: Blast = Blast { r: 6.0, fireball: false, ground: true, smoke: 1.0 };
pub const NUKE: Blast = Blast { r: 9.0, fireball: false, ground: true, smoke: 1.4 };

/// The rows (knobs `gbomb_*`, `nuke_*`: look_blast.rs).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		vec![
			WfxRow { src: Src::Point(T_GBOMB), look: look_blast::bomb("gbomb", "gravity bomb", FIRE, GBOMB, true), hide: false },
			WfxRow { src: Src::Point(T_NUKE), look: look_blast::bomb("nuke", "mini-nuke", FIRE, NUKE, true), hide: false },
		]
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	/// [b133 WA] Both bombs have a row; the fire burst stays fx_shots' (no kit fireball), the nuke is the bigger blast.
	#[test]
	fn gbomb_rows_and_blasts() {
		assert_eq!(rows().len(), 2);
		assert!(!GBOMB.fireball && !NUKE.fireball && NUKE.r > GBOMB.r);
		assert!(crate::fx_shots::of([(1, crate::fx_shots::GRAVITY_BOMB, [0.0; 3]), (2, crate::fx_shots::MINI_NUKE, [0.0; 3])].into_iter()).zones.len() == 2, "both keep their fire burst zone");
	}
}
