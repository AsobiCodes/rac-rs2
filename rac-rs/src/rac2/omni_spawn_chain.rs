//! [b108 C4] Squad copies of `omni.spawn_like` (`omni_spawn`) on retail's per-frame update chain. Facts: `notes_omni_spawn.md`
//! "Update chain (b108 C3 / C4)".
//!
//! Retail rebuilds the update chain (record +0x28 links, head stored at cells +0xc) every frame (boot FUN_002a1280; per level a twin,
//! bound here by code words: `ee_oracle::hs_reloc`). A record of a squad (group byte +0x21 non-negative as a signed byte, i.e. < 0x80; retail appends 0x80..0xff by itself) is never listed by its own
//! admission: it only marks its group, and the build then lists the members of every marked group from retail's group list table. A
//! copy keeps its original's group byte and is in no group list (`omni_spawn::group_ok`), so retail never lists it: it is never updated,
//! never moved / filed and never a lock-on target (C2 / C3 dumps: all squad copies off the chain).
//!
//! This hook runs retail's build and then lists each live squad copy as retail lists a group member: its group marked (scratchpad
//! 0x70000d00 + g, set by the build), g < the group count, state < 0x80, +0x34 & 2 clear; at the end of its class index's list (after
//! the last chain node whose class index +0x22 <= its own); and, when +0x34 & 0x1000, at the end of the lock-on target list (group
//! table + 0x3c0, `TARGET_MAX` record addresses + a 0). With no squad copy alive it declines before the call: retail runs untouched.

use ee_oracle::cpu::Cpu;
use ee_oracle::hs_reloc::{Reloc, RelocHand};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The chain build of the PAL levels (Aranos 0012 0x3143f0; one match in each of the 27 scopes, `b108\C3\mkspec27.py`).
const BUILD: &str = "reloc rac2_moby_chain_build entry 0x3143f0 len 0x2e8
mhash 0x98f7abca20edd64e
mask 0x4 0xffff
mask 0x8 0xffff
mask 0x98 0xffff
mask 0xc0 0x3ffffff
mask 0x178 0x3ffffff
mask 0x180 0x3ffffff
mask 0x188 0xffff
mask 0x18c 0xffff
mask 0x190 0xffff
mask 0x198 0xffff
mask 0x238 0x3ffffff
mask 0x240 0x3ffffff
mask 0x24c 0xffff
mask 0x250 0xffff
mask 0x2c8 0x3ffffff
mask 0x2d8 0x3ffffff
";
/// The USA (SCUS-97268) chain build (one match in each of the 27 USA scopes).
const BUILD_USA: &str = "reloc rac2_moby_chain_build_usa entry 0x313718 len 0x2e8
mhash 0xd12a248e1ee9caca
mask 0x8 0xffff
mask 0x98 0xffff
mask 0xc0 0x3ffffff
mask 0x178 0x3ffffff
mask 0x180 0x3ffffff
mask 0x188 0xffff
mask 0x190 0xffff
mask 0x198 0xffff
mask 0x238 0x3ffffff
mask 0x240 0x3ffffff
mask 0x250 0xffff
mask 0x2c8 0x3ffffff
mask 0x2d8 0x3ffffff
";

/// Instructions the hook adds (the build counts its own).
const EST: u64 = 40;
/// The lock-on target list holds 0x800 bytes: up to this many record addresses and the 0 after them.
pub const TARGET_MAX: u32 = 511;
/// Retail's target list lies this far after its group list table [C Aranos twin: 0x1fa960 / 0x1fad20; boot 0x1ee5a0 / 0x1ee960].
const TARGET_OFF: u32 = 0x3c0;
/// The group marks the build sets (scratchpad, one byte per group) [C boot FUN_002a1280: `(&DAT_70000d00)[+0x21] = 1`].
const MARKS: u32 = 0x7000_0d00;
/// Longest chain walked (the table holds at most 4096 records).
const CHAIN_MAX: usize = 4096;
const REC: u32 = 0x100;

