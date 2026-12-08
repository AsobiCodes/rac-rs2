//! [PC] Late mouse look (rac-rs2#17, ledger R24, build 73 L2; R&C1's `retail/modcam/late_look.rs`, GitHub rac-rs#63): the drawn
//! camera turns by the mouse turn the drawn picture does not hold yet, so a mouse turn reaches the screen in the frame it was made
//! instead of two to four frames later.
//!
//! Why the delay was there (measured in b73\l, build 72 Static, live run `runs\live\b72_static_mouse`): the game's RAM turns in the
//! field that takes the counts, but the window draws the scene the newest GS picture belongs to (host/gs_sync.rs: field `done - 1`,
//! the game runs 0..1 field ahead of the GS) and frame smoothing then blends the field before into it from alpha 0: the first moved
//! presented frame came 48 ms after the input's field ran, the full turn 87 ms.
//!
//! What this file does (display only: the game, its RAM and its timing are untouched; a redraw without mouse counts draws exactly
//! what it drew before, bit for bit): `modcam_ui` keeps the counts of the last fields handed to the game (`Ring`) and the counts not
//! handed out yet; the scene of field S holds pad field S - 1 (host/game.rs sends the scene after `field += 1`), so the blend of
//! scenes S - 1 -> S at `alpha` misses `(1 - alpha)` of pad field S - 1's turn and the turn of every pad field >= S.
//! [b74 M, review A M1] The follow hand (`modcam_hand`) publishes after each field it drove (`Ring::publish`): what the mouse does
//! to its camera (`Drive`: the turn per count from the field's gains, the boom length, the pitch room) and the angles of the pose it
//! WROTE, kept per field as the change from the field before (with its own pitch stop, the wall rise, Smooth's bias and the look fade
//! in it), on each axis only where that field's mouse counts are not zero. The missing turn is the sum of those applied changes
//! over the fields the drawn blend misses, plus the gains times the counts the hand has not taken yet (the field running now, the
//! window's) inside the pitch room the newest field left; the shown pitch (the drawn view's own + the late turn) stays inside
//! `PITCH`. `apply` turns the drawn view by it: yaw about world z, pitch about the view's own right axis, the eye orbiting the
//! boom's pivot (eye + forward x boom length). When the fields land the blend holds the same turn and the missing turn has shrunk by
//! it, so the picture does not jump, and a turn the hand dropped at its stop is never shown. Modern camera (Static / Smooth) only:
//! Classic, first person, a retail-driven pose, a blend back and a tilted orbit frame publish no drive; a held (frozen) or paused
//! scene and a hand that missed a field (retail stopped calling the follow update) turn nothing. RAC2_LATE_LOOK=0: off.
//! [b75 M] Walls: the orbit never puts the eye where the hand's own wall test would not. Right after its wall test each field the
//! hand runs four more tests with the same probe (`walls_of`: the up stop, the down stop, `YAW_MAX` to each side) and publishes the
//! planes it found with the drive; `turn_view_in` shortens the orbit in front of them with the hand's margin (b74 tour
//! `b74_ml_stop`: a flick up into the stop drew the eye 2.4 m under the floor for one frame at 99.x). The tests are RAM-neutral
//! (`modcam_probe` restores everything); RAC2_LATE_LOOK=0 runs none. The pivot is found with the DRAWN view's boom (`Ring::drawn_len`:
//! the booms the hand wrote in the two fields the blend shows), the eye then orbits it at the newest boom (`lens`): a boom that just
//! shortened put the pivot estimate 5.2 m behind the hero at 100.x of the same scene.

use crate::modcam_pose::{Gains, PITCH, Probe, V3, dot3, eye, scale3, sub, turn, wrap};
use crate::scene::View;
use rac_engine::fmath::Fm;
use std::sync::atomic::{AtomicBool, Ordering};

/// The most yaw the late turn adds (rad, R&C1's): a fast flick shows the rest as before (blended in over the next fields).
pub const YAW_MAX: f32 = 0.6;
/// Fields of counts kept (`Ring`): more than the window ever trails the game.
const KEEP: usize = 16;
/// [b74 M n1] Pad fields after the last mouse count that the side restore stays asked for (`Ring::armed`, about 5 s): the game
/// thread then has the side-only mobies in the scenes the first late turn of a flick is drawn on (smoothing Off).
/// [b75 M 7c] Its cost, measured (b75\m\runs\cut, fg1 0357 Static, smoothing Off, lockstep, RAC2_CULL_TIME=1, non-PGO find-out exe):
/// the Cut of the about 746 mobies the game left out per field takes 21..26 us per field on average (max 107 us over 350 fields),
/// 0.15 % of a 16.7 ms field and under the 150 us bar the wall tests were held to; smoothing On (the default) pays it every field
/// anyway. Kept at 250: a shorter arm only drops the side-only mobies of a flick after a short rest.
const ARM: u32 = 250;

