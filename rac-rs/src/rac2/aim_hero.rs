//! [b59 R] Reticle aiming for every covered weapon through ONE hook (ledger R16): the hero's aim vector 0x18a600 is the one input every
//! R&C2 weapon reads for its direction (straight spawns, the auto-aim cone 0x3828c8 and the throwers' target search all take it,
//! `notes_aim.md`), and it is written once per field by one retail function of the hero update (the "aim producer": Aranos 0x2af750,
//! `sq` of the hero frame rows to hero+0x730.., then 0x18a600 = frame x (1,0,0)). This hook runs that function as retail does and,
//! while `aim_shot::active()` with a covered weapon in hand, then sets 0x18a600 = unit(aim point - the hero's gun height point). Every
//! weapon reading it later in the field (and before the next producer call) fires along the circle's line with retail's own speed,
//! range, reach, spread and auto-aim (the auto-aim / lock searches start from the same vector, so they pick what is near the circle).
//! In the find-out runs (b59 R stage 2) only some weapons visibly follow it (Pulse Rifle, Lancer): the Blitz Gun, Minirocket Tube and
//! Gravity Bomb fired as in build 58, the Seeker Gun climbed to the circle's height but homed beside it; so `covered` is limited to the
//! slots proven in pictures (`aim_shot::COVERED_ITEMS`). [b60 R] Writing the aim rotation too (pitch hero+0x774 / yaw +0x778, read
//! by some weapon code through 0x31bf88, `notes_aim.md`) changed none of the four in pictures (runs `b60\R\runs\x*_R1` vs `_b59`).
//! Not active: the hook declines before the call and retail runs untouched (byte-identical).
//!
//! The producer exists in two compiles (one per group of levels), both bound by code words (`ee_oracle::hs_reloc`; specs made by
//! `scratch_rc2_b42\b59\R\mkspec.py` from one bank state per level, each found at exactly one place):
//! A len 0x364 levels 0 2 3 5 6 10 22 24 25 26 (Aranos 0x2af750); B len 0x2c4 levels 1 4 7 8 9 11 12 (Oozla state 0028 0x2b0208).
//! [b60 R] Read from the disc for ALL 27 levels (`scratch_rc2_b42\b60\R\prodiso.py`, `prodiso.txt`): A also on 13..18, 20, 21, 23,
//! B also on 19; each level holds exactly one of the two at exactly one place, so these two specs bind on every level. The circle
//! is drawn only while this hook ran in the last fields (`bound_recently`).
//! The Lancer keeps its exact per-spawn hook (`aim_shot`: muzzle point, no lock): it runs inside this field's vector and puts it back.

use crate::aim_point;
use crate::modcam_pose::V3;
use ee_oracle::cpu::Cpu;
use ee_oracle::hs_reloc::{Reloc, RelocHand};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;

const HERO_A: &str = "reloc aim_hero_a entry 0x2af750 len 0x364
mhash 0xe98b40a4394f8342
mask 0x50 0x3ffffff
mask 0x60 0x3ffffff
mask 0x6c 0xffff
mask 0x74 0xffff
mask 0x7c 0xffff
mask 0x84 0xffff
mask 0x9c 0xffff
mask 0xa4 0xffff
mask 0xbc 0x3ffffff
mask 0x128 0x3ffffff
mask 0x13c 0x3ffffff
mask 0x168 0x3ffffff
mask 0x188 0x3ffffff
mask 0x1b0 0x3ffffff
mask 0x1d8 0x3ffffff
mask 0x248 0x3ffffff
mask 0x260 0x3ffffff
mask 0x284 0x3ffffff
mask 0x290 0x3ffffff
mask 0x2ac 0x3ffffff
mask 0x2f0 0x3ffffff
mask 0x30c 0x3ffffff
mask 0x328 0x3ffffff
";
const HERO_B: &str = "reloc aim_hero_b entry 0x2b0208 len 0x2c4
mhash 0xb21181f20c2c5a44
mask 0x50 0x3ffffff
mask 0x60 0x3ffffff
mask 0x6c 0xffff
mask 0x74 0xffff
mask 0x7c 0xffff
mask 0x88 0xffff
mask 0xbc 0x3ffffff
mask 0x128 0x3ffffff
mask 0x138 0x3ffffff
mask 0x164 0x3ffffff
mask 0x184 0x3ffffff
mask 0x1ac 0x3ffffff
mask 0x1d4 0x3ffffff
mask 0x250 0x3ffffff
mask 0x26c 0x3ffffff
mask 0x288 0x3ffffff
";

