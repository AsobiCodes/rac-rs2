//! [PC] b134 W4: weapon effects for the five R&C2 weapons W3 left without a source (engine looks viewer/wfx/look_unit.rs and
//! look_energy.rs). Facts [C b134 W4 runs, exe b133, fg1 0316 with each weapon crafted into its OWN slot (slot = base item id;
//! b134\W4\probe.ps1, walk4.py, recdump.py; notes rac2/notes_wfx_w3.md "W4")]:
//! - Chopper (slot / item 22, held 0x879): a throw spawns three records of class 0x87a ~0.5 m apart; the lead has draw alpha
//!   (+0x23) 0x80, the two behind it 0x30 / 0x17 (the game's ghost trail). Ammo drops by one per throw.
//! - Synthenoid (slot 31): the deployed units are class 0xcbb (3..4 at once, they fly to the enemies).
//! - Shield Charger (slot 45, held glove 0xa5c, hand record r 0.35): a press spawns a class 0xd01 record at the hero's hand for
//!   ~40..70 fields; the bubble itself is NOT a moby record (no record in the table or the scene list holds it) [C]: it outlives
//!   the 0xd01 record (seen at field 200, 80 fields after the press). Enhanced: a charge pulse at the press only.
//! - Clank Zapper (slot 9): while it zaps, a class 0xed8 record (slot byte 1) stands at Clank's place of the zap's start; its
//!   pvars (+0x68) hold the target moby pointer (+0xc), the target point (+0x30, the target + 0.5 m) and the arc's start at
//!   Clank (+0x60, follows the hero), each start with w (+0x3c / +0x6c) = 1.0 once the arc is drawn.
//! - Walloper (slot 53, held 0xb4): no record of its own; a swing spawns the hero's ghost trail: class 0 records with draw
//!   alpha 0x30 / 0x17 / 0x0c next to the hero for ~10 fields, while the held 0xb4 swings ~3 m forward.
//! Only RAM reads; nothing retail is hidden (every row `hide` false). Point tags 0x70..0x75.
use crate::scene::Moby;
use crate::wfx_guns::{self as guns, knob, shots};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::{self, EnergyTint};
use rac_engine::viewer::wfx::look_unit;
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::{Mutex, OnceLock};

pub const T_CHOP: u8 = 0x70;
pub const T_SYNTH: u8 = 0x71;
pub const T_SHIELD: u8 = 0x72;
pub const T_ZAP_ARC: u8 = 0x73;
pub const T_ZAP_HIT: u8 = 0x74;
pub const T_WALLOP: u8 = 0x75;
/// [b135 W3] The Multi-Star's stars (the Chopper's class 0x87a records while the held weapon is a Multi-Star) and the Kilonoid's units
/// (the Synthenoid's class 0xcbb records while the held weapon is a Kilonoid) [C b135\W3\runs\run_multistar / run_kilonoid, exe b134].
pub const T_MSTAR: u8 = 0x76;
pub const T_KILO: u8 = 0x77;

pub const CHOP_BLADE: u16 = 0x87a;
pub const SYNTHENOID: u16 = 0xcbb;
pub const SHIELD_PRESS: u16 = 0xd01;
/// Held Shield Charger / Tesla Barrier (ground_src.rs SHIELD, item record +0x14).
pub const SHIELD_HELD: [u16; 2] = [0xa5c, 0x1192];
pub const ZAP: u16 = 0xed8;
pub const WALLOPER: [u16; 1] = [0xb4];
/// The held Multi-Star (item 65 / 83 / 84, class 0xaf6) and Kilonoid (item 61 / 93 / 94, class 0xb02).
pub const MULTI_STAR_HELD: u16 = 0xaf6;
pub const KILONOID_HELD: u16 = 0xb02;
/// The draw alpha byte of a moby record; a ghost-trail copy is under 0x80.
const ALPHA: u32 = 0x23;
const FULL: u8 = 0x80;

