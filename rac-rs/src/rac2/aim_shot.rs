//! [b58 R] Reticle aiming (ledger R16, GitHub rac-rs2#2; R&C1's strafe-mode crosshair, `rac1/retail/aim.rs`): while the strafe aim is
//! held (RMB / R2: `modcam_ui::Input::aim`) with the Modern camera and Strafe aiming on, the weapons below shoot at the point under
//! the circle at the screen centre (`aim_point`, drawn by `aim_reticle`). Button released, Strafe aiming off, Camera Classic, menus,
//! cutscenes (the follow camera not running) or `RAC2_AIM=0`: `active()` is false, every hook returns at once and retail runs
//! untouched (byte-identical).
//!
//! ONE MECHANISM, per weapon only data [C notes_aim.md]: R&C2's weapons take their direction from the hero's aim vector 0x18a600
//! (hero struct 0x189ea0 + 0x760, the same address on every level), written each field by the hero update from his frame. The straight
//! shots' spawn functions pick, in this order: the lock target a2 (!= 0: fly at it), the auto-aim (word 0x18b3a0 != 0: the cone search
//! 0x3828c8, which starts from 0x18a600 too), else speed x 0x18a600. The thrown ones pass 0x18a600 to their target search and throw.
//! So one wrapper (`window`) runs a weapon's own retail function with the aim vector replaced for the duration of that one call:
//! - `Kind::Straight` (a0 = the muzzle point): 0x18a600 = unit(aim point - muzzle), 0x18b3a0 = 0, a2 = 0: retail's own last branch
//!   then flies the bolt exactly through the circle's point; speed and life (= range) stay retail's.
//! - `Kind::Lobbed`: 0x18a600 = the level heading from the hero to the aim point: retail's own target search and throw run along the
//!   circle's line with retail's reach (11.06 m for the Gravity Bomb), as R&C1 treats its thrown weapons.
//! The words are put back after the call where retail left the written value (a write of retail's own stays). The functions are bound
//! by code words (`ee_oracle::hs_reloc`, spec made by `scratch_rc2_b42\b58\R\mkspec2.py` / `mkspec3.py` from 17 level dumps, one hash).
//!
//! ON BY DEFAULT since b59 R stage 2 (3 weapons proven in pictures, RAM hash with the aim not held equal to build 58 on states 0011 and
//! 0316): [b60 R] the Options row Reticle aiming (default On; `modern_rows_aim`), `RAC2_AIM=0` / `1` overrides it. It acts only with the Modern camera and Aiming = Raised (Strafe aiming) while RMB / R2 is held.
//! Covered (`COVERED_ITEMS`): the Lancer (bolt class 0xbfe, spawn Aranos 0x3e6400, `b58\R\runs\p3_lancer`), the Heavy Lancer (its
//! second bolt spawn, class 0xc89, Aranos 0x423e08, `b59\R\runs\hl_P1` vs build 57's `hl_Pb57`) and the Pulse Rifle (through
//! `aim_hero`'s vector, `b59\R\runs\pr_P1` vs `pr_Pb58`). [b139 AM] The Blitz Gun (26), the Minirocket Tube (27) and the Gravity Bomb
//! (42) are covered too, through the hero frame rows (`aim_frame`, `aim_hero::tilt_frame`): the Blitz volley and the Gravity Bomb arc are
//! built from the rows 0x18a5d0.. and follow the reticle pitch (pictures `b139\AM\s_bz.jpg` / `s_gb.jpg`); the Minirocket copies the vector
//! 0x18a600 but homes on a target inside its search cone (notes_aim.md "Build 139 AM2"). Seeker and the rest keep retail's aim. The Gravity
//! Bomb thrower hook (Aranos 0x3f2840) is NOT registered: the window changed nothing in the game (the rows do).

use crate::aim_point;
use crate::modcam_pose::V3;
use ee_oracle::cpu::Cpu;
use ee_oracle::hs_reloc::{Reloc, RelocHand};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::OnceLock;