/// [b71 H] The USA (SCUS-97268) producer, compile A (0x360: one word shorter than PAL's): levels 0 2 3 5 6 10 13..18 20..26
/// (Aranos 0x2af8d8). `scratch_rc2_b42\b71\h\spec_aim_hero_a_usa.txt`.
const HERO_A_USA: &str = "reloc aim_hero_a_usa entry 0x2af8d8 len 0x360
mhash 0x9b1347df5bfa6da8
mask 0x50 0x3ffffff
mask 0x60 0x3ffffff
mask 0x6c 0xffff
mask 0x74 0xffff
mask 0x7c 0xffff
mask 0x84 0xffff
mask 0x9c 0xffff
mask 0xa4 0xffff
mask 0xbc 0x3ffffff
mask 0x128 0x3ffffff
mask 0x13c 0x3ffffff
mask 0x164 0x3ffffff
mask 0x184 0x3ffffff
mask 0x1ac 0x3ffffff
mask 0x1d4 0x3ffffff
mask 0x244 0x3ffffff
mask 0x25c 0x3ffffff
mask 0x280 0x3ffffff
mask 0x28c 0x3ffffff
mask 0x2a8 0x3ffffff
mask 0x2ec 0x3ffffff
mask 0x308 0x3ffffff
mask 0x324 0x3ffffff
";
/// [b71 H] The USA producer, compile B (0x2c0): levels 1 4 7 8 9 11 12 19 (Oozla 0x2b0490). `b71\h\spec_aim_hero_b_usa.txt`.
const HERO_B_USA: &str = "reloc aim_hero_b_usa entry 0x2b0490 len 0x2c0
mhash 0x96fc7ec6c85f6c3a
mask 0x50 0x3ffffff
mask 0x60 0x3ffffff
mask 0x6c 0xffff
mask 0x74 0xffff
mask 0x7c 0xffff
mask 0x88 0xffff
mask 0xbc 0x3ffffff
mask 0x128 0x3ffffff
mask 0x138 0x3ffffff
mask 0x160 0x3ffffff
mask 0x180 0x3ffffff
mask 0x1a8 0x3ffffff
mask 0x1d0 0x3ffffff
mask 0x24c 0x3ffffff
mask 0x268 0x3ffffff
mask 0x284 0x3ffffff
";
/// [JP] The JAPAN producer (SCPS-15056) is a later compile than USA's (bound on none of USA's specs): it keeps f20 at sp+0x90 and
/// builds the hero frame through three calls on 0x18a550 (24..26 more words), then stores the aim vector at 0x18a580 as USA does.
/// Compile A (0x3c8): levels 0 2 3 5 6 10 13..18 20..26 (Aranos 0x2b3758); compile B (0x320): levels 1 4 7 8 9 11 12 19 (Oozla
/// 0x2b4290). Made by `scratch_jp\rc2\tools\mkspec_jp.py` from the JP twins of the USA copies (`aimjp.py`, USA -> JP function rows);
/// `bind_jp.py` checks each binds at exactly one function per level of its group and nowhere else.
const HERO_A_JP: &str = "reloc aim_hero_a_jp entry 0x2b3758 len 0x3c8
mhash 0xa03d93c0d663e3d8
mask 0x54 0x3ffffff
mask 0x64 0x3ffffff
mask 0x70 0xffff
mask 0x78 0xffff
mask 0x80 0xffff
mask 0x88 0xffff
mask 0xa4 0xffff
mask 0xac 0xffff
mask 0xc4 0x3ffffff
mask 0x130 0x3ffffff
mask 0x144 0x3ffffff
mask 0x16c 0x3ffffff
mask 0x18c 0x3ffffff
mask 0x1b4 0x3ffffff
mask 0x1dc 0x3ffffff
mask 0x24c 0x3ffffff
mask 0x264 0x3ffffff
mask 0x288 0x3ffffff
mask 0x294 0x3ffffff
mask 0x2b0 0x3ffffff
mask 0x2fc 0xffff
mask 0x300 0xffff
mask 0x308 0x3ffffff
mask 0x324 0x3ffffff
mask 0x33c 0x3ffffff
mask 0x34c 0x3ffffff
mask 0x368 0x3ffffff
mask 0x384 0x3ffffff
";
const HERO_B_JP: &str = "reloc aim_hero_b_jp entry 0x2b4290 len 0x320
mhash 0xe714cac8672ed7da
mask 0x54 0x3ffffff
mask 0x64 0x3ffffff
mask 0x70 0xffff
mask 0x78 0xffff
mask 0x80 0xffff
mask 0x8c 0xffff
mask 0xbc 0x3ffffff
mask 0x128 0x3ffffff
mask 0x138 0x3ffffff
mask 0x160 0x3ffffff
mask 0x180 0x3ffffff
mask 0x1a8 0x3ffffff
mask 0x1d0 0x3ffffff
mask 0x258 0xffff
mask 0x25c 0xffff
mask 0x264 0x3ffffff
mask 0x284 0x3ffffff
mask 0x29c 0x3ffffff
mask 0x2a4 0x3ffffff
mask 0x2c0 0x3ffffff
mask 0x2dc 0x3ffffff
";

