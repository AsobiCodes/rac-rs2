//! [PC] [b134 SC] Under Weapon effects Enhanced, the retail blast smoke the kit's own cloud doubles is handed as `TY_BLAST_SMOKE`, the
//! type of the explosives' hide row (wfx_shells.rs `rows`), so the kit holds it back (engine viewer/wfx `take`; given back to the
//! retail draw whenever the kit does not draw: `settle`). A `#[path]` module of wfx_shells.rs.
//! Which sprites: a pool sprite born (its slot new, or new with this type and texture, since the last redraw) near a fresh blast
//! spot (an explosive's record going, wfx_shells.rs `points`: the field its blast's sprites appear [C fx_shots.rs]) that is blast
//! smoke: type 23 texture 0x0a in a smoke colour (the Seeker / Minirocket tan and white puffs, INVENTORY_RC2.md; its hot yellow
//! puffs and flame-coloured ones stay: the kit draws no fireball where retail's fire burst is) or type 11 texture 0x0a dark (the Bomb
//! Glove's black core). A hidden slot stays hidden while it lives (at most `KEEP_FIELDS`). Kept: the fire (types 97 / 8 / `BLAST_11`, the
//! fire burst), sparks, embers, burns (types 4 / 15), the Bouncer's and the mines' smoke trails (born before the blast), grey smoke
//! while Smoke is on (the volume smoke takes it first, as in build 133), RYNO's type 13 in a flame colour (its grey shock-wave puffs are hidden: [b135 W3] `WFX_ONLY` + `smoke_like`).
//! Original (the kit off): nothing changes (`begin` gives a pass that types nothing).
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The engine type of retail blast smoke the kit hides (engine types 0xe1 / 0xe2 wfx_meteor.rs, 0xf0 / 0xf1 fx_rows.rs).
pub const TY_BLAST_SMOKE: u8 = 0xe3;

/// A spot hides smoke born within this many fields after it [b135 W2: fields, not wall time: a pause does not age it].
const SPOT_FIELDS: u64 = 90;

/// A hidden slot stays hidden at most this many fields: the retail smoke life is ~47 fields.
const KEEP_FIELDS: u64 = 360;

#[derive(Clone, Copy)]
struct Spot {
	pos: [f32; 3],
	r: f32,
	at: u64,
}

/// The game thread's field (set by `tick`): the clock of `blast`.
static GAME_FIELD: AtomicU64 = AtomicU64::new(0);

/// [b136 W4] RV135 m2: the host's field counter runs on during a retail pause (the world stands still), so the hide's clock counts the
/// fields the world ran: fields with the pause menu up (`modern_screen::pause_up`) are not counted.
#[derive(Default)]
struct Clock {
	last: Option<u64>,
	paused: u64,
}

impl Clock {
	fn advance(&mut self, field: u64, paused: bool) {
		if let (Some(l), true) = (self.last, paused) {
			self.paused += field.saturating_sub(l);
		}
		self.last = Some(field);
	}

	fn world(&self, field: u64) -> u64 {
		field.saturating_sub(self.paused)
	}
}

static CLOCK: Mutex<Clock> = Mutex::new(Clock { last: None, paused: 0 });

/// Game thread, once a field (wfx_meteor.rs `note`); `paused` = the pause menu root is up at this field.
pub fn tick(field: u64, paused: bool) {
	let mut c = CLOCK.lock().unwrap_or_else(|e| e.into_inner());
	c.advance(field, paused);
	GAME_FIELD.store(c.world(field), Relaxed);
}

static SPOTS: Mutex<Vec<Spot>> = Mutex::new(Vec::new());

