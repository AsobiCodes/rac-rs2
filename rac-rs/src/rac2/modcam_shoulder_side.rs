//! [b87 S] Strafe aiming "Shoulder" for R&C2 (Options -> Camera -> Strafe aiming: Raised / Shoulder / Off, keys `strafe=on` +
//! `aimcam=shoulder` as R&C1). Port of R&C1's `rac1/retail/modcam/shoulder.rs` (R&C1's file stays untouched; rac2 never names rac1):
//! while the strafe aim is held the Modern camera eases to a point behind and to the RIGHT of Ratchet, closer than the normal orbit,
//! so he stands left of the centre and the reticle (the screen centre) lies just beside and above his head. R&C1's Steady is not
//! ported (it imitates R&C2's own strafe camera, which is the row's Off here).
//!
//! How it fits `modcam_pose.rs` `Cam::step`: the camera still orbits one pivot (the point at the screen centre). Raised lifts that
//! pivot `AIM_LIFT` (`modcam_shoulder.rs`); Shoulder lifts it less (`LIFT`, through `Sh::lift_params`) and moves it sideways along the
//! camera's right with a shorter boom (`Sh::apply`). Everything blends in and out with the lift's own field count (`BLEND_S` seconds,
//! smoothstep), so no pose jumps when the aim starts or ends; switching Raised <-> Shoulder while the aim is held eases through
//! `Sh::mix`. Mouse / right stick turn the yaw and pitch exactly as in Raised. Every rate is in seconds, so PAL and USA agree.
//!
//! Raised and Off stay bit for bit what they were: with `mix` 0 and the row not on Shoulder the lift parameters are `AIM_LIFT`,
//! `AIM_BLEND`, `AIM_CAP_STEP` exactly, `apply` hands the pivot and the boom goal back untouched without a probe, and the boom's
//! release is `RELEASE` (tests below and in `modcam_pose_tests.rs`).
//!
//! Aim: the shifted pivot lies on the camera's centre ray, and the reticle shot (`aim_point` / `aim_shot` / `aim_hero`) casts along the
//! RENDER camera's centre ray, so the shot goes to the point under the circle with no change there.
//!
//! Walls: a probe from the unshifted pivot toward the right looks `LOOK` beyond where the shift would end, and four LEAD probes (rays
//! angled `LEAD` metres forward and back at the same reach) see a pillar, doorframe or corner edge coming before it reaches the side
//! line. A lead probe counts walls only (`lead_d`: an enemy ahead on the reticle line must not slide the camera), and the nearest lead
//! contact is held `HOLD_S` (`hold_lead`) so a thin post that each probe sees for a field keeps the pull going. The probes are the
//! game's own segment test (`modcam_probe::RetailProbe`, which puts back everything it touches). The wanted shift is the free room (the
//! nearest contact, projected on the right) minus `MARGIN`, entered through a smooth knee (`soft_min`), and the shift eases to it on a
//! fast spring (`TAU_IN`; growing back `TAU_OUT`). A wall (terrain or a moby's triangle mesh: `Probe::seg_hard`) that the side line
//! itself meets closer than the shifted pivot ends there at once (never a pivot behind a wall: `ease_side`); one merely within `HARD`
//! of it pulls the shift in at most `CLAMP_RATE`. A moby primitive (enemy) only moves the wanted shift. The boom from the shifted pivot
//! to the eye runs the normal wall pull-in and rise logic of `Cam::boom`.
use crate::modcam_pose::{add3, dot3, k_of, scale3, sub, Probe, RELEASE, V3};
use crate::modcam_shoulder::{AIM_BLEND, AIM_CAP_STEP, AIM_LIFT};
use rac_engine::pcopts::PcOptions;

