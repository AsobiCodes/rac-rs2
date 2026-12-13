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
//! [b131 C5] Reach in yaw (R&C1's `late_walls.rs`, rac-rs#132): the side planes run parallel to the newest boom through the
//! +-`YAW_MAX` hits, so a sharp edge (a pillar) between the newest yaw and +-0.6 rad was in none of them, and the counts in flight
//! swing the late eye past the newest tested yaw. Six more tests of the same probe at +-0.15 / 0.30 / 0.45 rad (`reach_of`; the
//! +-0.6 ones are the side tests' hits, the middle is the hand's own `safe`) give the boom the hand's rule allows every 0.15 rad;
//! `reach_cap` interpolates it LINEARLY in yaw at the late eye's direction (not the min over the two samples around it: that jumps
//! to the next sample's reach whenever a count is in flight and back when the field lands, the boom pumping while turning slowly
//! along a wall).
//! [b132 L] (RV131 m1, R&C1's `late_walls.rs`) Between a free sample and a hit the line was not conservative (free 5.64, hit 3.61
//! holding 3.41, edge at +0.05, eye at +0.10: 4.15 m, 0.5 m inside the rock): such a bracket caps at the smaller sample for any eye
//! past the newest yaw (`Reach::cap_at`); the line stays between two hits (along a wall) and two free samples. (Tour A F-1: the walls
//! cost ~100 -> ~250 us per field) Only the reach samples this field's mouse turn can reach are tested (`want_of`: about three
//! fields of the turn on its side, 0..3; none while the mouse rests on x; all six when the field before is not known).
//! [b133 L2] (RV132 m1) "Both hit = line" assumed one wall: a back wall, ceiling or floor holding the hand's own boom next to a
//! pillar hit at the next sample put the eye ~0.4 m into the pillar. Two hits are joined by the line only when their holds differ
//! by <= 0.1 m or their contacts are in line with the nearest other tested hit (`Reach::one_wall`), else the smaller. (RV132 m2)
//! The smaller is ramped in over 1.5 mrad from each sample (`edge`): a late eye a float hair past the newest yaw no longer flips the
//! boom to the neighbour's hold. (RV132 nit 2) Past the last sample `cap_at` gives that sample, not infinity.

use crate::modcam_pose::{Gains, PITCH, Probe};
use crate::scene::View;
use std::sync::atomic::{AtomicBool, Ordering};
use rac_engine::camera_turn::late::{self, Boom, lens, norm};
pub use rac_engine::camera_turn::late::{Drive, Ring, WallFrame};
#[cfg(test)]
use crate::modcam_pose::{V3, dot3, eye, sub, turn, wrap};
#[cfg(test)]
use rac_engine::camera_turn::late::{ARM, KEEP, YAW_MAX};

pub use rac_engine::camera_turn::late::{Reach, Turns, want_of, turn_since, reach_at};
#[cfg(test)]
use rac_engine::camera_turn::late::{REACH_HALF, REACH_N, REACH_STEP, reach_cap};

/// [b132 L] Game thread (`modcam_hand::late_walls`): this field's mouse turn for `want_of` (`moved` = an x count in it).
pub fn turn_now(field: u32, yaw: f32, moved: bool) -> Option<f32> {
	static PREV: std::sync::Mutex<Turns> = std::sync::Mutex::new(Turns::new());
	PREV.lock().ok().and_then(|mut g| turn_since(g.see(field, yaw), field, yaw, moved))
}


pub fn tests_in(p: &mut dyn Probe, at: Boom, safe: f32, smooth: bool, want: [usize; 2]) -> (late::Walls, Option<Reach>) {
	late::tests_in(&mut |a, b| p.seg(a, b), at, safe, smooth, want, PITCH)
}

#[cfg(test)]
fn tests_of(p: &mut dyn Probe, at: Boom, safe: f32, smooth: bool) -> (late::Walls, Option<Reach>) {
	tests_in(p, at, safe, smooth, want_of(None))
}

#[cfg(test)]
pub fn walls_of(p: &mut dyn Probe, at: Boom) -> late::Walls {
	late::walls_of(&mut |a, b| p.seg(a, b), at, PITCH)
}