const BLADE: EnergyTint = EnergyTint { core: [1.0, 0.97, 0.9], glow: [1.0, 0.6, 0.2], spark: [1.0, 0.85, 0.5] };
const SYNTH: EnergyTint = EnergyTint { core: [0.95, 0.9, 1.0], glow: [0.65, 0.35, 1.0], spark: [0.85, 0.7, 1.0] };
const SHIELD: EnergyTint = EnergyTint { core: [0.9, 0.97, 1.0], glow: [0.35, 0.65, 1.0], spark: [0.7, 0.9, 1.0] };
const ZAPPER: EnergyTint = EnergyTint { core: [0.92, 1.0, 0.9], glow: [0.35, 1.0, 0.35], spark: [0.7, 1.0, 0.6] };
/// Cool white-blue stars (the Chopper's blades are orange).
const MSTAR: EnergyTint = EnergyTint { core: [0.95, 0.98, 1.0], glow: [0.3, 0.75, 1.0], spark: [0.75, 0.92, 1.0] };
/// Hot red-orange units: the Kilonoid's blast is the fire kind.
const KILO: EnergyTint = EnergyTint { core: [1.0, 0.93, 0.8], glow: [1.0, 0.4, 0.12], spark: [1.0, 0.7, 0.3] };
const WALLOP: EnergyTint = EnergyTint { core: [1.0, 0.95, 0.85], glow: [1.0, 0.55, 0.15], spark: [1.0, 0.8, 0.4] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v = Vec::new();
		let mut row = |on: &str, tag, look| {
			if knob(on, 1.0) != 0.0 {
				v.push(WfxRow { src: Src::Point(tag), look, hide: false });
			}
		};
		row("chop_on", T_CHOP, look_unit::blade("chop", "chopper blade", BLADE));
		row("synth_on", T_SYNTH, rac_engine::viewer::wfx::look_signature::synth(look_unit::drone("synth", "synthenoid", SYNTH, 0.7), "synth"));
		row("shieldc_on", T_SHIELD, look_unit::pulse("shieldc", "shield charger pulse", SHIELD, 4.0));
		row("zapper_on", T_ZAP_ARC, rac_engine::viewer::wfx::look_arc::arc("zapper_arc", "clank zapper arc", guns::arc_tint(ZAPPER)) /* [b137 G] R67: lit along the arc */);
		row("zapper_on", T_ZAP_HIT, look_energy::hit("zapper", "clank zapper target", ZAPPER));
		row("mstar_on", T_MSTAR, look_unit::blade("mstar", "multi-star", MSTAR));
		row("kilo_on", T_KILO, look_unit::drone("kilo", "kilonoid", KILO, 0.9));
		row("r2wallop_on", T_WALLOP, look_unit::pulse("r2wallop", "walloper swing", WALLOP, 3.0));
		v
	})
}

fn rd(ram: &[u8], a: u32) -> Option<u32> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn rd_f(ram: &[u8], a: u32) -> Option<f32> {
	rd(ram, a).map(f32::from_bits).filter(|v| v.is_finite() && v.abs() < 1.0e6)
}

fn rd_v(ram: &[u8], a: u32) -> Option<[f32; 3]> {
	Some([rd_f(ram, a)?, rd_f(ram, a + 4)?, rd_f(ram, a + 8)?])
}

fn alpha(ram: &[u8], rec: u32) -> u8 {
	ram.get(((rec & 0x01ff_ffff) + ALPHA) as usize).copied().unwrap_or(0)
}

fn pt(tag: u8, id: u32, pos: [f32; 3], to: Option<[f32; 3]>) -> WfxPoint {
	WfxPoint { tag, id, pos, to, rgb: None, normal: None }
}

/// The Clank Zapper's arc of a 0xed8 record: (start at Clank, target point), once the game draws it (start w = 1.0) and no
/// farther than `zapper_reach` m.
pub fn zap_arc(ram: &[u8], rec: u32) -> Option<([f32; 3], [f32; 3])> {
	let pv = rd(ram, rec.wrapping_add(0x68)).filter(|&p| p & 0x01ff_ffff != 0)?;
	if rd_f(ram, pv + 0x6c)? != 1.0 {
		return None;
	}
	let (from, to) = (rd_v(ram, pv + 0x60)?, rd_v(ram, pv + 0x30)?);
	let d = guns::dist(from, to);
	(d > 0.2 && d <= knob("zapper_reach", 30.0)).then_some((from, to))
}