/// Height of the gun above the hero's origin (m) [I: Ratchet's hands; the shots start about there]: the line runs from this point.
pub const GUN_Z: f32 = 1.0;

/// Instructions the hook adds (the producer counts its own).
const EST: u64 = 60;

macro_rules! hand {
	($name:ident, $spec:expr) => {{
		fn reloc() -> &'static Reloc {
			static R: OnceLock<Reloc> = OnceLock::new();
			R.get_or_init(|| Reloc::parse($spec).expect("aim producer spec parses"))
		}
		static H: RelocHand = RelocHand { name: stringify!($name), reloc, est: EST, f: hook };
		&H
	}};
}

/// Registers the producer hook (both compiles of the disc that runs). Called from `aim_shot::register`.
/// [b71 H] USA (SCUS-97268): the producer is one instruction shorter there (near +0x160 a float constant is built by `lui` alone, no `ori`;
/// other float constants: b70/u2/relocs_out.txt), so it has its own two specs (`HERO_A_USA`, `HERO_B_USA`), made from the USA disc's 27
/// level images by `scratch_rc2_b42\b71\h\mkspec_usa.py` (masks from the USA copies themselves; each spec matches exactly one
/// function per level, A on the levels of PAL's A, B on those of PAL's B, and nothing else). The hook body is the same: it runs
/// the copy that is there and then writes the aim vector at its USA place (`disc_usa::va`).
pub fn register() {
	let set = if crate::disc_usa::jp() {
		[hand!(aim_hero_a_jp, HERO_A_JP), hand!(aim_hero_b_jp, HERO_B_JP)]
	} else if crate::disc_usa::ntsc_line() {
		[hand!(aim_hero_a_usa, HERO_A_USA), hand!(aim_hero_b_usa, HERO_B_USA)]
	} else {
		[hand!(aim_hero_a, HERO_A), hand!(aim_hero_b, HERO_B)]
	};
	for h in set {
		ee_oracle::rec::register_reloc_hand(h);
	}
}

/// [b71 H] USA: the first producer call that reaches the hook says where it bound (once per session; the tour looks for it).
static SAID: AtomicBool = AtomicBool::new(false);

/// The slot in hand (word 0x18c184; an upgraded weapon keeps its slot; 0 when unreadable).
pub fn slot(ram: &[u8]) -> u32 {
	rac_formats::bytes::u32_at(ram, crate::disc_usa::va(crate::aim_shot::ITEM) as usize).unwrap_or(0)
}

/// The covered weapon is in hand.
pub fn covered(ram: &[u8]) -> bool { // [b139 AM] COVERED_ITEMS now also holds the frame-row weapons 26 / 27 / 42
	crate::aim_shot::COVERED_ITEMS.contains(&slot(ram))
}