/// What the follow hand's newest field says about the mouse and the camera (`modcam_hand`, after each field).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
	/// The Modern camera wrote its pose from the mouse in that field (live, no blend back, flat orbit frame).
	pub on: bool,
	/// The pad field it ran in (`modcam_ui::current().0`).
	pub field: u32,
	/// Boom length (m): the eye orbits the point this far ahead of it.
	pub len: f32,
	/// The hand's yaw (+ = left) per x count and its pitch (+ = down) per y count (rad), speed rows and Reversed options included.
	pub k: [f32; 2],
	/// Pitch room (rad, >= 0) up (toward `PITCH.0`) and down (toward `PITCH.1`) before the camera's own pitch stop.
	pub room: [f32; 2],
	/// [b75 M] The walls the late turn must not put the eye through (`walls_of`): planes [nx, ny, nz, c] (unit normal from the pivot
	/// toward the plane, c = n . a point on it); a zero normal = none.
	pub walls: [[f32; 4]; 4],
	/// [b76 M] How the late turn uses `walls` (`WallFrame`).
	pub frame: WallFrame,
	/// [b88 F, review b87 B M3] The Shoulder aim's sideways shift of the pivot (m, 0 = none): the pivot the hand orbits stands this far
	/// to the camera's right of Ratchet, and at the next field it stands there again for the NEW yaw, so the late turn swings it with
	/// the yaw (`turn_view_shifted`) instead of keeping it where the drawn view had it (a fast flick: side x dyaw per field).
	pub shift: f32,
}

/// [b76 M] The facts the late turn needs besides the planes: the pivot the hand's tests ran from, the active mode's own boom floor,
/// and whether the tests were skipped (review b75 A M-n1 / M-n2 / M-m1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WallFrame {
	/// The pivot `walls_of` tested from (the newest field's; None = not known: no rise allowance).
	pub piv: Option<[f32; 3]>,
	/// Smooth's boom floor min(0.2, half the contact) (`modcam_pose::reach`); false = Static's `MIN_LEN` 0.2.
	pub smooth: bool,
	/// The hand skipped its four wall tests (no mouse count seen yet this session, `modcam_ui::mouse_seen`): the redraws of the
	/// first flick before the next field ran them add no late turn (`late_of`; no orbit through an unknown wall).
	pub skipped: bool,
}

/// [b76 M, review b75 A M-n2] How far (m) the drawn view's pivot may lie past the newest field's plane on the side the newest pivot
/// left it (a hero rising onto a ledge or a lift: the planes are taken at the newest field, the drawn view shows a field or two
/// before): about two fields of a fast rise. Past that the pivot estimate is wrong and the view turns in place. [b77 K1] It only
/// decides orbit or in place (`orbit_len`); the boom cap uses the true gap.
const RISE: f32 = 0.5;

/// The drive of one follow step: `written` = the hand wrote a Modern pose this field; `live` / `blending` = the camera's state after
/// it; `flat` = the orbit frame is the world's (the hero's up is world z); `len` / `pitch` = the camera's boom and orbit pitch.
#[allow(clippy::too_many_arguments)]
pub fn drive_of(field: u32, written: bool, live: bool, blending: bool, flat: bool, len: f32, pitch: f32, g: &Gains) -> Drive {
	let on = written && live && !blending && flat && len.is_finite() && len > 0.0 && pitch.is_finite();
	if !on {
		return Drive { field, ..Drive::default() };
	}
	// `turn` is linear in the counts with the stick at rest: one count each way is the gain.
	let (ky, kp) = (turn([1, 0], [0.0; 2], g).0, turn([0, 1], [0.0; 2], g).1);
	Drive { on, field, len, k: [ky, kp], room: [(pitch - PITCH.0).max(0.0), (PITCH.1 - pitch).max(0.0)], ..Drive::default() }
}