#[derive(Default)]
struct Seen {
	/// (slot, type, texture) handed last redraw.
	last: HashSet<(u16, u8, u8)>,
	/// Slots hidden and since when.
	hidden: HashMap<u16, u64>,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

/// The blast radius (m) of an explosive class (`wfx_<weapon>.rs` blasts), 0 for none.
fn blast_r(class: u16) -> f32 {
	use crate::fx_shots::*;
	match class {
		GRAVITY_BOMB => crate::wfx_gbomb::GBOMB.r,
		MINI_NUKE => crate::wfx_gbomb::NUKE.r,
		MINIROCKET => crate::wfx_rocket::BLAST.r,
		SEEKER => crate::wfx_seeker::BLAST.r,
		HOVERBOMB => crate::wfx_hover::BLAST.r,
		BOMB_GLOVE => crate::wfx_bglove::BLAST.r,
		RYNO => crate::wfx_ryno::BLAST.r,
		crate::wfx_bouncer::BOMB => crate::wfx_bouncer::BOMB_BLAST.r,
		crate::wfx_bouncer::BOMBLET => crate::wfx_bouncer::BOMBLET_BLAST.r,
		_ => 0.0,
	}
}

/// Game thread (wfx_shells.rs `points`): the record of an explosive of `class` went at `pos` (its blast).
pub(super) fn blast(class: u16, pos: [f32; 3]) {
	let r = blast_r(class);
	if r <= 0.0 || !rac_engine::viewer::wfx::feed::wanted() {
		return;
	}
	let now = GAME_FIELD.load(Relaxed);
	let mut s = SPOTS.lock().unwrap_or_else(|e| e.into_inner());
	s.retain(|p| now.saturating_sub(p.at) <= SPOT_FIELDS);
	if s.len() < 64 {
		s.push(Spot { pos, r, at: now });
	}
}

/// Is a sprite blast smoke (`vol`: Smoke is on, so the volume smoke takes grey type 23 first)?
fn smoke_like(ty: u8, tex: u8, rgba: u32, vol: bool) -> bool {
	let [r, g, b, _] = rgba.to_le_bytes();
	match (ty, tex) {
		(23, 0x0a) => {
			let hi = r.max(g);
			let flame = (b as f32) < 0.35 * hi as f32;
			let c = [r, g, b].map(|v| v as f32 / 128.0);
			let grey = rac_engine::smoke_rows::saturation(c) <= rac_engine::smoke_rows::GREY_LIMIT;
			hi < 0xb0 && !flame && !(vol && grey)
		}
		(11, 0x0a) => r.max(g).max(b) < 0x60,
		// [b135 W3] R.Y.N.O. II's blast: five size classes of grey (0x80 x3, life 2..22, sizes 73000..390000) shock-wave puffs [C run_ryno].
		(13, 0x0a) => r.max(g).max(b) >= 0x60 && r.max(g).max(b) < 0xb0 && r.max(g).max(b) - r.min(g).min(b) <= 0x18,
		_ => false,
	}
}

/// Is `pos` within a spot's reach (around and above the blast: its cloud rises)?
fn near(spot: &Spot, pos: [f32; 3]) -> bool {
	let (dx, dy) = (pos[0] - spot.pos[0], pos[1] - spot.pos[1]);
	let reach = 1.3 * spot.r + 1.0;
	dx * dx + dy * dy <= reach * reach && pos[2] >= spot.pos[2] - 2.0 && pos[2] <= spot.pos[2] + 2.0 * spot.r + 3.0
}

/// One redraw's typing (host/ov_fire.rs `step`): `begin`, `retype` per handed sprite, `end`.
pub struct Pass {
	on: bool,
	vol: bool,
	now: u64,
	spots: Vec<Spot>,
	seen: Seen,
	next: HashSet<(u16, u8, u8)>,
}

/// Start a redraw's pass; the kit off = a pass that types nothing (and forgets what it hid).
pub fn begin(field: u64) -> Pass {
	let on = rac_engine::viewer::wfx::feed::wanted();
	let now = CLOCK.lock().unwrap_or_else(|e| e.into_inner()).world(field);
	let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
	let spots = if on {
		let mut s = SPOTS.lock().unwrap_or_else(|e| e.into_inner());
		s.retain(|p| now.saturating_sub(p.at) <= SPOT_FIELDS);
		s.clone()
	} else {
		SPOTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
		seen = Seen::default();
		Vec::new()
	};
	Pass { on, vol: rac_engine::smoke_option::level() > 0, now, spots, seen, next: HashSet::new() }
}

impl Pass {
	/// The type to hand for a sprite of `slot` already typed `ty` (fx_rows.rs / wfx_meteor.rs), its texture, colour and place.
	pub fn retype(&mut self, slot: u16, ty: u8, tex: u8, rgba: u32, pos: [f32; 3]) -> u8 {
		if !self.on {
			return ty;
		}
		self.next.insert((slot, ty, tex));
		if !smoke_like(ty, tex, rgba, self.vol) {
			self.seen.hidden.remove(&slot);
			return ty;
		}
		if let Some(&at) = self.seen.hidden.get(&slot) {
			if self.now.saturating_sub(at) <= KEEP_FIELDS {
				return TY_BLAST_SMOKE;
			}
			self.seen.hidden.remove(&slot);
			return ty;
		}
		let born = !self.seen.last.contains(&(slot, ty, tex));
		if born && self.spots.iter().any(|s| near(s, pos)) {
			self.seen.hidden.insert(slot, self.now);
			return TY_BLAST_SMOKE;
		}
		ty
	}