/// The aim vector from the hero at `hero` (origin) at `aim`: from the gun height point; None when degenerate.
pub fn vector(hero: V3, aim: V3) -> Option<V3> {
	aim_point::unit(aim_point::sub(aim, [hero[0], hero[1], hero[2] + GUN_Z]))
}

/// [b60 R] Field + 1 of the newest call of the producer that reached this hook (0 = never): the hook is bound on the level that runs
/// now. The producer runs once per field of play, so a level where neither compile binds leaves it stale within `RECENT` fields
/// and `aim_shot::after_field` then draws no circle (review R5: the circle only where the correction acts).
static BOUND: AtomicU32 = AtomicU32::new(0);
const RECENT: u32 = 2;

/// The producer hook ran in `field` or the `RECENT` fields before.
pub fn bound_recently(field: u32) -> bool {
	recent(BOUND.load(Ordering::Relaxed), field)
}

fn recent(last: u32, field: u32) -> bool {
	last != 0 && field.wrapping_sub(last - 1) <= RECENT
}

static IN: AtomicBool = AtomicBool::new(false);
static N: AtomicU32 = AtomicU32::new(0);
struct Guard;
impl Drop for Guard {
	fn drop(&mut self) {
		IN.store(false, Ordering::SeqCst);
	}
}

fn hook(c: &mut Cpu) -> bool {
	BOUND.store(crate::modcam_ui::current().0.wrapping_add(1), Ordering::Relaxed);
	if crate::disc_usa::ntsc_line() && !SAID.swap(true, Ordering::Relaxed) {
		eprintln!("rac2: hook aim_hero (reticle aim vector) installed on {}: producer at {:#x}", ee_oracle::ver::disc().serial(), c.pc);
	}
	if IN.load(Ordering::SeqCst) || !crate::aim_shot::active() {
		return false;
	}
	if !covered(&c.mem.ram) {
		// [b103 A] a weapon that keeps retail's aim: the ring goes where its own line meets the world (reads only), then the hook
		// declines and retail runs its producer itself. [b103 coordinator] K2's order (c.call(entry), cast, return true) changed the
		// RAM hash with the reticle on (K3c: Blitz feed, field 250 37fd6f30... vs af3f5a05...; also with the cast disabled), so the
		// cast stays before the producer as in build 103_1 (RAM = build 102): the ring reads the vector of the field before.
		if crate::aim_line::ring_of(slot(&c.mem.ram)) != crate::aim_line::Ring::Line {
			return false;
		}
		IN.store(true, Ordering::SeqCst);
		let _g = Guard;
		crate::aim_line::note(c, crate::modcam_ui::current().0);
		return false;
	}
	IN.store(true, Ordering::SeqCst);
	let _g = Guard;
	let entry = c.pc;
	c.call(entry);
	let field = crate::modcam_ui::current().0;
	let Some(a) = aim_point::addrs(&c.mem.ram) else { return true };
	let Some(who) = crate::modcam_who::find(&c.mem.ram, a.moby) else { return true };
	let Some(aim) = crate::aim_lock::point(c, field) else { return true }; // [b127 P4] the lock target while Lock-on acts
	let Some(v) = vector(who.pos, aim) else { return true };
	let Some(at) = crate::disc_usa::va_known(crate::aim_shot::AIM_VEC) else { return true }; // [J2W] REVIEW_B m1: no JP place, no write
	let old = [0u32, 4, 8].map(|k| c.mem.rd32(at + k));
	for (k, x) in v.iter().enumerate() {
		c.mem.wr32(at + 4 * k as u32, x.to_bits());
	}
	if crate::aim_frame::on() && crate::aim_frame::frame_slot(slot(&c.mem.ram)) {
		tilt_frame(c, at, v); // [b139 AM] Blitz / Minirocket / Gravity Bomb build their direction from the frame rows
	}
	let n = N.fetch_add(1, Ordering::Relaxed);
	if crate::aim_shot::log_on() && n % 8 == 0 && n < 4000 {
		let o = old.map(f32::from_bits);
		eprintln!("rac2: aim hero field {field} entry {entry:#x} hero {:.2?} aim {aim:.2?} retail {o:.3?} dir {v:.3?}", who.pos);
	}
	true
}

