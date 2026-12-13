//! [PC] b134 W3: weapon effects for the R&C2 weapons that leave the hand as a moby (engine looks viewer/wfx/look_unit.rs).
//! Facts [C b126 B1a runs (wfx\INVENTORY_RC2.md) + b134 W3 probe runs (b134\W3\runs, fg1 0316 crafted, exe b133)]:
//! - Visibomb Gun (held 0xa3): two records leave the hand together, class 0xac (the missile [I]: drawn every redraw) and 0xb3 (drawn
//!   about every second redraw [?]), 0.9 -> 15 m per field; the game then shows the missile's own first-person view.
//! - Decoy Glove (held 0x232): decoy mobys class 0xcb, 3 alive at once, 1.1 -> 4.5 m from the hero.
//! - Spiderbot Glove (held 0x907): the remote bot class 0xb58 (80 fields in the run, 0.6 -> 4 m).
//! - Miniturret Glove (held 0xc5a): the placed turret class 0x1366 (born 137, alive to the end of the run). Its shots: not in the pool
//!   census and no shot record in the walk [?]: the turret gets a unit look only.
//! - Zodiac (held 0xec8): holding fire 30 fields charges it; about 25 fields after the release a record of class 0x139e is spawned at
//!   the hero (alive fields ~170..~200 of run_zodiac); while it lives the game draws violet lightning bolts from the hero, then a
//!   white screen flash (sheet b134\W3\zod.png).
//! Points come from the scene list and the moby table's spawned records (wfx_guns.rs `shots`), id = the record, so a unit the game did
//! not draw last frame does not "die"; its Death = the record going (Spiderbot / Visibomb blast, decoy popped, turret gone).
use crate::scene::Moby;
use crate::wfx_guns::{knob, shots};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::EnergyTint;
use rac_engine::viewer::wfx::look_unit;
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::OnceLock;

pub const T_VISI: u8 = 0x60;
pub const T_DECOY: u8 = 0x61;
pub const T_SPIDER: u8 = 0x62;
pub const T_TURRET: u8 = 0x63;
pub const T_ZOD_CHARGE: u8 = 0x64;
pub const T_ZOD_PULSE: u8 = 0x65;

pub const VISIBOMB: u16 = 0xac;
pub const DECOY: u16 = 0xcb;
pub const SPIDERBOT: u16 = 0xb58;
pub const MINITURRET: u16 = 0x1366;
pub const ZODIAC_PULSE: u16 = 0x139e;

/// (class, tag, height of the look above the record's place in m [I: the bodies' middles]).
const UNITS: &[(u16, u8, f32)] = &[(VISIBOMB, T_VISI, 0.0), (DECOY, T_DECOY, 0.9), (SPIDERBOT, T_SPIDER, 0.35), (MINITURRET, T_TURRET, 0.6)];

const FIRE: EnergyTint = EnergyTint { core: [1.0, 0.85, 0.6], glow: [1.0, 0.5, 0.15], spark: [1.0, 0.7, 0.3] };
const HOLO: EnergyTint = EnergyTint { core: [0.85, 0.97, 1.0], glow: [0.3, 0.8, 1.0], spark: [0.6, 0.95, 1.0] };
const SPIDER: EnergyTint = EnergyTint { core: [1.0, 0.95, 0.85], glow: [1.0, 0.25, 0.12], spark: [1.0, 0.6, 0.3] };
const TURRET: EnergyTint = EnergyTint { core: [1.0, 0.95, 0.8], glow: [1.0, 0.55, 0.15], spark: [1.0, 0.8, 0.4] };
const ZODIAC: EnergyTint = EnergyTint { core: [1.0, 0.9, 1.0], glow: [0.8, 0.35, 1.0], spark: [1.0, 0.6, 1.0] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v = Vec::new();
		let mut row = |on: &str, tag, look| {
			if knob(on, 1.0) != 0.0 {
				v.push(WfxRow { src: Src::Point(tag), look, hide: false });
			}
		};
		row("visi_on", T_VISI, look_unit::thruster("visi", "visibomb drone", FIRE, 2.4));
		row("decoy_on", T_DECOY, look_unit::hologram("decoy", "decoy shimmer", HOLO));
		row("spider_on", T_SPIDER, rac_engine::viewer::wfx::look_signature::spider(look_unit::drone("spider", "spiderbot", SPIDER, 1.0), "spider"));
		row("turret_on", T_TURRET, look_unit::drone("turret", "miniturret", TURRET, 1.2));
		row("zodiac_on", T_ZOD_CHARGE, rac_engine::viewer::wfx::look_signature::zodiac_charge(look_unit::charge("zodiac", "zodiac charge", ZODIAC), "zodiac"));
		row("zodiac_on", T_ZOD_PULSE, rac_engine::viewer::wfx::look_signature::zodiac_pulse(look_unit::pulse("zodiac_p", "zodiac pulse", ZODIAC, 30.0), "zodiac"));
		v
	})
}

