//! [PC] [b133 WA] Seeker Gun / HK22 Gun weapon effects (engine viewer/wfx look_blast.rs `rocket`; points: wfx_shells.rs).
//! Retail [C fx_shots.rs b47 X1c, wfx\INVENTORY_RC2.md run_seeker]: missile moby 0xd01 (3 alive, one shot per 25 fields, hovers then
//! homes, accelerating 0.9 -> 13 per field); its trail = dark-orange type 23 smoke puffs (life 7), its blast = an enemy-type 97 (fire
//! burst: fx_shots.rs zone), its light = the rocket light. HK22 (item 67) [I] fires the same class. The kit adds a hotter, smaller flame
//! core, an exhaust streak, a launch flash, and a smaller blast (flash, ring, sparks, debris, a little smoke).
use rac_engine::viewer::wfx::look_blast::{self, Blast, Tint, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_SEEKER: u8 = 0x43;
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::SEEKER, T_SEEKER)];
pub const BLAST: Blast = Blast { r: 3.0, fireball: false, ground: false, smoke: 0.4 };
/// Hotter (more yellow) than the rocket.
pub const TINT: Tint = Tint { core: [1.0, 0.92, 0.75], glow: [1.0, 0.62, 0.2], ..FIRE };

/// The rows (knobs `seeker_*`; default flame 0.55 m).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| vec![WfxRow { src: Src::Point(T_SEEKER), look: look_blast::rocket("seeker", "seeker missile", TINT, BLAST, false), hide: false }])
}

#[cfg(test)]
mod tests {
	use super::*;

	/// [b133 WA] One row, a smaller blast than the Minirocket's, and the missile keeps its fire-burst zone.
	#[test]
	fn seeker_row() {
		assert_eq!(rows().len(), 1);
		assert!(BLAST.r < crate::wfx_rocket::BLAST.r);
		assert_eq!(crate::fx_shots::of([(1, crate::fx_shots::SEEKER, [0.0; 3])].into_iter()).zones.len(), 1);
	}
}