/// The hero's aim vector (vec4; w = 0) [C].
pub const AIM_VEC: u32 = 0x18a600;
/// The auto-aim switch of the straight shots [C: Lancer spawn `lw 0x1500(hero)`].
pub const AUTO_AIM: u32 = 0x18b3a0;
/// The item in hand [C]: 0x1e Lancer, 0x2a Gravity Bomb.
pub const ITEM: u32 = 0x18c184;
/// [b59 R] Weapon slots (word 0x18c184; an upgrade keeps its slot) that show the circle and get the aim vector of `aim_hero`
/// (names: `rac2\tools\fxweap.py`). Only weapons seen going through the circle in a find-out run where retail's aim went elsewhere
/// (`b59\handoff_R.md` STAGE 2): 23 Pulse Rifle (`b59\R\runs\pr_P1` vs `pr_Pb58`), 30 Lancer / Heavy Lancer (`b58\R\runs\p3_lancer`,
/// `b59\R\runs\hl_P1` vs `hl_Pb57`). Out, seen NOT following: 24 Seeker Gun (climbs to the circle's height, passes beside it, homes),
/// 26 Blitz Gun (pictures as build 58's), 27 Minirocket Tube (as build 58's), 42 Gravity Bomb (retail's landing marker, as build 58's).
/// Out, never run: 22 Chopper, 28 Plasma Coil, 29 Lava Gun, 37 Bouncer, 44 RYNO II.
/// [b139 AM] + 26 Blitz Gun, 27 Minirocket Tube, 42 Gravity Bomb: their direction comes from the hero frame rows (`aim_frame`).
pub const COVERED_ITEMS: [u32; 6] = [23, 24, 26, 27, 30, 42];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
	Straight,
	Lobbed,
}

const LANCER: &str = "reloc aim_lancer entry 0x3e6400 len 0x390\nmhash 0x668fdcda67792b67\nmask 0x40 0x3ffffff\nmask 0x7c 0xffff\nmask 0x84 0xffff\nmask 0x8c 0xffff\nmask 0x9c 0xffff\nmask 0xa0 0xffff\nmask 0xa8 0xffff\nmask 0xcc 0x3ffffff\nmask 0xec 0x3ffffff\nmask 0x108 0x3ffffff\nmask 0x118 0x3ffffff\nmask 0x128 0x3ffffff\nmask 0x13c 0x3ffffff\nmask 0x14c 0x3ffffff\nmask 0x180 0x3ffffff\nmask 0x198 0x3ffffff\nmask 0x1b0 0x3ffffff\nmask 0x1c8 0x3ffffff\nmask 0x1d4 0x3ffffff\nmask 0x218 0x3ffffff\nmask 0x254 0x3ffffff\nmask 0x26c 0x3ffffff\nmask 0x284 0x3ffffff\nmask 0x28c 0x3ffffff\nmask 0x294 0x3ffffff\nmask 0x29c 0x3ffffff\nmask 0x2a4 0x3ffffff\nmask 0x2ac 0x3ffffff\nmask 0x2b4 0x3ffffff\nmask 0x2d4 0x3ffffff\nmask 0x2e0 0xffff\nmask 0x2e4 0x3ffffff\nmask 0x300 0xffff\nmask 0x304 0xffff\nmask 0x308 0xffff\nmask 0x31c 0xffff\nmask 0x320 0xffff\nmask 0x334 0x3ffffff\nmask 0x33c 0xffff\nmask 0x344 0xffff\nmask 0x348 0x3ffffff\nmask 0x350 0x3ffffff\n";
const LANCER2: &str = "reloc aim_lancer2 entry 0x423e08 len 0x320\nmhash 0xbcc8c530f736a2cc\nmask 0x38 0x3ffffff\nmask 0x6c 0xffff\nmask 0x80 0xffff\nmask 0x84 0xffff\nmask 0x88 0xffff\nmask 0x90 0xffff\nmask 0x94 0xffff\nmask 0xc0 0x3ffffff\nmask 0xe0 0x3ffffff\nmask 0xfc 0x3ffffff\nmask 0x10c 0x3ffffff\nmask 0x11c 0x3ffffff\nmask 0x130 0x3ffffff\nmask 0x140 0x3ffffff\nmask 0x174 0x3ffffff\nmask 0x188 0x3ffffff\nmask 0x1b4 0x3ffffff\nmask 0x1c4 0x3ffffff\nmask 0x1d4 0xffff\nmask 0x204 0x3ffffff\nmask 0x248 0x3ffffff\nmask 0x254 0xffff\nmask 0x258 0x3ffffff\nmask 0x274 0xffff\nmask 0x278 0xffff\nmask 0x27c 0xffff\nmask 0x290 0xffff\nmask 0x294 0xffff\nmask 0x2a4 0xffff\nmask 0x2c0 0x3ffffff\nmask 0x2d4 0xffff\nmask 0x2dc 0x3ffffff\nmask 0x2e0 0xffff\nmask 0x2e4 0x3ffffff\n";
/// Stage 3: not registered (the window on the thrower update did not move the throw: `COVERED_ITEMS`); kept for the next try.
#[cfg_attr(not(test), allow(dead_code))]
const GBOMB: &str = "reloc aim_gbomb entry 0x3f2840 len 0x424
mhash 0x28d77d37d2d29904
mask 0x38 0x3ffffff
mask 0x6c 0x3ffffff
mask 0x7c 0xffff
mask 0xa0 0xffff
mask 0xa4 0x3ffffff
mask 0xb0 0xffff
mask 0xd0 0xffff
mask 0xe8 0xffff
mask 0xec 0x3ffffff
mask 0x158 0xffff
mask 0x184 0x3ffffff
mask 0x190 0xffff
mask 0x198 0xffff
mask 0x1a0 0xffff
mask 0x1a4 0xffff
mask 0x1b0 0xffff
mask 0x1b4 0xffff
mask 0x1c4 0xffff
mask 0x1cc 0x3ffffff
mask 0x1d0 0xffff
mask 0x1d4 0xffff
mask 0x1f4 0x3ffffff
mask 0x210 0xffff
mask 0x230 0xffff
mask 0x238 0xffff
mask 0x244 0x3ffffff
mask 0x278 0xffff
mask 0x298 0xffff
mask 0x2a8 0x3ffffff
mask 0x2b8 0x3ffffff
mask 0x2bc 0xffff
mask 0x2c0 0xffff
mask 0x2c4 0x3ffffff
mask 0x2c8 0xffff
mask 0x2e0 0x3ffffff
mask 0x2f0 0x3ffffff
mask 0x300 0x3ffffff
mask 0x310 0xffff
mask 0x314 0xffff
mask 0x318 0xffff
mask 0x358 0xffff
mask 0x364 0xffff
mask 0x370 0x3ffffff
mask 0x37c 0xffff
mask 0x380 0xffff
mask 0x384 0xffff
mask 0x39c 0x3ffffff
mask 0x3c4 0x3ffffff
mask 0x3dc 0x3ffffff
mask 0x3e4 0xffff
mask 0x3ec 0x3ffffff
mask 0x3f0 0xffff
";