/// Walloper swing state: (swing id = the field its ghosts first showed, last field with ghosts).
static SWING: Mutex<Option<(u64, u64)>> = Mutex::new(None);

pub fn reset() {
	*SWING.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The swing id of this field: ghosts now and in the field before = the same swing.
fn swing_id(field: u64, ghosts: bool) -> Option<u32> {
	let mut g = SWING.lock().unwrap_or_else(|e| e.into_inner());
	if !ghosts {
		return None;
	}
	let id = match *g {
		Some((id, last)) if field <= last + 2 && field >= last => id,
		_ => field,
	};
	*g = Some((id, field));
	Some(id as u32)
}

/// Game thread, once a field (wfx_more.rs `points`).
pub fn points(field: u64, ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	let held_shield = !shots(ram, mobies, &SHIELD_HELD).is_empty();
	let (mstar, kilo) = (!shots(ram, mobies, &[MULTI_STAR_HELD]).is_empty(), !shots(ram, mobies, &[KILONOID_HELD]).is_empty());
	for (rec, pos) in shots(ram, mobies, &[CHOP_BLADE, SYNTHENOID, SHIELD_PRESS, ZAP]) {
		match guns::class_of(ram, rec) {
			CHOP_BLADE if alpha(ram, rec) >= FULL => out.push(pt(if mstar { T_MSTAR } else { T_CHOP }, rec, pos, None)),
			SYNTHENOID => out.push(pt(if kilo { T_KILO } else { T_SYNTH }, rec, [pos[0], pos[1], pos[2] + knob("synth_up", 0.3)], None)),
			SHIELD_PRESS if held_shield => out.push(pt(T_SHIELD, rec, [pos[0], pos[1], pos[2] + knob("shieldc_up", 0.4)], None)),
			ZAP => {
				if let Some((from, to)) = zap_arc(ram, rec) {
					let (n, segs) = (knob("zapper_arcs", 2.0).clamp(1.0, 4.0) as u32, knob("zapper_segs", 6.0).clamp(1.0, 16.0) as u32);
					for (id, a, b) in crate::wfx_tesla::arcs(from, to, field, n, segs) {
						out.push(pt(T_ZAP_ARC, zap_id(rec, id), a, Some(b))); // [b135 W2] ids per record
					}
					out.push(pt(T_ZAP_HIT, rec, to, None));
				}
			}
			_ => {}
		}
	}
	let Some(fist) = guns::held(ram, mobies, &WALLOPER) else {
		swing_id(field, false);
		return;
	};
	let near = knob("r2wallop_near", 4.0);
	let ghosts = shots(ram, mobies, &[0]).iter().any(|&(rec, p)| (1..FULL).contains(&alpha(ram, rec)) && guns::dist(p, fist) <= near);
	if let Some(id) = swing_id(field, ghosts) {
		out.push(pt(T_WALLOP, id, fist, None));
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::find_point;

	fn put(ram: &mut [u8], a: u32, v: u32) {
		ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
	}

	fn put_v(ram: &mut [u8], a: u32, v: [f32; 3], w: f32) {
		for (k, x) in v.iter().chain([w].iter()).enumerate() {
			put(ram, a + 4 * k as u32, x.to_bits());
		}
	}

	/// [b134 W4] Every W4 weapon has its row; no moby table gives no points.
	#[test]
	fn w4_rows_and_no_points_without_a_table() {
		let r = rows();
		for t in [T_CHOP, T_SYNTH, T_SHIELD, T_ZAP_ARC, T_ZAP_HIT, T_WALLOP, T_MSTAR, T_KILO] {
			assert!(find_point(r, t).is_some(), "row for tag {t:#x}");
		}
		reset();
		let mut out = Vec::new();
		points(5, &[0u8; 0x400], &[], &mut out);
		assert!(out.is_empty());
	}

	/// [b134 W4] The zap arc is read from the 0xed8 record's pvars only once the game draws it (w = 1.0) and within reach.
	#[test]
	fn zap_arc_reads_start_and_target_from_the_pvars() {
		let mut ram = vec![0u8; 0x2000];
		let (rec, pv) = (0x100u32, 0x1000u32);
		put(&mut ram, rec + 0x68, pv);
		put_v(&mut ram, pv + 0x30, [428.06, 330.51, 201.81], 0.0);
		put_v(&mut ram, pv + 0x60, [426.6, 321.92, 201.97], 0.0);
		assert_eq!(zap_arc(&ram, rec), None, "not drawn yet");
		put_v(&mut ram, pv + 0x60, [426.6, 321.92, 201.97], 1.0);
		assert_eq!(zap_arc(&ram, rec), Some(([426.6, 321.92, 201.97], [428.06, 330.51, 201.81])));
		put_v(&mut ram, pv + 0x30, [900.0, 330.51, 201.81], 0.0);
		assert_eq!(zap_arc(&ram, rec), None, "too far: a stale read");
		put(&mut ram, rec + 0x68, 0);
		assert_eq!(zap_arc(&ram, rec), None, "no pvars");
	}

	/// [b134 W4] A Walloper swing keeps one id while its ghosts last and a later swing gets a new one.
	#[test]
	fn walloper_swing_ids() {
		reset();
		assert_eq!(swing_id(100, false), None);
		assert_eq!(swing_id(101, true), Some(101));
		assert_eq!(swing_id(102, true), Some(101));
		assert_eq!(swing_id(104, true), Some(101), "a missed field is the same swing");
		assert_eq!(swing_id(105, false), None);
		assert_eq!(swing_id(120, true), Some(120));
		reset();
	}
}

/// [b135 W2] An arc segment id of the Zapper record `rec` (`wfx_tesla::arcs` ids = `j * 64 + k` are the same for every record):
/// two records at once keep their own arcs.
fn zap_id(rec: u32, id: u32) -> u32 {
	((rec >> 4) << 10) | (id & 0x3ff)
}

#[cfg(test)]
mod zap_id_tests {
	use super::*;

	#[test]
	fn two_zapper_records_never_share_an_arc_id() {
		let ids = |rec| (0..2u32).flat_map(move |j| (0..16u32).map(move |k| zap_id(rec, j * 64 + k))).collect::<std::collections::HashSet<_>>();
		assert!(ids(0x1234560).is_disjoint(&ids(0x1234660)));
		assert_eq!(ids(0x1234560).len(), 32);
	}
}

#[cfg(test)]
mod variant_tests {
	use super::*;

	fn moby(ram: &mut [u8], addr: u32, class: u16, pos: [f32; 3]) -> Moby {
		ram[(addr + 0xaa) as usize..(addr + 0xac) as usize].copy_from_slice(&class.to_le_bytes());
		ram[(addr + ALPHA) as usize] = 0x80;
		Moby { key: 0, addr, pos, rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], scale: 1.0, mask: 0, pose: None, light: ([0; 3], 0), tint: None, alpha: 0x80, additive: false, late: false, cut: None }
	}

	/// [b135 W3] The Chopper's blades take the Multi-Star's row only while a Multi-Star is held; the Synthenoid's units the Kilonoid's
	/// only while a Kilonoid is held.
	#[test]
	fn a_held_multi_star_or_kilonoid_picks_its_row() {
		let tags = |held: Option<u16>| {
			let mut ram = vec![0u8; 0x4000];
			let mut m = vec![moby(&mut ram, 0x1000, CHOP_BLADE, [1.0, 2.0, 3.0]), moby(&mut ram, 0x1100, SYNTHENOID, [4.0, 5.0, 6.0])];
			if let Some(h) = held {
				m.push(moby(&mut ram, 0x1200, h, [0.0; 3]));
			}
			reset();
			let mut out = Vec::new();
			points(5, &ram, &m, &mut out);
			let mut t: Vec<u8> = out.iter().map(|p| p.tag).collect();
			t.sort();
			t
		};
		assert_eq!(tags(None), vec![T_CHOP, T_SYNTH]);
		assert_eq!(tags(Some(MULTI_STAR_HELD)), vec![T_SYNTH, T_MSTAR]);
		assert_eq!(tags(Some(KILONOID_HELD)), vec![T_CHOP, T_KILO]);
	}
}
