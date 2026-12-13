//! [PC] [b133 WA] Minirocket Tube / Megarocket Cannon weapon effects (engine viewer/wfx look_blast.rs `rocket`; points: wfx_shells.rs).
//! Retail [C fx_shots.rs, wfx\INVENTORY_RC2.md run_minirocket, b48 Y1]: both fire rocket moby 0x5da (Megarocket item 69 the same class;
//! ~58 fields of flight, accelerating); the game draws a grey smoke trail (type 44 tex 0x0a in two alphas, life 36) and an exhaust
//! ribbon (type 19), the blast = type 97 in 4 colours (fire burst: fx_shots.rs zone) and the rocket light (fx_rows.rs `SHOTS`
//! `TAG_ROCKET`). So the kit adds: a flickering flame core, a hot exhaust streak (no smoke ribbon: the game's smoke stays), a launch
//! flash with sparks, and at the blast a flash, a shock ring, sparks, debris and smoke (no fireball, no light while flying).
use rac_engine::viewer::wfx::look_blast::{self, Blast, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_ROCKET: u8 = 0x42;
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::MINIROCKET, T_ROCKET)];
pub const BLAST: Blast = Blast { r: 4.0, fireball: false, ground: false, smoke: 0.6 };

/// The rows (knobs `rocket_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| vec![WfxRow { src: Src::Point(T_ROCKET), look: look_blast::rocket("rocket", "minirocket", FIRE, BLAST, false), hide: false }])
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::{Kind, When};

	/// [b133 WA] The rocket keeps fx_shots' light and fire burst: no live light, no fireball, and no smoke ribbon over the game's own.
	#[test]
	fn rocket_row_adds_no_second_light_or_smoke() {
		let look = rows()[0].look;
		assert!(!look.parts.iter().any(|p| p.when == When::Live && (matches!(p.kind, Kind::Light { .. }) || !p.additive)));
		assert!(!BLAST.fireball);
		assert_eq!(crate::fx_shots::of([(1, crate::fx_shots::MINIROCKET, [0.0; 3])].into_iter()).points.len(), 1, "the rocket light stays");
	}
}
