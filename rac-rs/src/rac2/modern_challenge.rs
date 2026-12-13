//! The flight challenge picker lives outside the pause dispatcher. It shares
//! mode 0 and hero 49/9 with flight. PAL fg1/0453 registers 427628 at
//! manager+3faa4. Gameplay (0454) registers 426618 instead. Decode the active
//! overlay's own references, including the different ordering in fg1/0224.
use super::{addr, is_ram_ptr, mgr_off, ptr, rd, rel, untid, Texts};
use crate::modern_screen::{manager_word, tid, LEFT, RIGHT};
use crate::modern_walk::Walk;
use rac_engine::input::binds::{BIT, CROSS, TRIANGLE};
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub(crate) struct Facts {
	pub key: (u32, u32),
	pub header: String,
	pub name: String,
	pub desc: String,
	pub reward: String,
	pub locked: bool,
	pub labels: [String; 4],
}

struct Picker {
	draw: u32,
	gp: u32,
	wins: u32,
	cur: u32,
}

fn picker(r: &[u8]) -> Option<Picker> {
	let mgr = manager_word(r);
	if !is_ram_ptr(mgr) || rd(r, crate::disc_usa::va(crate::modern_vendor::MODE)) != 0 { return None }
	let d = ptr(r, mgr + mgr_off(0x3faa4))?;
	if rd(r, d) != 0x27bd_ff20 || rd(r, d + 0x32c) != (0x2404_0000 | tid(0xe97)) { return None }
	// The input handler registers this exact draw callback and wraps over
	// four entries. Check the original Left/Right/Triangle/Cross branches.
	let u = d - 0x1e8;
	if rd(r, u) != 0x27bd_ffe0 || addr(r, u + 0x28, 0x3c05, 0x24a5, 12)? != d
		|| rd(r, u + 0x54) != 0x3043_8000 || rd(r, u + 0x88) != 0x3042_2000
		|| rd(r, u + 0xbc) != 0x3042_0010 || rd(r, u + 0xe0) != 0x3042_0040
		|| rd(r, u + 0xa4) != 0x2862_0004 { return None }
	// Progress[0] is GP-relative. Progress[1..3] are absolute. Cross-check
	// registration, the cursor read by both handlers and the resume flag.
	let wins = addr(r, u + 0x13c, 0x3c02, 0x8c42, 4)? - 4;
	let gp = wins.wrapping_sub_signed(rd(r, u + 0x130) as i16 as i32);
	let cursor = rel(r, d + 0x330, 0x8f86, gp)?;
	let active = rel(r, u + 0x178, 0xaf80, gp)?;
	if rel(r, u + 0x130, 0x8f82, gp)? != wins || addr(r, u + 0x168, 0x3c02, 0x8c42, 4)? != wins + 8
		|| rel(r, u + 0x6c, 0x8f83, gp)? != cursor || rel(r, u + 0x1a4, 0xaf83, gp)? != active
		|| rd(r, active) != 1 || rd(r, rel(r, u + 0x1c, 0x8f82, gp)?) != 1 { return None }
	let cur = rd(r, cursor);
	(cur < 4).then_some(Picker { draw: d, gp, wins, cur })
}

/// The steering context holds the mouse even on still flight screens.
pub(crate) fn active() -> bool {
	super::super::lock(&VIEW).is_some()
}

impl Picker {
	// Each case loads a title and description then formats the current reward.
	// Use calls to the same localized text lookup as "CHALLENGE %d". Numerical
	// order is wrong on the first flight map. Decline unfamiliar layouts.
	fn detail(&self, r: &[u8]) -> Option<(u32, u32, u32)> {
		let lookup = rd(r, self.draw + 0x328);
		if lookup >> 26 != 3 { return None }
		let mut ids = Vec::new();
		let mut case = 0;
		for at in (self.draw + 0x330..self.draw + 0x1800).step_by(4) {
			if rd(r, at - 4) != lookup || rd(r, at) >> 16 != 0x2404 { continue }
			match untid(rd(r, at) & 0xffff)? {
				0xe64 | 0xe98 => continue,
				0xf04 if ids.len() == 2 => {
					if case == self.cur { return Some((ids[0], ids[1], self.reward(r, at)?)) }
					ids.clear();
					case += 1;
				}
				id @ 0xefa..=0xf1f if id != 0xf04 && ids.len() < 2 => ids.push(id),
				_ => return None,
			}
		}
		None
	}