/// Instructions the hand adds to the count (the wrapped retail function counts its own).
const EST: u64 = 200;

macro_rules! hand {
	($name:ident, $spec:expr, $kind:expr) => {{
		fn reloc() -> &'static Reloc {
			static R: OnceLock<Reloc> = OnceLock::new();
			R.get_or_init(|| Reloc::parse($spec).expect("aim spec parses"))
		}
		fn f(c: &mut Cpu) -> bool {
			window(c, $kind)
		}
		static H: RelocHand = RelocHand { name: stringify!($name), reloc, est: EST, f };
		&H
	}};
}

/// Registers the shot hooks (lib.rs `register`, before the recompiled table is built). Always registered: the switch is live.
pub fn register() {
	for h in [hand!(aim_lancer, LANCER, Kind::Straight), hand!(aim_lancer2, LANCER2, Kind::Straight)] {
		ee_oracle::rec::register_reloc_hand(h);
	}
	crate::aim_hero::register(); // [b59 R] the general hook: every covered weapon reads the vector it sets

}

/// Reticle aiming is on: `RAC2_AIM` (read once; the test override) when set, else [b60 R] the Options row "Reticle aiming"
/// (`modern_rows_aim`, key `reticle`, default On). DEFAULT ON since b59 R stage 2 (2026-11-14): Lancer, Heavy Lancer and Pulse
/// Rifle proven in pictures (shots through the circle where retail's went elsewhere); with the aim not held the game is build 58's.
pub fn env_on() -> bool {
	static ENV: OnceLock<Option<bool>> = OnceLock::new();
	ENV.get_or_init(|| env_value(std::env::var("RAC2_AIM").ok().as_deref())).unwrap_or_else(|| crate::modern_rows_aim::option_on(&crate::options::get()))
}

/// The switch's meaning: unset or empty = not set (the Options row decides), "0" = off, any other value = on.
pub fn env_value(v: Option<&str>) -> Option<bool> {
	let s = v?.trim();
	(!s.is_empty()).then(|| s != "0")
}

