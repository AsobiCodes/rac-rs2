//! [PC] b133 WB: Blitz Cannon weapon effects (engine kit, look viewer/wfx/look_energy.rs `shock`).
//! Facts [C, b48\handoff_Y1.md code reading, wfx\INVENTORY_RC2.md]: the Blitz Cannon's impact draws a type 85 tex 0x32 BLUE flash
//! (0x20 0x20 0x80) + type 53 blue sparkles (life 42; the shared crackle row of wfx_guns.rs) + grey type 44 puffs. The Blitz Gun's
//! (T0) flash is type 85 tex 0x32 in 4 1 1 x 32, the same as the Minirocket's explosion flash: not a gun row (left to the explosives).
//! Enhanced: on the blue flash's birth an expanding shock ring, a star flash, sparkles and a short light; the flash stays retail.
use crate::wfx_guns::knob;
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::sync::OnceLock;

/// The impact flash's type and texture.
pub const FLASH: u8 = 85;
pub const FLASH_TEX: u8 = 0x32;
/// Blue: 0x20 0x20 0x80 = 0.25 0.25 1.0 (1.0 = 0x80).
pub const BLUE: Hue = Hue::Box { lo: [0.0, 0.0, 0.6], hi: [0.55, 0.55, 1.6] };

const TINT: EnergyTint = EnergyTint { core: [0.9, 0.95, 1.0], glow: [0.35, 0.6, 1.0], spark: [0.6, 0.8, 1.0] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("blitz_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![WfxRow { src: Src::Sprite { ty: FLASH, tex: Some(FLASH_TEX), hue: BLUE }, look: look_energy::shock("blitz", "blitz cannon shock", TINT), hide: false }]
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn blitz_row_takes_only_the_blue_flash() {
		let r = rows();
		let find = |rgb| rac_engine::viewer::wfx::rows::find_sprite(r, FLASH, Some(FLASH_TEX), rgb);
		assert!(find([0.25, 0.25, 1.0]).is_some(), "the Blitz Cannon's blue flash");
		assert!(find([1.0, 0.25, 0.25]).is_none(), "the Blitz Gun / Minirocket flash 4 1 1");
		assert!(rac_engine::viewer::wfx::rows::find_sprite(r, FLASH, Some(0x30), [0.25, 0.25, 1.0]).is_none(), "the Lancer's wall hit texture");
	}
}