/// [b75 M] Game thread, right after the hand's own wall test (`modcam_hand::walled_run`, flat orbit frame only): the walls a late turn
/// must not put the eye through, from four segment tests of the hand's probe from `at` = (pivot, yaw, written pitch, boom goal) out to
/// the boom goal: the eye at the up stop (`PITCH.0`) gives the floor, at the down stop (`PITCH.1`) the ceiling (both horizontal
/// through the hit), the yaw `YAW_MAX` to each side at the written pitch a side wall (vertical and parallel to the boom through the
/// hit). Exact for flat floors, ceilings and corridors; a back wall needs none (a turn away from it only adds room, and the boom is
/// never lengthened). The order of `Drive::walls`: floor, ceiling, left, right; no hit = none.
pub fn walls_of(p: &mut dyn Probe, at: (V3, f32, f32, f32)) -> [[f32; 4]; 4] {
	let (piv, yaw, pitch, goal) = at;
	let mut w = [[0.0f32; 4]; 4];
	if !(goal > 0.0 && goal.is_finite() && yaw.is_finite() && pitch.is_finite() && piv.iter().all(|x| x.is_finite())) {
		return w;
	}
	let plane = |n: V3, h: V3| [n[0], n[1], n[2], dot3(n, h)];
	if let Some(h) = p.seg(piv, eye(piv, yaw, PITCH.0, goal)) {
		w[0] = plane([0.0, 0.0, -1.0], h);
	}
	if let Some(h) = p.seg(piv, eye(piv, yaw, PITCH.1, goal)) {
		w[1] = plane([0.0, 0.0, 1.0], h);
	}
	// The horizontal unit across the boom (the camera's left row at this yaw), signed toward the hit.
	let (sy, cy) = yaw.fsin_cos();
	let across = [-sy, cy, 0.0];
	for (k, s) in [(2, 1.0f32), (3, -1.0)] {
		if let Some(h) = p.seg(piv, eye(piv, yaw + s * YAW_MAX, pitch, goal)) {
			let side = dot3(across, sub(h, piv));
			if side.abs() >= 1e-3 {
				w[k] = plane(scale3(across, side.signum()), h);
			}
		}
	}
	w
}

/// One pad field in the ring: its number, the counts it took, and once the hand ran for it the turn its written pose made with them
/// (yaw, pitch; 0 on an axis without counts) and its boom (m; 0 = no pose written / not run yet).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
	n: u32,
	look: [i16; 2],
	hand: Option<[f32; 2]>,
	/// [b75 M] The boom of the pose the hand wrote in this field (`Drive::len`; `Ring::drawn_len`).
	len: f32,
}

/// The mouse counts of the last `KEEP` pad fields handed to the game (`modcam_ui::take_ui`, Modern camera only), what the hand made
/// of them (`publish`) and its newest drive. One lock (`modcam_ui`) holds all of it, so a redraw sees one consistent state.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
	buf: [Option<Entry>; KEEP],
	/// The newest pad field pushed.
	newest: Option<u32>,
	/// The newest pad field whose counts were not zero (`armed`).
	moved: Option<u32>,
	/// The hand's newest drive and the (field, yaw, pitch) of the pose it wrote then (None: no Modern pose, a drive off).
	drive: Drive,
	pose: Option<(u32, [f32; 2])>,
	/// [b75 M n1] The pose of the newest field before `pose`'s: a second publish in one field turns against it, not against the first.
	base: Option<(u32, [f32; 2])>,
}

impl Ring {
	pub const fn new() -> Ring {
		let drive = Drive { on: false, field: 0, len: 0.0, k: [0.0; 2], room: [0.0; 2], walls: [[0.0; 4]; 4], frame: WallFrame { piv: None, smooth: false, skipped: false }, shift: 0.0 };
		Ring { buf: [None; KEEP], newest: None, moved: None, drive, pose: None, base: None }
	}

	/// Pad field `n` took `look` (`take_ui`, before the field runs).
	pub fn push(&mut self, n: u32, look: [i16; 2]) {
		self.buf[n as usize % KEEP] = Some(Entry { n, look, hand: None, len: 0.0 });
		self.newest = Some(n);
		if look != [0, 0] {
			self.moved = Some(n);
		}
	}

