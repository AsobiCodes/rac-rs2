//! [PC] [b133 WA] Hoverbomb Gun / Tetrabomb Gun weapon effects (engine viewer/wfx look_blast.rs `mine`; points: wfx_shells.rs).
//! Retail [C fx_shots.rs b48 Y1, wfx\INVENTORY_RC2.md run_hover]: mines of class 0x5d8 (1 per Hoverbomb shot, 5 per Tetrabomb shot;
//! they hover and roam), each leaving a slow black smoke column (type 23 tex 0x0a rgb 000, life 72..98) and going where a type-97
//! blast of 4 colours is born within 3 m (fire burst: fx_shots.rs zone, reach 3.5 m). The kit adds a pulsing red core, a halo, a flat
//! proximity ring of 3 m round the mine, a small red light, an arming flash, and at the blast a flash, rings, sparks and smoke.
use rac_engine::viewer::wfx::look_blast::{self, Blast, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_HOVER: u8 = 0x44;
pub const SHOTS: &[(u16, u8)] = &[(crate::fx_shots::HOVERBOMB, T_HOVER)];
pub const BLAST: Blast = Blast { r: 3.5, fireball: false, ground: true, smoke: 0.6 };
/// The mine's core colour and its proximity ring (m) [C: the blast is born within 3 m, b48 Y1].
pub const CORE: [f32; 3] = [1.0, 0.25, 0.15];
pub const RING: f32 = 3.0;

/// The rows (knobs `hover_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| vec![WfxRow { src: Src::Point(T_HOVER), look: rac_engine::viewer::wfx::look_signature::hover(look_blast::mine("hover", "hoverbomb mine", CORE, FIRE, BLAST, RING), "hover"), hide: false }])
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::{Kind, When};

	/// [b133 WA] The mine glows (core + light + ring) while it lives; its blast keeps the fire-burst zone.
	#[test]
	fn hover_row() {
		let look = rows()[0].look;
		assert!(look.parts.iter().any(|p| p.when == When::Live && matches!(p.kind, Kind::Light { .. })));
		assert!(look.parts.iter().any(|p| p.when == When::Live && p.kind == Kind::Decal));
		assert_eq!(crate::fx_shots::of([(1, crate::fx_shots::HOVERBOMB, [0.0; 3])].into_iter()).zones.len(), 1);
	}
}