	/// End the redraw: what was handed is what the next redraw compares with.
	pub fn end(mut self) {
		if !self.on {
			return;
		}
		let next = std::mem::take(&mut self.next);
		self.seen.hidden.retain(|k, _| next.iter().any(|n| n.0 == *k));
		self.seen.last = next;
		*SEEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(self.seen);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn rgba(r: u8, g: u8, b: u8) -> u32 {
		u32::from_le_bytes([r, g, b, 0x80])
	}

	/// [b134 SC] Blast smoke = type 23 tex 0x0a tan / white (not hot, not flame-coloured; grey only while Smoke is off) or type 11
	/// tex 0x0a dark; the fire, the orange Gravity Bomb sprites (`BLAST_11`), other types and textures stay.
	#[test]
	fn only_blast_smoke_is_hidden() {
		assert!(smoke_like(23, 0x0a, rgba(0x70, 0x50, 0x30), false), "Seeker tan 753");
		assert!(smoke_like(23, 0x0a, rgba(0x70, 0x70, 0x70), false), "white core 777");
		assert!(!smoke_like(23, 0x0a, rgba(0x70, 0x70, 0x70), true), "grey: the volume smoke takes it");
		assert!(smoke_like(23, 0x0a, rgba(0x70, 0x50, 0x30), true), "tan: the volume smoke leaves it");
		assert!(!smoke_like(23, 0x0a, rgba(0xc0, 0xb0, 0x60), false), "hot");
		assert!(!smoke_like(23, 0x0a, rgba(0x80, 0x40, 0x00), false), "flame-coloured");
		assert!(!smoke_like(23, 0x0b, rgba(0x70, 0x50, 0x30), false), "other texture");
		assert!(smoke_like(11, 0x0a, rgba(0x11, 0x11, 0x11), false) && smoke_like(11, 0x0a, 0, false), "Bomb Glove core");
		assert!(!smoke_like(11, 0x0a, rgba(0xf4, 0x6a, 0x00), false) && !smoke_like(crate::fx_rows::BLAST_11, 0x0a, 0, false));
		assert!(smoke_like(13, 0x0a, rgba(0x80, 0x80, 0x80), false) && smoke_like(13, 0x0a, rgba(0x80, 0x80, 0x80), true), "RYNO grey shock wave");
		assert!(!smoke_like(13, 0x0a, rgba(0xf0, 0x80, 0x10), false) && !smoke_like(13, 0x0b, rgba(0x80, 0x80, 0x80), false), "other colour / texture");
		for t in [97u8, 8, 74, 4, 15, 13] {
			assert!(!smoke_like(t, 0x0a, rgba(0x20, 0x20, 0x20), false), "{t}");
		}
		for c in [crate::fx_shots::GRAVITY_BOMB, crate::fx_shots::MINI_NUKE, crate::fx_shots::SEEKER, crate::wfx_bouncer::BOMBLET] {
			assert!(blast_r(c) >= 2.0, "{c:#x}");
		}
		assert_eq!(blast_r(0x1234), 0.0);
	}

	/// [b134 SC] Only smoke born near a fresh spot is hidden, and it stays hidden while it lives; smoke already there (a trail),
	/// smoke far away and smoke after the spot's time stay; a slot that turns into something else is handed again.
	#[test]
	fn newborn_smoke_near_a_blast_hides_and_stays() {
		let t0 = 100u64;
		let spot = Spot { pos: [0.0, 0.0, 0.0], r: 3.0, at: t0 };
		assert!(near(&spot, [4.0, 0.0, 5.0]) && !near(&spot, [6.0, 0.0, 0.0]) && !near(&spot, [0.0, 0.0, -3.0]) && !near(&spot, [0.0, 0.0, 10.0]));
		let smoke = rgba(0x70, 0x50, 0x30);
		let mut seen = Seen::default();
		seen.last.insert((7, 23, 0x0a));
		let mut p = Pass { on: true, vol: false, now: t0, spots: vec![spot], seen, next: HashSet::new() };
		assert_eq!(p.retype(7, 23, 0x0a, smoke, [0.0; 3]), 23, "a trail puff born before the blast");
		assert_eq!(p.retype(8, 23, 0x0a, smoke, [1.0, 0.0, 2.0]), TY_BLAST_SMOKE, "born near the blast");
		assert_eq!(p.retype(9, 23, 0x0a, smoke, [30.0, 0.0, 0.0]), 23, "far away");
		assert_eq!(p.retype(10, 97, 0x0a, rgba(0xf0, 0x80, 0x10), [0.0; 3]), 97, "the fire");
		// The next redraw, no spot any more: slot 8 stays hidden, a new puff is handed.
		let next = std::mem::take(&mut p.next);
		p.seen.hidden.retain(|k, _| next.iter().any(|n| n.0 == *k));
		p.seen.last = next;
		p.spots.clear();
		assert_eq!(p.retype(8, 23, 0x0a, smoke, [1.0, 0.0, 3.0]), TY_BLAST_SMOKE);
		assert_eq!(p.retype(11, 23, 0x0a, smoke, [1.0, 0.0, 2.0]), 23);
		assert_eq!(p.retype(8, 15, 0x0a, rgba(0xf0, 0x80, 0x10), [1.0, 0.0, 3.0]), 15, "slot 8 is an ember now");
		assert!(!p.seen.hidden.contains_key(&8));
		let off = Pass { on: false, vol: false, now: t0, spots: vec![spot], seen: Seen::default(), next: HashSet::new() };
		let mut off = off;
		assert_eq!(off.retype(12, 23, 0x0a, smoke, [0.0; 3]), 23, "Original: nothing");
	}
}

#[cfg(test)]
mod field_clock_tests {
	use super::*;