	/// The hand ran for pad field `d.field`: its drive, the (yaw, pitch) of the pose it wrote (None: none written / no drive), and
	/// whether the camera seeded in that field (the pose jumped: no turn of the mouse's in it). The field's entry keeps the change of
	/// the written pose from the field before, on the axes the field had counts for.
	pub fn publish(&mut self, d: Drive, pose: Option<[f32; 2]>, seeded: bool) {
		let pose = pose.filter(|q| d.on && q.iter().all(|x| x.is_finite()));
		// [b75 M n1] A second publish for the same field compares with the field before, as the first did.
		let prev = match self.pose {
			Some((pf, _)) if pf == d.field => self.base,
			p => p,
		};
		let turned = match (pose, prev) {
			(Some(q), Some((pf, p))) if !seeded && pf.wrapping_add(1) == d.field => [wrap(q[0] - p[0]), q[1] - p[1]],
			_ => [0.0; 2],
		};
		self.base = prev;
		self.pose = pose.map(|q| (d.field, q));
		self.drive = d;
		if let Some(e) = self.buf[d.field as usize % KEEP].as_mut().filter(|e| e.n == d.field) {
			e.hand = Some([0, 1].map(|i| if e.look[i] != 0 { turned[i] } else { 0.0 }));
			e.len = if pose.is_some() { d.len } else { 0.0 };
		}
	}

	/// The newest drive.
	pub fn drive(&self) -> Drive {
		self.drive
	}

	/// [b75 M] The boom of the drawn view of scene `scene` blended at `alpha`: the booms the hand wrote in pad fields `scene - 2`
	/// (alpha 0) and `scene - 1` (alpha >= 1: exactly that one), blended; None = either field has no written pose in the ring.
	pub fn drawn_len(&self, scene: u64, alpha: f32) -> Option<f32> {
		let s = u32::try_from(scene).ok()?;
		let at = |n: u32| self.buf[n as usize % KEEP].filter(|e| e.n == n).map(|e| e.len).filter(|l| *l > 0.0 && l.is_finite());
		let (a, b) = (at(s.checked_sub(2)?)?, at(s - 1)?);
		Some(if alpha >= 1.0 { b } else { a + (b - a) * alpha.max(0.0) })
	}

	/// The turn (hand yaw + = left, hand pitch + = down) the scene of field `scene` blended at `alpha` (0 = the scene before, 1 = this
	/// one) does not hold yet, with `window` = the window's counts not handed out: the turns the hand's poses made in the rest of pad
	/// field `scene - 1` and every pad field from `scene` to the drive's, plus the gains times the counts of the field the hand has not
	/// run yet and the window's, inside the pitch room of the drive's field (yaw not capped here). None = no drive, a stale one (the
	/// hand missed a pad field the game ran: retail stopped calling the follow update; or the drawn scene holds a field the hand did
	/// not drive), nothing to add. A field number past the newest is a session before: left out.
	pub fn late(&self, window: [f32; 2], scene: u64, alpha: f32) -> Option<[f32; 2]> {
		let (d, newest) = (self.drive, self.newest?);
		if !d.on || newest.wrapping_sub(d.field) > 1 || scene > d.field as u64 + 1 {
			return None;
		}
		// [b75 M n3] The ring no longer holds pad field `scene - 1`: its part of the turn is unknown, so none is added.
		if newest as u64 + 2 > scene + KEEP as u64 {
			return None;
		}
		let rest = 1.0 - alpha.clamp(0.0, 1.0);
		let (mut made, mut raw) = ([0.0f32; 2], window);
		for e in self.buf.iter().flatten() {
			let n = e.n as u64;
			if e.n > newest || n + 1 < scene {
				continue;
			}
			let w = if n + 1 == scene { rest } else { 1.0 };
			if e.n <= d.field {
				let h = e.hand.unwrap_or([0.0; 2]);
				made = [made[0] + h[0] * w, made[1] + h[1] * w];
			} else {
				raw = [raw[0] + e.look[0] as f32 * w, raw[1] + e.look[1] as f32 * w];
			}
		}
		let yaw = made[0] + raw[0] * d.k[0];
		let pitch = made[1] + (raw[1] * d.k[1]).clamp(-d.room[0], d.room[1]);
		(yaw.is_finite() && pitch.is_finite() && (yaw != 0.0 || pitch != 0.0)).then_some([yaw, pitch])
	}

	/// [b74 M n1] The side restore is wanted for the next field: a drive is on and the mouse moved within `ARM` pad fields (or the
	/// window holds counts not handed out yet). Never without mouse counts (the scenes stay as before).
	pub fn armed(&self, window: [f32; 2]) -> bool {
		let (d, Some(newest)) = (self.drive, self.newest) else { return false };
		let moved = window != [0.0, 0.0] || self.moved.is_some_and(|m| m <= newest && newest - m <= ARM);
		d.on && newest.wrapping_sub(d.field) <= 1 && moved
	}
}