fn hand() -> &'static RelocHand {
	fn reloc() -> &'static Reloc {
		static R: OnceLock<Reloc> = OnceLock::new();
		R.get_or_init(|| Reloc::parse(BUILD).expect("chain build spec parses"))
	}
	fn reloc_usa() -> &'static Reloc {
		static R: OnceLock<Reloc> = OnceLock::new();
		R.get_or_init(|| Reloc::parse(BUILD_USA).expect("chain build USA spec parses"))
	}
	static H: RelocHand = RelocHand { name: "rac2_moby_chain_build", reloc, est: EST, f: hook };
	static HU: RelocHand = RelocHand { name: "rac2_moby_chain_build_usa", reloc: reloc_usa, est: EST, f: hook };
	// [J2E3] JP (USA's build line): the USA spec; it binds only where the JP code equals it under its masks
	if crate::disc_usa::moved() { &HU } else { &H }
}

/// Registers the hook (the disc that runs). Called from `omni_spawn::register`.
pub fn register() {
	ee_oracle::rec::register_reloc_hand(hand());
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	let a = (a & 0x01ff_ffff) as usize;
	ram.get(a..a + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn rd8(ram: &[u8], a: u32) -> u8 {
	ram.get((a & 0x01ff_ffff) as usize).copied().unwrap_or(0)
}
fn wr32(ram: &mut [u8], a: u32, v: u32) {
	let a = (a & 0x01ff_ffff) as usize;
	if let Some(b) = ram.get_mut(a..a + 4) {
		b.copy_from_slice(&v.to_le_bytes());
	}
}

/// `lui r, hi` + `addiu r, r, lo` (r = v1 or v0 as `rt`) = hi << 16 + sign-extended lo; None when the two words are not that pair.
pub fn lui_addiu(lui: u32, addiu: u32, rt: u32) -> Option<u32> {
	(lui >> 16 == (0x3c00 | rt) && addiu >> 16 == (0x2400 | rt << 5 | rt))
		.then(|| ((lui & 0xffff) << 16).wrapping_add(addiu as u16 as i16 as i32 as u32))
}

/// The lock-on target list of the build at `entry`: its `lui v0` / `addiu v0, v0` pair at +0x24c, checked against the group list
/// table pair `lui v1` / `addiu v1, v1` at +0x18c (+ `TARGET_OFF`); None (no target list write) when the code has another shape.
pub fn target_list(w: impl Fn(u32) -> Option<u32>, entry: u32) -> Option<u32> {
	let groups = lui_addiu(w(entry + 0x18c)?, w(entry + 0x190)?, 3)?;
	let target = lui_addiu(w(entry + 0x24c)?, w(entry + 0x250)?, 2)?;
	(target == groups.wrapping_add(TARGET_OFF)).then_some(target)
}

/// The moby table as the build sees it: first record (raw word, as the links hold it), the end of the table, the group count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
	pub first: u32,
	pub end: u32,
	pub count: u32,
}

/// What `splice` did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spliced {
	pub head: u32,
	/// Copies put on the chain / on the target list.
	pub linked: u32,
	pub targets: u32,
}

/// The copy at `a` (a record of the table, `class` its class) is listed as retail lists a member of a marked group.
pub fn listed(ram: &[u8], t: Table, marks: &[u8; 256], a: u32, class: u16) -> bool {
	let first = t.first & 0x01ff_ffff;
	let g = rd8(ram, a + 0x21);
	a >= first
		&& a < t.end
		&& (a - first) % REC == 0
		&& rd8(ram, a + 0x20) < 0x80
		&& rd32(ram, a + 0xa8).map(|v| (v >> 16) as u16) == Some(class)
		&& rd32(ram, a + 0xb0).map(|v| v >> 16) == Some(0xffff)
		&& rd32(ram, a + 0x34).is_some_and(|f| f & 2 == 0)
		&& g != 0xff
		&& u32::from(g) < t.count
		&& marks[g as usize] != 0
}