/// The aim is held in a state that aims: Modern camera, Strafe aiming on (row "Aiming" Raised), RMB / R2 held this field, the follow
/// camera running (no menu, cutscene, vehicle camera) and `RAC2_AIM` not 0.
pub fn active() -> bool {
	let (field, inp) = crate::modcam_ui::current();
	inp.aim && env_on() && crate::modcam_ui::modern() && crate::options::get().strafe_on() && crate::modcam_hand::follow_ran_recently(field)
}

/// The circle is shown (render thread): set by `after_field` from the newest field.
static SHOW: AtomicBool = AtomicBool::new(false);
/// [b103 A] Where the circle is drawn: offset from the picture centre in half picture heights (`aim_line::offset`; f32 bits x | y << 32).
static OFFSET: AtomicU64 = AtomicU64::new(0);
/// Fields with a redirected shot (log / tests).
static SHOTS: AtomicU32 = AtomicU32::new(0);

/// Game thread, after each field (host/game.rs): whether the circle is drawn: `active()` with a covered weapon in hand.
pub fn after_field(ram: &[u8]) {
	let field = crate::modcam_ui::current().0;
	// [b60 R] review R5: only where the producer hook is bound on this level (it sets the vector the covered weapons read)
	// [b103 A] every weapon: at the centre where the shot follows, at the weapon's own line where it does not, none where no line means
	// anything (`aim_line::WEAPONS`)
	let on = active() && crate::aim_hero::bound_recently(field);
	let at = match crate::aim_line::ring_of(crate::aim_hero::slot(ram)) {
		// [b127 P4] a Lock-on target: the circle on it (red), else the centre
		crate::aim_line::Ring::Centre => on.then(|| lock_ring(field, ram).unwrap_or([0.0, 0.0])),
		crate::aim_line::Ring::Line => crate::aim_line::current(field, ram).filter(|_| on),
		crate::aim_line::Ring::Off => None,
	};
	if let Some(o) = at {
		OFFSET.store(u64::from(o[0].to_bits()) | u64::from(o[1].to_bits()) << 32, Ordering::Relaxed);
	}
	SHOW.store(at.is_some(), Ordering::Relaxed);
	crate::aim_lock::set_red(at.is_some() && on && crate::aim_line::ring_of(crate::aim_hero::slot(ram)) == crate::aim_line::Ring::Centre && lock_ring(field, ram).is_some());
}

/// [b127 P4] The circle's offset on the Lock-on target of this field (or the one before), projected with the camera the field ended with.
fn lock_ring(field: u32, ram: &[u8]) -> Option<[f32; 2]> {
	let p = crate::aim_lock::locked_point(field)?;
	let (eye, fwd, up, scalar) = crate::omni_bind::camera_of(ram)?;
	crate::aim_line::offset(eye, fwd, up, scalar * rac_engine::viewer::PROJ_Y_RATIO, p)
}

pub fn show() -> bool {
	SHOW.load(Ordering::Relaxed)
}

/// [b103 A] The circle's offset from the picture centre (half picture heights, x right, y up); (0, 0) for the weapons that follow it.
pub fn offset() -> [f32; 2] {
	let w = OFFSET.load(Ordering::Relaxed);
	[f32::from_bits(w as u32), f32::from_bits((w >> 32) as u32)]
}

/// `RAC2_AIM_LOG=1`: one line per redirected shot.
pub fn log_on() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var_os("RAC2_AIM_LOG").is_some_and(|v| v != "0"))
}

/// The aim vector written for a `kind` shot from `from` at `aim` (w = 0); None when the line is degenerate (retail then aims).
pub fn aim_vector(kind: Kind, from: V3, aim: V3) -> Option<V3> {
	let d = aim_point::sub(aim, from);
	match kind {
		Kind::Straight => aim_point::unit(d),
		Kind::Lobbed => aim_point::unit([d[0], d[1], 0.0]),
	}
}

/// After the call: the old word where retail left the written one, retail's own write kept.
pub fn after<const N: usize>(old: [u32; N], new: [u32; N], now: [u32; N]) -> [u32; N] {
	std::array::from_fn(|i| if now[i] == new[i] { old[i] } else { now[i] })
}

static IN: AtomicBool = AtomicBool::new(false);
struct Guard;
impl Drop for Guard {
	fn drop(&mut self) {
		IN.store(false, Ordering::SeqCst);
	}
}

fn rd(c: &mut Cpu, a: u32) -> u32 {
	c.mem.rd32(a)
}

