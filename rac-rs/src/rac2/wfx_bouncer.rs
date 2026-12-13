//! [PC] [b133 WA] Bouncer / Heavy Bouncer weapon effects (engine viewer/wfx look_blast.rs `bomb` + `bounce`; points: wfx_shells.rs).
//! Retail [C wfx\INVENTORY_RC2.md run_bouncer, b48 Y1]: bomb moby 0xe64 (one alive ~75 fields, bouncing, rolls to rest ~16 m away and
//! goes with no pool blast of its own), bomblets 0xece [C class seen in b126 B1a; their flight not measured: ?], a grey smoke tail (type
//! 23 tex 0x0a rgb 111, life 80..96). Heavy Bouncer (item 76, held 0xe9e) [I] throws the same classes. Not a fx_shots.rs zone: no fire
//! burst, so the kit's blasts here carry their own simulated fireball (look_blast.rs, gen_blast.py). Each bounce (a fall, then a rise)
//! throws sparks (`T_BOUNCE`, wfx_shells.rs).
use rac_engine::viewer::wfx::look_blast::{self, Blast, FIRE};
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const BOMB: u16 = 0xe64;
pub const BOMBLET: u16 = 0xece;
pub const T_BOMB: u8 = 0x46;
pub const T_BOMBLET: u8 = 0x47;
pub const SHOTS: &[(u16, u8)] = &[(BOMB, T_BOMB), (BOMBLET, T_BOMBLET)];
pub const BOMB_BLAST: Blast = Blast { r: 3.0, fireball: true, ground: true, smoke: 0.5 };
pub const BOMBLET_BLAST: Blast = Blast { r: 2.0, fireball: true, ground: true, smoke: 0.3 };

/// Shots whose bounces throw sparks.
pub fn bounces(class: u16) -> bool {
	class == BOMB || class == BOMBLET
}

/// The rows (knobs `bouncer_*`, `bomblet_*`, `bounce_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		vec![
			WfxRow { src: Src::Point(T_BOMB), look: look_blast::bomb("bouncer", "bouncer bomb", FIRE, BOMB_BLAST, false), hide: false },
			WfxRow { src: Src::Point(T_BOMBLET), look: look_blast::bomb("bomblet", "bouncer bomblet", FIRE, BOMBLET_BLAST, false), hide: false },
			WfxRow { src: Src::Point(crate::wfx_shells::T_BOUNCE), look: look_blast::bounce("bounce", "bounce sparks", FIRE), hide: false },
		]
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	/// [b133 WA] No fire-burst zone for the Bouncer, so its blasts carry the kit's fireball; both classes bounce.
	#[test]
	fn bouncer_rows_carry_their_own_fireball() {
		assert!(crate::fx_shots::of([(1, BOMB, [0.0; 3]), (2, BOMBLET, [0.0; 3])].into_iter()).zones.is_empty());
		assert!(BOMB_BLAST.fireball && BOMBLET_BLAST.fireball);
		assert!(bounces(BOMB) && bounces(BOMBLET) && !bounces(crate::fx_shots::GRAVITY_BOMB));
		assert_eq!(rows().len(), 3);
	}
}