	/// [b136 W4] RV135 m2: the field counter runs through a pause, the hide's clock does not: 1000 paused fields age nothing.
	#[test]
	fn a_pause_does_not_move_the_world_clock() {
		let mut c = Clock::default();
		for f in 100..=110 {
			c.advance(f, false);
		}
		let before = c.world(110);
		for f in 111..=1110 {
			c.advance(f, true);
		}
		assert_eq!(c.world(1110), before, "the hide's age after 1000 paused fields");
		c.advance(1111, false);
		assert_eq!(c.world(1111), before + 1, "one world field after the pause");
	}

	/// [b135 W2] A hidden slot ages in fields: a pause (the same field over and over) never gives it back; KEEP_FIELDS later it is.
	#[test]
	fn a_pause_does_not_age_the_hide() {
		let smoke = u32::from_le_bytes([0x70, 0x50, 0x30, 0x80]);
		let mut seen = Seen::default();
		seen.hidden.insert(5, 100);
		seen.last.insert((5, 23, 0x0a));
		let mut p = Pass { on: true, vol: false, now: 100, spots: vec![], seen, next: HashSet::new() };
		for _ in 0..1000 {
			assert_eq!(p.retype(5, 23, 0x0a, smoke, [0.0; 3]), TY_BLAST_SMOKE, "same field: no time passes");
		}
		p.now = 100 + KEEP_FIELDS + 1;
		assert_eq!(p.retype(5, 23, 0x0a, smoke, [0.0; 3]), 23, "after KEEP_FIELDS fields");
	}
}