/// Sideways offset of the screen-centre pivot from Ratchet (m, to the camera's right): the larger, the further left of centre he stands.
pub const SIDE: f32 = 1.3;
/// Boom length (m) from the pivot to the eye while aiming (the player's orbit is about 5-6 m).
pub const DIST: f32 = 3.7;
/// Height (m) of the pivot above the orbit pivot: Raised lifts 1.5, Shoulder keeps the reticle near his head.
pub const LIFT: f32 = 0.85;
/// Room the wanted shift keeps between the shifted pivot and a wall at his side (m).
const MARGIN: f32 = 0.3;
/// The shifted pivot keeps this far from a wall the side line meets (m): closer than that the shift is pulled in at `CLAMP_RATE`.
const HARD: f32 = 0.15;
/// How fast (m/s) the shift may be pulled in to keep `HARD` from a wall; only a wall the shifted pivot is already past ends it at once.
const CLAMP_RATE: f32 = 6.0;
/// Forward offsets (m) of the lead probes' end points at the full reach: each is cast both forward and back.
const LEAD: [f32; 2] = [1.0, 2.0];
/// How far beyond the shift the side probe looks, and the width of the knee the wanted shift retreats through (m).
const LOOK: f32 = 0.6;
/// Smoothing time (s) of the shift toward a smaller wanted value (a wall coming) and toward a larger one (the wall let go).
const TAU_IN: f32 = 0.1;
const TAU_OUT: f32 = 0.25;
/// Seconds a lead contact is held after it was last the nearest (`hold_lead`).
const HOLD_S: f32 = 0.2;
/// Seconds of the blend in and out (Raised keeps its 12 fields, `AIM_BLEND`).
const BLEND_S: f32 = 0.24;
/// Boom release (m/s) while the aim blends out and the boom has not reached its goal (the normal `RELEASE` is 0.1 m a field).
const RELEASE_OUT: f32 = 15.0;
/// The length of a PAL field (s): the unit the Raised constants were tuned in.
const PAL_DT: f32 = 0.02;
/// The options-file key and its Shoulder value (R&C1's).
pub const KEY: &str = "aimcam";
pub const SHOULDER: &str = "shoulder";

/// The options file says Shoulder: `strafe` on and `aimcam=shoulder` (any other `aimcam`, R&C1's `steady` included, is Raised).
pub fn from_opts(o: &PcOptions) -> bool {
	o.strafe_on() && o.extra_get(KEY).is_some_and(|v| v.trim().eq_ignore_ascii_case(SHOULDER))
}

/// The aim lift's per-field parameters (`modcam_shoulder::Lift::step_with`): the lift at full aim, the blend in fields, the ceiling
/// cap's step (m a field). `RAISED` = the constants of Raised.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiftParams {
	pub max: f32,
	pub blend: u32,
	pub cap_step: f32,
}

impl LiftParams {
	pub const RAISED: LiftParams = LiftParams { max: AIM_LIFT, blend: AIM_BLEND, cap_step: AIM_CAP_STEP };
}

/// What Shoulder holds between fields (in `Cam`): `mix` (0 = Raised ... 1 = Shoulder, eases when the row changes), the sideways shift
/// in force after the wall test (infinity = not set: the next aim takes the wanted value at once), whether the boom is still growing
/// back fast after a Shoulder aim, the held lead contact, the row (`on`) and the blend length of this field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sh {
	mix: f32,
	side: f32,
	out: bool,
	hold: Hold,
	on: bool,
	blend: u32,
}

impl Sh {
	pub const ZERO: Sh = Sh { mix: 0.0, side: f32::INFINITY, out: false, hold: Hold::NONE, on: false, blend: AIM_BLEND };

	/// The row this field (`modcam_hand`, from the options): true = Shoulder.
	pub fn set_on(&mut self, on: bool) {
		self.on = on;
	}

	/// The aim ends (hand-back to retail, a seed, a load): no shift; the next aim starts afresh in the row's mode.
	pub fn reset(&mut self) {
		*self = Sh { mix: if self.on { 1.0 } else { 0.0 }, on: self.on, ..Sh::ZERO };
	}

