//! [PC] b133 WB: Sheepinator weapon effect (engine kit, look viewer/wfx/look_energy.rs `shock`).
//! Facts [C b126 run_sheep, wfx\INVENTORY_RC2.md]: held class 0xa5d (Black Sheepinator 0xead); when an enemy turns into a sheep the pool
//! gets type 53 tex 0x53 sprites (3 0 0 x 32, 10 slots, life 24, size 275000: the poof ring). No other effect of its own.
//! Enhanced: on each poof sprite's birth a soft pink-white shock ring, a star, round sparkles and a short light; the poof stays retail.
use crate::wfx_guns::{knob, SPARKLE};
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::sync::OnceLock;

/// The poof's texture (type 53 as the energy sparkle, another texture).
pub const POOF_TEX: u8 = 0x53;

const TINT: EnergyTint = EnergyTint { core: [1.0, 0.95, 0.98], glow: [1.0, 0.55, 0.8], spark: [1.0, 0.8, 0.9] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("sheep_on", 1.0) == 0.0 {
			return Vec::new();
		}
		// 10 poof slots are born at once: a smaller ring and fewer sparkles each than the Blitz Cannon's one flash (`sheep_*` knobs).
		vec![WfxRow { src: Src::Sprite { ty: SPARKLE, tex: Some(POOF_TEX), hue: Hue::Any }, look: rac_engine::viewer::wfx::look_signature::sheep(look_energy::shock_sized("sheep", "sheepinator poof", TINT, 1.2, 3.0), "sheep"), hide: false }]
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn sheep_row_takes_the_poof_texture_only() {
		let r = rows();
		assert!(rac_engine::viewer::wfx::rows::find_sprite(r, SPARKLE, Some(POOF_TEX), [0.75, 0.0, 0.0]).is_some());
		assert!(rac_engine::viewer::wfx::rows::find_sprite(r, SPARKLE, Some(0x32), [0.75, 0.0, 0.0]).is_none(), "the energy sparkle is the crackle's");
	}
}