/// A unit's point: its record's place raised by `up` m.
fn raised(tag: u8, id: u32, pos: [f32; 3], up: f32) -> WfxPoint {
	WfxPoint { tag, id, pos: [pos[0], pos[1], pos[2] + up], to: None, rgb: None, normal: None }
}

/// Game thread, once a field: one point per live unit record; the Zodiac's record twice (charge + pulse).
pub fn points(ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	let classes: Vec<u16> = UNITS.iter().map(|u| u.0).chain([ZODIAC_PULSE]).collect();
	for (rec, pos) in shots(ram, mobies, &classes) {
		let class = crate::wfx_guns::class_of(ram, rec);
		if class == ZODIAC_PULSE {
			out.push(raised(T_ZOD_CHARGE, rec, pos, knob("zodiac_up", 1.0)));
			out.push(raised(T_ZOD_PULSE, rec, pos, knob("zodiac_up", 1.0)));
		} else if let Some(&(_, tag, up)) = UNITS.iter().find(|u| u.0 == class) {
			out.push(raised(tag, rec, pos, up));
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::{find_point, Kind, When};

	/// [b134 W3] Every unit has its row, a unit point is raised to its middle, and no moby table gives no points.
	#[test]
	fn unit_records_become_points_raised_to_their_middles() {
		let r = rows();
		for t in [T_VISI, T_DECOY, T_SPIDER, T_TURRET, T_ZOD_CHARGE, T_ZOD_PULSE] {
			assert!(find_point(r, t).is_some(), "row for tag {t:#x}");
		}
		let p = raised(T_DECOY, 7, [1.0, 2.0, 3.0], 0.9);
		assert_eq!((p.pos, p.id, p.to), ([1.0, 2.0, 3.9], 7, None));
		let classes: Vec<u16> = UNITS.iter().map(|u| u.0).collect();
		assert_eq!(classes.len(), 4);
		let mut out = Vec::new();
		points(&[0u8; 0x200], &[], &mut out);
		assert!(out.is_empty(), "no table: nothing");
	}

	/// [b134 W3] The Zodiac pulse is made once at the record's birth, the charge lives on it; the units light the world; the
	/// Spiderbot / Visibomb blast where their record goes.
	#[test]
	fn unit_rows_have_their_events() {
		let r = rows();
		let look = |t| r[find_point(r, t).unwrap()].look;
		assert!(look(T_ZOD_PULSE).parts.iter().all(|p| p.when == When::Birth));
		assert!(look(T_ZOD_CHARGE).parts.iter().all(|p| p.when == When::Live));
		for t in [T_VISI, T_SPIDER, T_TURRET] {
			assert!(look(t).parts.iter().any(|p| p.when == When::Death && matches!(p.kind, Kind::Burst { .. })), "{t:#x} blasts");
			assert!(look(t).parts.iter().any(|p| p.when == When::Live && matches!(p.kind, Kind::Light { .. } | Kind::LineLight { .. })), "{t:#x} lights");
		}
	}
}