	/// [b88 F, review b87 B M1] The words a quick save keeps (mix, side, out, the held lead contact): without them a load next to a
	/// wall, or during the boom's fast regrow, started the shift afresh and the loaded game differed from the saved one for 5..20 fields.
	/// The row (`on`) and the blend length are set again every field.
	pub const WORDS: usize = 5;

	pub fn pack(&self) -> [u32; Sh::WORDS] {
		[self.mix.to_bits(), self.side.to_bits(), u32::from(self.out), self.hold.d.to_bits(), self.hold.left]
	}

	/// Lays saved words over this state (the row stays this session's).
	pub fn unpack(&mut self, w: [u32; Sh::WORDS]) {
		self.mix = f32::from_bits(w[0]);
		self.side = f32::from_bits(w[1]);
		self.out = w[2] != 0;
		self.hold = Hold { d: f32::from_bits(w[3]), left: w[4] };
	}

	/// The sideways shift in force (m; infinity = not set), for the log.
	pub fn side(&self) -> f32 {
		self.side
	}

	/// One field of the mode blend (`mix` toward the row) and the lift parameters for it: Raised's constants exactly at `mix` 0 with
	/// the row not on Shoulder, whatever the field rate.
	pub fn lift_params(&mut self, dt: f32) -> LiftParams {
		let target = if self.on { 1.0 } else { 0.0 };
		let step = 1.0 / raised_params(self.mix, self.on, dt).0 as f32;
		self.mix += (target - self.mix).clamp(-step, step);
		let (blend, cap_step) = raised_params(self.mix, self.on, dt);
		self.blend = blend;
		LiftParams { max: max_lift(self.mix, LIFT), blend, cap_step }
	}

	/// The shoulder pivot and boom goal for this field, given the pivot `Cam::step` orbits (after the lift), the camera's right and
	/// forward on the ground (`right` = minus row 1 at pitch 0), the lift's field count `aim_t` and the normal boom goal `goal_len`.
	/// `len` / `safe` = the boom in force and the last wall test's safe reach (for the fast release after an aim). Raised / Off or no
	/// aim in progress: both unchanged, no probe.
	#[allow(clippy::too_many_arguments)]
	pub fn apply(&mut self, p: &mut dyn Probe, pivot: V3, right: V3, fwd: V3, aim_t: u32, goal_len: f32, len: f32, safe: f32, dt: f32) -> (V3, f32) {
		let mix = self.mix;
		if inert(mix, aim_t) {
			self.out = idle_out(mix, self.out, len, goal_len, safe);
			(self.side, self.hold) = (f32::INFINITY, Hold::NONE);
			return (pivot, goal_len);
		}
		let t = std::time::Instant::now();
		let (main, lead) = probes(p, pivot, right, fwd, SIDE + MARGIN + LOOK);
		PROBE_US.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
		PROBE_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		let held = hold_lead(&mut self.hold, &lead, hold_fields(dt));
		self.side = ease_side(self.side, SIDE, main, &[held], rates(dt)).0;
		let w = ease_k(aim_t, self.blend) * mix;
		self.out = true;
		(add3(pivot, scale3(right, self.side * w)), goal(goal_len, 0.0, DIST, w))
	}

	/// How far the boom may grow back in a field (m): `RELEASE`, faster after a Shoulder aim until the boom has reached its goal.
	pub fn release(&self, aiming: bool, dt: f32) -> f32 {
		release_rate(self.out, aiming, dt)
	}
}

static PROBE_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROBE_N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// [b88 F, review b87 B M4] The cost of the five side probes (`apply`): (mean us per field, fields) since the last call, then the
/// counters start again. For the RAC2_CAM_LOG=1 status line; (0, 0) = no Shoulder aim ran.
pub fn probe_cost_take() -> (f32, u64) {
	use std::sync::atomic::Ordering::Relaxed;
	let (ns, n) = (PROBE_US.swap(0, Relaxed), PROBE_N.swap(0, Relaxed));
	(if n == 0 { 0.0 } else { ns as f32 / n as f32 / 1000.0 }, n)
}