impl Default for Ring {
	fn default() -> Ring {
		Ring::new()
	}
}

/// The last `apply` turned the view (host/frame.rs: the side restore of the mobies the game left out at a side plane).
static ACTED: AtomicBool = AtomicBool::new(false);
/// [b74 M n1] The last `apply` found the ring `armed`.
static ARMED: AtomicBool = AtomicBool::new(false);

/// RAC2_LATE_LOOK=0 turns the late mouse look off (read once).
pub fn switch() -> bool {
	static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*S.get_or_init(|| switch_of(std::env::var("RAC2_LATE_LOOK").ok().as_deref()))
}

fn switch_of(v: Option<&str>) -> bool {
	v.is_none_or(|v| v.trim() != "0")
}

/// Game thread, the follow hand after each field (`modcam_hand`): what the mouse did to the camera in that field, the (yaw, pitch)
/// of the pose it wrote, whether the camera seeded in it.
pub fn publish(d: Drive, pose: Option<[f32; 2]>, seeded: bool) {
	crate::modcam_ui::with_ring(|r| r.publish(d, pose, seeded));
}

/// Game thread, the follow hand's early returns (another camera class, no hero, a gate): no drive.
pub fn off(field: u32) {
	publish(Drive { field, ..Drive::default() }, None, false);
}

/// Whether the last redraw turned the view (host/frame.rs `Stage::field`: the side planes of the turned view).
pub fn acted() -> bool {
	ACTED.load(Ordering::Relaxed)
}

/// Whether the game thread should keep the side-only mobies for the next field (host/frame.rs `moby_cull::set_want`): the last redraw
/// turned the view, or the mouse is in use with a drive on.
pub fn side() -> bool {
	ACTED.load(Ordering::Relaxed) || ARMED.load(Ordering::Relaxed)
}

/// Render thread, once per redraw right after frame smoothing (host/frame.rs): the drawn view of scene `field` blended at `alpha`
/// (1.0 = the scene as is) turned by the mouse turn it does not hold yet; `still` = a held (frozen) or paused scene: no turn.
/// Unchanged (bit for bit) without counts, without a drive, with the switch off.
pub fn apply(view: Option<View>, field: u64, alpha: f32, still: bool) -> Option<View> {
	let snap = if switch() && !still { crate::modcam_ui::snapshot() } else { None };
	ARMED.store(snap.as_ref().is_some_and(|(r, w)| r.armed(*w)), Ordering::Relaxed);
	let out = match (view, snap) {
		(Some(v), Some((r, w))) => late_of(&r, w, v, field, alpha).inspect(|t| log_turn(&v, t, lens(&r, field, alpha), field, alpha)),
		_ => None,
	};
	ACTED.store(out.is_some(), Ordering::Relaxed);
	out.or(view)
}

/// [b75 M] RAC2_LATE_LOG=1: one line per redraw the late look turned: the drawn and shown hand pitch (deg), the drive's boom, the
/// drawn view's boom the pivot was found with and the orbit the walls left (m), the shown eye (RAM units / 1024 = m).
fn log_turn(v: &View, t: &View, len: [f32; 2], field: u64, alpha: f32) {
	static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	if !*S.get_or_init(|| std::env::var("RAC2_LATE_LOG").is_ok_and(|v| v.trim() == "1")) {
		return;
	}
	let f = [v.basis[0][2], v.basis[1][2], v.basis[2][2]];
	let piv: [f32; 3] = std::array::from_fn(|i| v.eye[i] + f[i] / norm(f) * len[0]);
	let orbit = norm(std::array::from_fn(|i| t.eye[i] - piv[i]));
	let deg = |x: f32| x.to_degrees();
	eprintln!(
		"rac2: late look field {field} alpha {alpha:.3} pitch {:.3} -> {:.3} deg len {:.3} pivot {:.3} orbit {orbit:.3} eye {:.3?}",
		deg(drawn_pitch(v)),
		deg(drawn_pitch(t)),
		len[1],
		len[0],
		t.eye
	);
}