#[allow(clippy::too_many_arguments)]
pub fn drive_of(field: u32, written: bool, live: bool, blending: bool, flat: bool, len: f32, pitch: f32, g: &Gains) -> Drive {
	late::drive_of(field, written, live, blending, flat, len, pitch, g, PITCH)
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
		(Some(v), Some((r, w))) => late_of(&r, w, v, field, alpha).inspect(|t| log_turn(&v, t, lens(&r, field, alpha), field, alpha, r.drive().frame)),
		_ => None,
	};
	ACTED.store(out.is_some(), Ordering::Relaxed);
	out.or(view)
}

/// [b75 M] RAC2_LATE_LOG=1: one line per redraw the late look turned: the drawn and shown hand pitch (deg), the drive's boom, the
/// drawn view's boom the pivot was found with and the orbit the walls left (m), the shown eye (RAM units / 1024 = m).
/// [b132 L, tour 131 A F-2] + the shown forward's yaw, the drive's reach samples (their yaw, lengths, tested / hit bits), the eye's
/// sample coordinate (4 = the samples' yaw, 1 = 0.15 rad) and the cap they gave (R&C1's `late walls` lines).
fn log_turn(v: &View, t: &View, len: [f32; 2], field: u64, alpha: f32, wf: WallFrame) {
	static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	if !*S.get_or_init(|| std::env::var("RAC2_LATE_LOG").is_ok_and(|v| v.trim() == "1")) {
		return;
	}
	let f = [v.basis[0][2], v.basis[1][2], v.basis[2][2]];
	let piv: [f32; 3] = std::array::from_fn(|i| v.eye[i] + f[i] / norm(f) * len[0]);
	let orbit = norm(std::array::from_fn(|i| t.eye[i] - piv[i]));
	let deg = |x: f32| x.to_degrees();
	let f1 = [t.basis[0][2], t.basis[1][2], t.basis[2][2]];
	let reach = match wf.reach {
		Some(r) => {
			let at = reach_at(f1, &r);
			format!(" reach yaw {:.4} {:.3?} tested {:#05x} hit {:#05x} at {at:.3?} cap {:.3}", r.yaw, r.len, r.tested, r.hit, at.map_or(f32::INFINITY, |a| r.cap_at(a)))
		}
		None => " reach none".to_string(),
	};
	eprintln!(
		"rac2: late look field {field} alpha {alpha:.3} yaw {:.4} pitch {:.3} -> {:.3} deg len {:.3} pivot {:.3} orbit {orbit:.3} eye {:.3?}{reach}",
		f1[1].atan2(f1[0]),
		deg(drawn_pitch(v)),
		deg(drawn_pitch(t)),
		len[1],
		len[0],
		t.eye
	);
}

fn geometry(v: &View) -> late::View {
	late::View { eye: v.eye, basis: v.basis }
}

pub fn late_of(ring: &Ring, window: [f32; 2], v: View, field: u64, alpha: f32) -> Option<View> {
	let t = late::late_of(ring, window, geometry(&v), field, alpha, PITCH)?;
	Some(View { eye: t.eye, basis: t.basis, ..v })
}

pub fn drawn_pitch(v: &View) -> f32 {
	late::drawn_pitch(&geometry(v))
}

#[cfg(test)]
fn clamp_turn(t: [f32; 2], drawn: f32) -> Option<(f32, f32)> {
	late::clamp_turn(t, drawn, PITCH)
}

#[cfg(test)]
fn turn_view(v: View, dyaw: f32, dpitch: f32, len: f32) -> View {
	turn_view_in(v, dyaw, dpitch, [len, len], &[])
}

#[cfg(test)]
fn turn_view_in(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]]) -> View {
	turn_view_walled(v, dyaw, dpitch, len, walls, WallFrame { smooth: true, ..Default::default() })
}

#[cfg(test)]
fn turn_view_walled(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]], wf: WallFrame) -> View {
	turn_view_shifted(v, dyaw, dpitch, len, walls, wf, 0.0)
}

#[cfg(test)]
fn turn_view_shifted(v: View, dyaw: f32, dpitch: f32, len: [f32; 2], walls: &[[f32; 4]], wf: WallFrame, shift: f32) -> View {
	let t = late::turn_view_shifted(geometry(&v), dyaw, dpitch, len, walls, wf, shift);
	View { eye: t.eye, basis: t.basis, ..v }
}

#[cfg(test)]
#[path = "late_look_tests.rs"]
mod tests;