/// Fields of the blend: Raised keeps `AIM_BLEND`; Shoulder (and the ease between the two) takes `BLEND_S` seconds at this field rate.
fn blend_fields(dt: f32) -> u32 {
	((BLEND_S / dt.max(1e-3)).round() as u32).max(1)
}

/// The blend length in fields and the ceiling cap's step (m a field). At `mix` 0 with the row not on Shoulder (Raised / Off) they are
/// `AIM_BLEND` and `AIM_CAP_STEP` exactly, whatever the field rate.
fn raised_params(mix: f32, on: bool, dt: f32) -> (u32, f32) {
	let blend = if mix > 0.0 || on { blend_fields(dt) } else { AIM_BLEND };
	(blend, if mix > 0.0 { AIM_CAP_STEP * dt / PAL_DT } else { AIM_CAP_STEP })
}

/// The pivot lift at full aim: Raised `AIM_LIFT` exactly at `mix` 0, `lift` at 1.
fn max_lift(mix: f32, lift: f32) -> f32 {
	if mix > 0.0 {
		AIM_LIFT + (lift - AIM_LIFT) * mix
	} else {
		AIM_LIFT
	}
}

/// The smoothstep share of the blend `aim_t` of `blend` fields has reached.
fn ease_k(aim_t: u32, blend: u32) -> f32 {
	let t = (aim_t as f32 / blend.max(1) as f32).min(1.0);
	t * t * (3.0 - 2.0 * t)
}

/// Smooth minimum of `a` and `b` over a knee of width `w`: equals the smaller one when they differ by `w` or more, dips at most
/// `w / 4` below it where they meet, slope at most 1 in either argument.
fn soft_min(a: f32, b: f32, w: f32) -> f32 {
	let h = (w - (a - b).abs()).max(0.0) / w;
	a.min(b) - h * h * w * 0.25
}

/// What the side line (pivot -> shifted pivot and `LOOK` beyond) first meets: `d` its distance along the shift direction, `hard` a
/// wall (terrain or a moby's triangle mesh: door, gate, bridge) and not an enemy / crate primitive that moves.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Contact {
	d: f32,
	hard: bool,
}

/// The spring and clamp rates of one field.
#[derive(Clone, Copy)]
struct Rates {
	/// Share of the gap a shrinking / growing shift closes in a field.
	k_in: f32,
	k_out: f32,
	/// Most (m) a field the shift is pulled in to keep `HARD` from a wall.
	clamp: f32,
}

fn rates(dt: f32) -> Rates {
	Rates { k_in: k_of(dt, TAU_IN), k_out: k_of(dt, TAU_OUT), clamp: CLAMP_RATE * dt }
}

/// One field of the sideways shift: `(shift, snapped)`. `cur` is the shift in force (infinity = not set), `side` the full shift,
/// `main` the first contact of the side line, `lead` the distances (along the shift direction) of the lead probes' contacts
/// (non-finite = none). The wanted shift is the free room to the NEAREST of them less `MARGIN`, through the knee; `cur` eases to it
/// with `k_in` (shrinking) or `k_out` (growing). A wall on the side line itself keeps `HARD` from the shifted pivot: closer than
/// that `cur` is pulled in at most `clamp` a field; only when the shifted pivot is already PAST the wall (`d < cur`) does `cur`
/// end at `d - HARD` at once (`snapped`).
fn ease_side(cur: f32, side: f32, main: Option<Contact>, lead: &[f32], r: Rates) -> (f32, bool) {
	let main = main.filter(|h| h.d.is_finite());
	let free = |d: f32| soft_min(d - MARGIN, side, LOOK).clamp(0.0, side);
	let near = main.iter().map(|h| h.d).chain(lead.iter().copied().filter(|d| d.is_finite()));
	let want = near.fold(side, |w, d| w.min(free(d)));
	let cur = if cur.is_finite() { cur.min(side) } else { want };
	let cur = cur + (want - cur) * if want < cur { r.k_in } else { r.k_out };
	let Some(wall) = main.filter(|h| h.hard) else { return (cur, false) };
	let room = (wall.d - HARD).max(0.0);
	if wall.d < cur {
		(room, true)
	} else {
		(if cur > room { (cur - r.clamp).max(room) } else { cur }, false)
	}
}