	fn reward(&self, r: &[u8], at: u32) -> Option<u32> {
		let (won, prizes, mult) = if self.cur == 0 {
			(rel(r, at - 0x40, 0x8f83, self.gp)?, rel(r, at - 0x38, 0x2785, self.gp)?, at - 0x34)
		} else {
			(addr(r, at - 0x3c, 0x3c03, 0x8c63, 4)?, addr(r, at - 0x34, 0x3c04, 0x2484, 4)?, at - 0x2c)
		};
		if won != self.wins + self.cur * 4 { return None }
		// The challenge-mode byte need not be word-aligned.
		let (hi, lo) = if self.cur == 0 { (0x3c06, 0x90c6) } else { (0x3c05, 0x90a5) };
		if rd(r, mult) >> 16 != hi || rd(r, mult + 4) >> 16 != lo || rd(r, mult + 8) != 0x2862_0003 { return None }
		let flag = (rd(r, mult) << 16).wrapping_add_signed(rd(r, mult + 4) as i16 as i32);
		let mul = if *r.get(flag as usize)? == 0 { 1 } else { 10 };
		rd(r, prizes + rd(r, won).min(2) * 4).checked_mul(mul)
	}

	fn read(&self, r: &[u8], t: Texts) -> Option<Facts> {
		let menu = super::Menu { ram: r, texts: t };
		let get = |id| menu.detail(id);
		let format = |id, n: u32| Some(get(id)?.replace("%d", &n.to_string()));
		let locked = (0..self.cur).any(|i| rd(r, self.wins + i * 4) == 0);
		let (name, desc, reward) = if locked {
			(get(0xe98)?, String::new(), String::new())
		} else {
			let (name, desc, reward) = self.detail(r)?;
			let desc = get(desc)?.replace('\n', " ");
			if desc.trim().is_empty() { return None }
			(get(name)?, desc, if reward == 0 { String::new() } else { format(0xf04, reward)? })
		};
		Some(Facts {
			key: (self.draw, self.cur), header: format(0xe97, self.cur + 1)?, name, desc, reward, locked,
			labels: [get(0xe65)?, get(0xe64)?, get(0xe67)?, get(0xe66)?],
		})
	}
}

struct View {
	facts: Facts,
	walk: Walk,
}

impl View {
	fn new(facts: Facts) -> Self {
		Self { facts, walk: Walk::new(LEFT, RIGHT) }
	}

	fn click(&mut self, key: (u32, u32), button: usize) {
		if self.facts.key != key || self.walk.busy() { return }
		match button {
			0 => self.walk.press(LEFT),
			1 if !self.facts.locked => self.walk.press(BIT[CROSS]),
			2 => self.walk.press(BIT[TRIANGLE]),
			3 => self.walk.press(RIGHT),
			_ => {}
		}
	}

	fn field(&mut self, f: Facts, b: u16) -> u16 {
		if f.key != self.facts.key || f.locked != self.facts.locked || b != 0 { self.walk = Walk::new(LEFT, RIGHT); }
		self.facts = f;
		b | self.walk.step(self.facts.key.1 as usize, 4, true)
	}
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);

pub(crate) fn facts() -> Option<Facts> {
	super::super::lock(&VIEW).as_ref().map(|v| v.facts.clone())
}

pub(crate) fn request(key: (u32, u32), button: usize) {
	if let Some(v) = super::super::lock(&VIEW).as_mut() { v.click(key, button); }
}

pub(crate) fn filter(r: &[u8], b: u16, texts: &mut Option<Texts>) -> u16 {
	let mut read = || {
		let picker = picker(r)?;
		if !super::super::READY.load(std::sync::atomic::Ordering::Relaxed) || !crate::modern_open::modern() || rac_engine::ui::is_open() { return None }
		if !texts.is_some_and(|t| t.still(r)) { *texts = Texts::find(r); }
		picker.read(r, (*texts)?)
	};
	let f = read();
	let mut view = super::super::lock(&VIEW);
	let Some(f) = f else { *view = None; return b };
	view.get_or_insert_with(|| View::new(f.clone())).field(f, b)
}

#[cfg(test)]
#[path = "modern_challenge_tests.rs"]
mod tests;