/// The wrapper: declines (retail runs untouched) inside its own nested call and whenever `active()` is false.
fn window(c: &mut Cpu, kind: Kind) -> bool {
	if IN.load(Ordering::SeqCst) || !active() {
		return false;
	}
	IN.store(true, Ordering::SeqCst);
	let _g = Guard;
	let entry = c.pc;
	let field = crate::modcam_ui::current().0;
	let from = match kind {
		Kind::Straight => {
			let a0 = c.g(4) as u32 & 0x01ff_ffff;
			if a0 == 0 || a0 as usize + 12 > c.mem.ram.len() {
				return false;
			}
			[0, 4, 8].map(|k| f32::from_bits(rd(c, a0 + k)))
		}
		Kind::Lobbed => {
			let a = aim_point::addrs(&c.mem.ram);
			match a.and_then(|a| crate::modcam_who::find(&c.mem.ram, a.moby)) {
				Some(w) => w.pos,
				None => return false,
			}
		}
	};
	let Some(aim) = crate::aim_lock::point(c, field) else { return false }; // [b127 P4] the lock target while Lock-on acts
	let Some(v) = aim_vector(kind, from, aim) else { return false };
	let addrs = [crate::disc_usa::va(AIM_VEC), crate::disc_usa::va(AIM_VEC) + 4, crate::disc_usa::va(AIM_VEC) + 8, crate::disc_usa::va(AUTO_AIM)];
	let old = addrs.map(|a| rd(&mut *c, a));
	let mut new = [v[0].to_bits(), v[1].to_bits(), v[2].to_bits(), old[3]];
	if kind == Kind::Straight {
		new[3] = 0;
		let t = crate::aim_lock::target(field);
		let t = if t != 0 && crate::aim_lock::lockable(&c.mem.ram, t).is_some() { t } else { 0 }; // [b128 M] RV127_B n4: still lockable at the spawn
		c.s(6, u64::from(t)); // [b127 P4] retail's own lock argument (0 = none, as before)
	}
	for (a, w) in addrs.iter().zip(new) {
		c.mem.wr32(*a, w);
	}
	c.call(entry);
	let now = addrs.map(|a| rd(&mut *c, a));
	for (a, w) in addrs.iter().zip(after(old, new, now)) {
		c.mem.wr32(*a, w);
	}
	let n = SHOTS.fetch_add(1, Ordering::Relaxed);
	if log_on() && n < 400 {
		eprintln!("rac2: aim {kind:?} field {field} entry {entry:#x} from {from:.2?} aim {aim:.2?} dir {v:.3?}");
	}
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_straight_shot_points_from_the_muzzle_at_the_aim_point() {
		let v = aim_vector(Kind::Straight, [1.0, 1.0, 1.0], [1.0, 4.0, 5.0]).unwrap();
		assert_eq!(v, [0.0, 0.6, 0.8]);
		assert!(aim_vector(Kind::Straight, [1.0; 3], [1.0; 3]).is_none(), "aim at the muzzle: retail aims");
	}

	#[test]
	fn a_lobbed_throw_keeps_the_level_heading_only() {
		let v = aim_vector(Kind::Lobbed, [0.0, 0.0, 1.0], [3.0, 4.0, -20.0]).unwrap();
		assert_eq!(v, [0.6, 0.8, 0.0]);
		assert!(aim_vector(Kind::Lobbed, [0.0; 3], [0.0, 0.0, 9.0]).is_none(), "straight up: retail aims");
	}

	#[test]
	fn reticle_aiming_env_overrides_the_option_only_when_set() {
		assert_eq!(env_value(None), None, "unset: the Options row decides (default on)");
		assert_eq!(env_value(Some("")), None);
		assert_eq!(env_value(Some(" ")), None);
		assert_eq!(env_value(Some("1")), Some(true));
		assert_eq!(env_value(Some("0")), Some(false));
		assert_eq!(env_value(Some(" 0 ")), Some(false));
	}

	#[test]
	fn the_words_go_back_unless_retail_wrote_its_own() {
		assert_eq!(after([1, 2, 3], [7, 8, 9], [7, 5, 9]), [1, 5, 3]);
	}

	#[test]
	fn every_spec_parses_with_its_length() {
		for (s, len) in [(LANCER, 0x390), (LANCER2, 0x320), (GBOMB, 0x424)] {
			assert_eq!(Reloc::parse(s).expect("parses").len, len);
		}
	}
}