/// Lists the live squad `copies` (record, class) on the chain that starts at `head` (raw word; 0 = empty) and on the target list at
/// `target` (None: not written), retail's way (module text). A copy already on the chain is left alone.
pub fn splice(ram: &mut [u8], t: Table, marks: &[u8; 256], head: u32, copies: &[(u32, u16)], target: Option<u32>) -> Spliced {
	let raw = |a: u32| (t.first & !0x01ff_ffff) | (a & 0x01ff_ffff);
	let mut nodes: Vec<u32> = Vec::new();
	let mut a = head & 0x01ff_ffff;
	while a != 0 && nodes.len() < CHAIN_MAX {
		nodes.push(a);
		a = rd32(ram, a + 0x28).unwrap_or(0) & 0x01ff_ffff;
	}
	let mut out = Spliced { head, ..Spliced::default() };
	for &(c, class) in copies {
		let c = c & 0x01ff_ffff;
		if nodes.contains(&c) || !listed(ram, t, marks, c, class) {
			continue;
		}
		let idx = rd8(ram, c + 0x22);
		match nodes.iter().rposition(|&n| rd8(ram, n + 0x22) <= idx) {
			Some(p) => {
				let next = rd32(ram, nodes[p] + 0x28).unwrap_or(0);
				wr32(ram, c + 0x28, next);
				wr32(ram, nodes[p] + 0x28, raw(c));
				nodes.insert(p + 1, c);
			}
			None => {
				wr32(ram, c + 0x28, out.head);
				out.head = raw(c);
				nodes.insert(0, c);
			}
		}
		out.linked += 1;
		if rd32(ram, c + 0x34).is_some_and(|f| f & 0x1000 != 0) {
			if let Some(tl) = target {
				if let Some(n) = (0..TARGET_MAX).find(|&i| rd32(ram, tl + 4 * i) == Some(0)) {
					if n < TARGET_MAX {
						wr32(ram, tl + 4 * n, raw(c));
						wr32(ram, tl + 4 * (n + 1), 0);
						out.targets += 1;
					}
				}
			}
		}
	}
	out
}

static IN: AtomicBool = AtomicBool::new(false);
static SAID: AtomicBool = AtomicBool::new(false);
struct Guard;
impl Drop for Guard {
	fn drop(&mut self) {
		IN.store(false, Ordering::SeqCst);
	}
}

fn hook(c: &mut Cpu) -> bool {
	if IN.load(Ordering::SeqCst) {
		return false;
	}
	let Some(copies) = crate::omni_spawn::squad_copies() else { return false };
	let Some(cells) = crate::omni_dyn::pool_cells(&c.mem.ram) else { return false };
	let (Some(first), Some(end), Some(count)) = (rd32(&c.mem.ram, cells), rd32(&c.mem.ram, cells + 8), rd32(&c.mem.ram, cells + 0x1c)) else {
		return false;
	};
	IN.store(true, Ordering::SeqCst);
	let _g = Guard;
	let entry = c.pc;
	c.call(entry);
	let head = c.g(2) as u32;
	let mut marks = [0u8; 256];
	for (g, m) in marks.iter_mut().enumerate() {
		*m = c.mem.rd8(MARKS + g as u32);
	}
	let target = target_list(|a| rd32(&c.mem.ram, a), entry);
	let t = Table { first, end: end & 0x01ff_ffff, count };
	let r = splice(&mut c.mem.ram, t, &marks, head, &copies, target);
	if r.head != head {
		c.s(2, r.head as i32 as i64 as u64);
	}
	if r.linked != 0 && !SAID.swap(true, Ordering::Relaxed) {
		eprintln!(
			"rac2: omni_spawn: squad copies on the update chain (build 0x{entry:x}, target list {}): {} linked, {} targets",
			target.map_or("not found".to_string(), |a| format!("0x{a:x}")),
			r.linked,
			r.targets
		);
	}
	true
}

#[cfg(test)]
#[path = "omni_spawn_chain_tests.rs"]
mod tests;