/// [b75 M] The late turn's [pivot, orbit] booms for scene `scene` at `alpha`: the pivot lies the DRAWN view's boom ahead of its eye
/// (`Ring::drawn_len`; the drive's when the ring lacks it), the eye then orbits it at the drive's (newest) boom. A boom that just
/// shortened (a wall, the floor at the up stop) otherwise put the pivot estimate metres behind the hero.
fn lens(ring: &Ring, scene: u64, alpha: f32) -> [f32; 2] {
	let d = ring.drive().len;
	[ring.drawn_len(scene, alpha).unwrap_or(d), d]
}

/// Pure: view `v` of scene `field` blended at `alpha` turned by what `ring` and the window's counts `window` say is missing; None =
/// nothing to turn.
pub fn late_of(ring: &Ring, window: [f32; 2], v: View, field: u64, alpha: f32) -> Option<View> {
	let d = ring.drive();
	// [b76 M m1] The hand skipped its wall tests (no mouse count seen before that field): the first flick's redraws until the next
	// field show the drawn view as is (as RAC2_LATE_LOOK=0); a turn in place there lost the hero from the picture (b76\m sheet_stop).
	if d.frame.skipped {
		return None;
	}
	let t = ring.late(window, field, alpha)?;
	let (dyaw, dpitch) = clamp_turn(t, drawn_pitch(&v))?;
	Some(turn_view_shifted(v, dyaw, dpitch, lens(ring, field, alpha), &d.walls, d.frame, d.shift))
}

/// Pure: the late turn `t` (yaw, pitch) capped (`YAW_MAX`) and with the shown pitch (`drawn` + late) inside `PITCH` (never further
/// out than the drawn view already is); None = nothing left.
pub fn clamp_turn(t: [f32; 2], drawn: f32) -> Option<(f32, f32)> {
	let yaw = t[0].clamp(-YAW_MAX, YAW_MAX);
	let pitch = t[1].clamp((PITCH.0 - drawn).min(0.0), (PITCH.1 - drawn).max(0.0));
	(yaw.is_finite() && pitch.is_finite() && (yaw != 0.0 || pitch != 0.0)).then_some((yaw, pitch))
}

/// The hand pitch (+ = down) of a drawn view: its forward column's.
pub fn drawn_pitch(v: &View) -> f32 {
	let f = [v.basis[0][2], v.basis[1][2], v.basis[2][2]];
	(-f[2] / norm(f)).clamp(-1.0, 1.0).fasin()
}

/// Pure: view `v` (basis rows = world axes, columns = right, down, forward) pitched by `dpitch` (+ = down: the forward column turns
/// toward the down column about the right one), then turned by `dyaw` about world z (+ = left); with `len` > 0 the eye orbits the
/// point `len` ahead of it (the pivot stays where it is), else it turns in place. Focal lengths and the picture size stay.
pub fn turn_view(v: View, dyaw: f32, dpitch: f32, len: f32) -> View {
	turn_view_in(v, dyaw, dpitch, [len, len], &[])
}

/// [b75 M] `turn_view` with the pivot `len[0]` ahead of the drawn eye, the eye orbiting it at `len[1]` (both > 0, else a turn in
/// place) and the orbit kept in front of the wall planes `walls` (`Drive::walls`): the boom shortens as the hand's wall test would
/// (`orbit_len`); a pivot already past a plane turns the view in place. `[len, len]` without planes in the way = `turn_view` bit for bit.
pub fn turn_view_in(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]]) -> View {
	turn_view_walled(v, dyaw, dpitch, len, walls, WallFrame { piv: None, smooth: true, skipped: false })
}

/// [b76 M] `turn_view_in` with the wall facts of the drive (`WallFrame`: the mode's boom floor, the rise allowance, skipped tests).
pub fn turn_view_walled(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]], wf: WallFrame) -> View {
	turn_view_shifted(v, dyaw, dpitch, len, walls, wf, 0.0)
}