/// The boom goal at blend share `w`: the normal goal `g`, but its orbit part (`g` less a framing pull-back `frame_len`, 0 on R&C2:
/// no lock-on framing) capped at `dist`.
fn goal(g: f32, frame_len: f32, dist: f32, w: f32) -> f32 {
	let base = (g - frame_len).max(0.0);
	g + (base.min(dist) - base) * w
}

/// No shoulder this field (Raised / Off, or the aim is not in progress): `apply` hands the pivot and the boom goal back untouched.
fn inert(mix: f32, aim_t: u32) -> bool {
	mix <= 0.0 || aim_t == 0
}

/// `Sh::out` while inert: only a Shoulder blend-out (mix > 0) that has not yet got the boom back to its goal / last safe length.
fn idle_out(mix: f32, out: bool, len: f32, goal_len: f32, safe: f32) -> bool {
	mix > 0.0 && out && len + 1e-3 < goal_len.min(safe)
}

/// A lead probe's distance: only a wall (`hard`) counts. An enemy or crate primitive on a lead ray (it crosses the reticle line
/// about 1.2 m ahead) must not slide the camera off the target he is aiming at; the side line still sees it softly.
fn lead_d(contact: Option<Contact>) -> f32 {
	contact.filter(|h| h.hard).map_or(f32::INFINITY, |h| h.d)
}

/// The nearest lead contact of the last `HOLD_S` seconds (`d`, infinity = none) and the fields left before a farther one may replace it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
	d: f32,
	left: u32,
}

impl Hold {
	const NONE: Hold = Hold { d: f32::INFINITY, left: 0 };
}

/// Fields of the lead hold at this field rate (10 PAL, 12 USA).
fn hold_fields(dt: f32) -> u32 {
	((HOLD_S / dt.max(1e-3)).round() as u32).max(1)
}

/// The lead distance the wanted shift follows: the nearest of the lead probes now, held `fields` after it was last the nearest
/// (a closer or equal contact takes over at once; a farther one only after the hold ran out; no contact at all lets go after it).
fn hold_lead(h: &mut Hold, lead: &[f32], fields: u32) -> f32 {
	let now = lead.iter().copied().filter(|d| d.is_finite()).fold(f32::INFINITY, f32::min);
	if now <= h.d || h.left == 0 {
		*h = Hold { d: now, left: fields };
	} else {
		h.left -= 1;
	}
	h.d
}

/// The side line's first contact (None: free to the end) and the lead probes' contacts projected on `right` (infinity = none).
fn probes(p: &mut dyn Probe, pivot: V3, right: V3, fwd: V3, reach: f32) -> (Option<Contact>, [f32; 2 * LEAD.len()]) {
	let mut cast = |off: f32| {
		let (h, hard) = p.seg_hard(pivot, add3(add3(pivot, scale3(right, reach)), scale3(fwd, off)))?;
		Some(Contact { d: dot3(sub(h, pivot), right), hard })
	};
	let main = cast(0.0);
	let mut lead = [f32::INFINITY; 2 * LEAD.len()];
	for (slot, off) in lead.iter_mut().zip(LEAD.iter().flat_map(|&l| [l, -l])) {
		*slot = lead_d(cast(off));
	}
	(main, lead)
}

fn release_rate(out: bool, aiming: bool, dt: f32) -> f32 {
	if out && !aiming {
		(RELEASE_OUT * dt).max(RELEASE)
	} else {
		RELEASE
	}
}

#[cfg(test)]
#[path = "modcam_shoulder_side_tests.rs"]
mod tests;