/// [b139 AM] Tilt the three frame rows (the 0x30 bytes below the aim vector at `at`) so that the forward row is the aim vector `v`.
fn tilt_frame(c: &mut Cpu, at: u32, v: V3) {
	let base = at - crate::aim_frame::ROWS_BELOW_AIM;
	let mut rows = [[0.0f32; 3]; 3];
	let mut old = [[0u32; 3]; 3];
	for (r, row) in rows.iter_mut().enumerate() {
		for k in 0..3 {
			old[r][k] = c.mem.rd32(base + 16 * r as u32 + 4 * k as u32);
			row[k] = f32::from_bits(old[r][k]);
		}
	}
	let Some(t) = crate::aim_frame::tilt(rows, v) else { return };
	for (r, row) in t.iter().enumerate() {
		for (k, x) in row.iter().enumerate() {
			c.mem.wr32(base + 16 * r as u32 + 4 * k as u32, x.to_bits());
		}
	}
	if crate::aim_shot::log_on() {
		eprintln!("rac2: aim frame tilt forward {:.3?} -> {:.3?}", rows[0], v);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn both_producer_specs_parse_with_their_length() {
		for (s, len) in [(HERO_A, 0x364), (HERO_B, 0x2c4), (HERO_A_USA, 0x360), (HERO_B_USA, 0x2c0), (HERO_A_JP, 0x3c8), (HERO_B_JP, 0x320)] {
			assert_eq!(Reloc::parse(s).expect("parses").len, len);
		}
	}

	/// [b72 F n4] The USA spec against the bytes it was made from: Aranos (level 0) on the USA disc, RAM dumps of build 70
	/// (`b70/c/dump_usa`, 33554432 bytes): the masked hash of the 0x360 code bytes at 0x2af8d8 is the spec's `mhash`. Skipped when
	/// the dump is not on this machine (it is never published).
	#[test]
	fn the_usa_spec_hashes_the_bytes_of_the_usa_dump_it_came_from() {
		let dir = std::path::Path::new("./scratch_rc2_b42/b70/c/dump_usa");
		let Ok(ram) = std::fs::read(dir.join("ram02900.bin")) else { return };
		let rd = |a: u32| ram.get(a as usize..a as usize + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
		let r = Reloc::parse(HERO_A_USA).unwrap();
		if rd(r.entry).is_none() || rd(0x2af750).is_none() {
			return; // [b73 P] a truncated dump: skip
		}
		let h = r.masked_hash_by(r.entry, |a| rd(a).unwrap_or(0));
		assert_eq!(h, r.mhash, "HERO_A_USA vs the USA Aranos dump at {:#x}", r.entry);
		// The PAL spec must NOT match there (the USA producer is one word shorter: no wrong-disc bind).
		let p = Reloc::parse(HERO_A).unwrap();
		let hp = p.masked_hash_by(0x2af750, |a| rd(a).unwrap_or(0));
		assert_ne!(hp, p.mhash);
	}

	#[test]
	fn the_vector_runs_from_the_gun_height_to_the_aim_point() {
		let v = vector([1.0, 1.0, 0.0], [1.0, 4.0, 1.0 + 4.0]).unwrap();
		assert!((v[0]).abs() < 1e-6 && (v[1] - 0.6).abs() < 1e-6 && (v[2] - 0.8).abs() < 1e-6);
		assert!(vector([0.0; 3], [0.0, 0.0, GUN_Z]).is_none(), "aim at the gun: retail aims");
	}

	#[test]
	fn aim_circle_needs_the_producer_hook_bound_in_the_last_fields() {
		assert!(!recent(0, 0) && !recent(0, 500), "never bound: no circle");
		assert!(recent(101, 100) && recent(101, 102) && !recent(101, 103), "bound in field 100: fields 100..102");
		assert!(recent(u32::MAX, u32::MAX - 1) && recent(u32::MAX, 0), "wraps");
	}
}