/// [b88 F, review b87 B M3] `turn_view_walled` for a pivot shifted `shift` m to the camera's right of the point the yaw turns about
/// (the Shoulder aim): that shift swings with `dyaw` (rotated about world z with the view), so the shown eye is where the next field's
/// pivot will be. `shift` 0 (or not finite) = `turn_view_walled` bit for bit.
pub fn turn_view_shifted(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]], wf: WallFrame, shift: f32) -> View {
	let col = |j: usize| [v.basis[0][j], v.basis[1][j], v.basis[2][j]];
	let (r, d, f) = (col(0), col(1), col(2));
	let (sp, cp) = dpitch.fsin_cos();
	let f1: [f32; 3] = std::array::from_fn(|i| f[i] * cp + d[i] * sp);
	let d1: [f32; 3] = std::array::from_fn(|i| d[i] * cp - f[i] * sp);
	let (sy, cy) = dyaw.fsin_cos();
	let rz = |a: [f32; 3]| [a[0] * cy - a[1] * sy, a[0] * sy + a[1] * cy, a[2]];
	let cols = [rz(r), rz(d1), rz(f1)];
	let basis: [[f32; 3]; 3] = std::array::from_fn(|i| [cols[0][i], cols[1][i], cols[2][i]]);
	let eye = if len[0] > 0.0 && len[1] > 0.0 {
		let (fl0, fl1) = (norm(f), norm(cols[2]));
		let mut piv: [f32; 3] = std::array::from_fn(|i| v.eye[i] + f[i] / fl0 * len[0]);
		if shift != 0.0 && shift.is_finite() {
			// The camera's right on the ground (world x, y of the view's right column), the shift along it, turned with the yaw.
			let rn = (r[0] * r[0] + r[1] * r[1]).sqrt();
			if rn > 1e-6 {
				let s0 = [r[0] / rn * shift, r[1] / rn * shift];
				piv[0] += (s0[0] * cy - s0[1] * sy) - s0[0];
				piv[1] += (s0[0] * sy + s0[1] * cy) - s0[1];
			}
		}
		match orbit_len(piv, cols[2], fl1, len[1], walls, wf) {
			Some(l) => std::array::from_fn(|i| piv[i] - cols[2][i] / fl1 * l),
			None => v.eye,
		}
	} else {
		v.eye
	};
	View { eye, basis, ..v }
}

/// [b75 M] The boom length (<= `len`) at which the eye `piv - f1 / fl1 x L` stays in front of every wall plane it moves toward, with
/// the active mode's margin (`modcam_pose::reach`: 0.2 m short of the contact, at least Static's `MIN_LEN` 0.2 or Smooth's
/// min(0.2, half of it); [b76 M n1]); None = `piv` is already past a plane (turn in place). Without planes in its way: `len` itself
/// (bit for bit). [b76 M, review b75 A M-m2] The past-the-plane test runs for EVERY plane, also one the eye moves away from or along
/// (a pivot under the floor while the view pitches down), before the planes the eye does not move toward are skipped. [b76 M n2] A
/// pivot past a plane on the side the newest pivot (`wf.piv`) left it by up to `RISE` still orbits while the eye moves away from or
/// along that plane (a rising hero's older drawn pivot under the newest floor); [b77 K1, review b76 A M1] toward it, it turns in
/// place, and the cap always uses the true gap (the rise never moves the eye's stop past the plane). Tests skipped (`wf.skipped`):
/// None (`late_of` never gets here).
fn orbit_len(piv: [f32; 3], f1: [f32; 3], fl1: f32, len: f32, walls: &[[f32; 4]], wf: WallFrame) -> Option<f32> {
	if wf.skipped {
		return None;
	}
	let mut out = len;
	for w in walls {
		let n = [w[0], w[1], w[2]];
		if n == [0.0; 3] {
			continue;
		}
		// How far the drawn pivot lies toward the plane from the newest one (>= 0, at most RISE): the hero moved since.
		let rise = wf.piv.map_or(0.0, |p| dot3(n, sub(piv, p)).max(0.0).min(RISE));
		// [b77 K1, review b76 A M1] The TRUE gap caps the boom; the rise only decides orbit or in place (it never widens the cap,
		// so it hides no pivot-estimate error there either).
		let gap = w[3] - dot3(n, piv);
		if !(gap + rise > 0.0) {
			return None;
		}
		// The eye runs from the pivot along -f1: its speed toward the plane.
		let toward = -dot3(n, f1) / fl1;
		if !(toward > 1e-4) {
			continue;
		}
		// Past the plane (within RISE) and the eye moving toward it: no boom keeps the eye in front, turn in place.
		if !(gap > 0.0) {
			return None;
		}
		let l = gap / toward;
		let floor = if wf.smooth { 0.2f32.min(0.5 * l) } else { 0.2 };
		out = out.min((l - 0.2).max(floor));
	}
	Some(out)
}

fn norm(a: [f32; 3]) -> f32 {
	(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9)
}

#[cfg(test)]
#[path = "late_look_tests.rs"]
mod tests;
