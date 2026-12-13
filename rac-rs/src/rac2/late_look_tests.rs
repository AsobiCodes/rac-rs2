use super::*;
use crate::modcam_pose::{len3, rows, scale};

/// A view looking along hand yaw `yaw` (+ = left) and hand pitch `pitch` (+ = down), as the game's render basis (rows = world axes,
/// columns = right, down, forward) from the Modern camera's rows (forward, left, up).
fn view_at(eye: [f32; 3], yaw: f32, pitch: f32) -> View {
	let r = rows(yaw, pitch);
	let (f, l, u) = (r[0], r[1], r[2]);
	let cols = [l.map(|x| -x), u.map(|x| -x), f];
	View { eye, basis: std::array::from_fn(|i| [cols[0][i], cols[1][i], cols[2][i]]), fx: 400.0, fy: 600.0, half: [256.0, 224.0] }
}

fn col(v: &View, j: usize) -> [f32; 3] {
	[v.basis[0][j], v.basis[1][j], v.basis[2][j]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
	a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The hand's yaw and pitch of a view's forward column.
fn angles_of(v: &View) -> (f32, f32) {
	let f = col(v, 2);
	(f[1].atan2(f[0]), (-f[2]).clamp(-1.0, 1.0).asin())
}

fn gains() -> Gains {
	Gains::new(scale(Some(50)), scale(Some(50)), false, false)
}

fn bits(v: &View) -> ([u32; 3], [[u32; 3]; 3]) {
	(v.eye.map(f32::to_bits), v.basis.map(|r| r.map(f32::to_bits)))
}

/// The Modern camera in miniature, field by field as host/game.rs runs it: `take_ui` pushes the counts, the hand turns with its
/// per-field pitch clamp and writes the pose (pitch + `bias`, clamped as Smooth's `boom`), then publishes. `poses[n]` = the pose
/// written in pad field n = what scene n + 1 shows.
struct Sim {
	ring: Ring,
	yaw: f32,
	pitch: f32,
	bias: f32,
	poses: Vec<[f32; 2]>,
	g: Gains,
}

impl Sim {
	fn new(pitch: f32) -> Sim {
		Sim { ring: Ring::new(), yaw: 0.2, pitch, bias: 0.0, poses: Vec::new(), g: gains() }
	}

	/// `take_ui` of pad field n (the field the game runs next).
	fn take(&mut self, look: [i16; 2]) {
		self.ring.push(self.poses.len() as u32, look);
	}

	/// The hand's step of that field (inside `m.frame()`).
	fn hand(&mut self) {
		let n = self.poses.len() as u32;
		let look = self.ring.counts(n).unwrap();
		let (dy, dp) = turn(look, [0.0; 2], &self.g);
		self.yaw = wrap(self.yaw + dy);
		self.pitch = (self.pitch + dp).clamp(PITCH.0, PITCH.1);
		let q = [self.yaw, (self.pitch + self.bias).clamp(PITCH.0, PITCH.1)];
		self.ring.publish(drive_of(n, true, true, false, true, 6.0, self.pitch, &self.g), Some(q), n == 0);
		self.poses.push(q);
	}

	fn field(&mut self, look: [i16; 2]) {
		self.take(look);
		self.hand();
	}

	/// The drawn view of scene `s` blended at `alpha` (scene s holds pad field s - 1) and what the late look shows on it.
	fn shown(&self, s: usize, alpha: f32, window: [f32; 2]) -> ((f32, f32), (f32, f32)) {
		let (a, b) = (self.poses[s - 2], self.poses[s - 1]);
		let v = view_at([3.0, 4.0, 5.0], a[0] + wrap(b[0] - a[0]) * alpha, a[1] + (b[1] - a[1]) * alpha);
		let t = late_of(&self.ring, window, v, s as u64, alpha).unwrap_or(v);
		(angles_of(&v), angles_of(&t))
	}
}

#[test]
fn the_turn_changes_yaw_and_pitch_by_exactly_the_late_turn_and_keeps_the_basis_orthonormal() {
	for (y0, p0, dy, dp) in [(0.3f32, 0.2f32, 0.25f32, 0.1f32), (-2.0, -0.3, -0.6, 0.4), (3.0, 1.0, 0.5, -0.2), (0.0, 0.0, 0.0, 0.3)] {
		let v = view_at([10.0, -4.0, 2.0], y0, p0);
		let t = turn_view(v, dy, dp, 0.0);
		let ((ya, pa), (yb, pb)) = (angles_of(&v), angles_of(&t));
		assert!(crate::modcam_pose::wrap(yb - ya - dy).abs() < 1e-4, "yaw {ya} -> {yb} by {dy}");
		assert!((pb - pa - dp).abs() < 1e-4, "pitch {pa} -> {pb} by {dp}");
		for i in 0..3 {
			for j in 0..3 {
				let want = if i == j { 1.0 } else { 0.0 };
				assert!((dot(col(&t, i), col(&t, j)) - want).abs() < 1e-5, "columns {i} {j}");
			}
		}
		// No roll: the right column stays level, as the Modern camera's rows.
		assert!(col(&t, 0)[2].abs() < 1e-5);
		assert_eq!((t.fx, t.fy, t.half), (v.fx, v.fy, v.half));
		assert_eq!(t.eye, v.eye, "len 0: turns in place");
		assert!((drawn_pitch(&v) - p0).abs() < 1e-5, "the drawn pitch is the forward column's");
	}
}

#[test]
fn the_eye_orbits_the_pivot_ahead_of_it() {
	let v = view_at([5.0, 6.0, 7.0], 0.7, 0.35);
	let len = 6.5;
	let f = col(&v, 2);
	let piv: [f32; 3] = std::array::from_fn(|i| v.eye[i] + f[i] * len);
	let t = turn_view(v, -0.4, 0.2, len);
	let f1 = col(&t, 2);
	let piv1: [f32; 3] = std::array::from_fn(|i| t.eye[i] + f1[i] * len);
	for i in 0..3 {
		assert!((piv1[i] - piv[i]).abs() < 1e-4, "pivot {piv:?} -> {piv1:?}");
	}
	let d: [f32; 3] = std::array::from_fn(|i| t.eye[i] - piv[i]);
	assert!((dot(d, d).sqrt() - len).abs() < 1e-4, "the boom keeps its length");
}

#[test]
fn counts_the_hand_has_not_taken_turn_the_view_as_the_hand_will() {
	// The game took pad field 8 (`take_ui`) but its field has not run yet: its counts turn the view by the hand's own gains.
	let mut s = Sim::new(0.3);
	for _ in 0..8 {
		s.field([0, 0]);
	}
	let look = [37i16, -12i16];
	s.take(look);
	let (hy, hp) = turn(look, [0.0; 2], &s.g);
	// The newest scene is 8 (it holds pad field 7, the hand's newest), shown as is.
	let [dy, dp] = s.ring.late([0.0; 2], 8, 1.0).unwrap();
	assert!((hy - dy).abs() < 1e-6 && (hp - dp).abs() < 1e-6, "hand {hy} {hp} late {dy} {dp}");
	// Mouse right (+x) = look right = hand yaw down (it grows to the left).
	assert!(dy < 0.0);
	// The window's counts not handed out yet add the same way.
	let w = s.ring.late([10.0, 0.0], 8, 1.0).unwrap();
	assert!((w[0] - (hy + turn([10, 0], [0.0; 2], &s.g).0)).abs() < 1e-6);
	// Once the hand ran that field, scene 9 at alpha 0 misses exactly the pose change it made.
	s.hand();
	let t = s.ring.late([0.0; 2], 9, 0.0).unwrap();
	assert!((t[0] - wrap(s.poses[8][0] - s.poses[7][0])).abs() < 1e-6 && (t[1] - (s.poses[8][1] - s.poses[7][1])).abs() < 1e-6);
}

#[test]
fn the_shown_pitch_never_passes_the_stop_on_a_reversal_and_reaches_it_on_the_way_in() {
	// Review A M1: mouse up fast into the top stop, still pushing up, then down. Every scene the window can draw (the scene of the
	// newest field or up to three older), every alpha, every point in a field (before / after the hand ran): the shown pitch stays
	// inside PITCH and is where the hand's newest pose is.
	let up = (-0.08 / (crate::modcam_pose::MOUSE)) as i16; // 0.08 rad up per field at the default speed
	let feed: Vec<[i16; 2]> = [[0, 0]; 6].into_iter().chain([[0, up]; 8]).chain([[0, -up]; 4]).chain([[0, 0]; 4]).collect();
	let mut s = Sim::new(0.1);
	for (i, &look) in feed.iter().enumerate() {
		s.take(look);
		for ran in [false, true] {
			if ran {
				s.hand();
			}
			// The newest scene is `done`: it shows the pose written in pad field done - 1.
			let done = s.poses.len();
			for lag in 0..4 {
				let Some(sc) = done.checked_sub(lag).filter(|&x| x >= 2) else { continue };
				for alpha in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
					let ((_, drawn), (_, shown)) = s.shown(sc, alpha, [0.0; 2]);
					assert!(shown >= PITCH.0 - 1e-5 && shown <= PITCH.1 + 1e-5, "field {i} ran {ran} scene {sc} alpha {alpha}: {shown}");
					// The hand's newest pose plus the counts of the field it has not run yet, inside its stop.
					let newest = s.poses[done - 1][1];
					let want = if ran { newest } else { (newest + turn(look, [0.0; 2], &s.g).1).clamp(PITCH.0, PITCH.1) };
					assert!((shown - want).abs() < 2e-4, "field {i} ran {ran} scene {sc} alpha {alpha}: drawn {drawn} shown {shown} want {want}");
				}
			}
		}
	}
}

#[test]
fn a_drawn_view_already_at_the_stop_turns_no_further() {
	// Smooth's bias (or the wall rise) puts the drawn pitch on the stop while the hand's own pitch still has room down.
	let mut s = Sim::new(1.1);
	s.bias = 0.3;
	for _ in 0..4 {
		s.field([0, 0]);
	}
	s.take([0, 200]);
	let ((_, drawn), (_, shown)) = s.shown(4, 1.0, [0.0; 2]);
	assert!((drawn - PITCH.1).abs() < 1e-5);
	assert!(shown <= PITCH.1 + 1e-5, "{shown}");
	assert_eq!(clamp_turn([0.0, 0.2], PITCH.1), None, "nothing left to turn");
	assert_eq!(clamp_turn([1000.0, 0.0], 0.0), Some((YAW_MAX, 0.0)));
	assert_eq!(clamp_turn([-1000.0, 0.0], 0.0), Some((-YAW_MAX, 0.0)));
	// A drawn view outside the range is never pushed further out, only back in.
	assert_eq!(clamp_turn([0.0, -0.1], PITCH.0 - 0.05), None);
	assert_eq!(clamp_turn([0.0, 0.1], PITCH.0 - 0.05), Some((0.0, 0.1)));
}

#[test]
fn the_untaken_counts_stop_at_the_room_the_newest_field_left() {
	let d = Drive { on: true, field: 3, len: 5.0, k: [0.01, 0.01], room: [0.05, 0.2], ..Drive::default() };
	let mut r = Ring::new();
	for n in 0..=3 {
		r.push(n, [0, 0]);
	}
	r.publish(d, Some([0.0, 0.0]), false);
	r.push(4, [0, -100]);
	assert_eq!(r.late([0.0; 2], 4, 1.0), Some([0.0, -0.05]), "up stops at the room up");
	r.push(4, [0, 100]);
	assert_eq!(r.late([0.0; 2], 4, 1.0), Some([0.0, 0.2]), "down stops at the room down");
	r.push(4, [0, 0]);
	assert_eq!(r.late([0.0, 0.0], 4, 1.0), None, "no counts: nothing");
	r.publish(Drive { on: false, ..d }, None, false);
	assert_eq!(r.late([10.0, 10.0], 4, 1.0), None, "no drive: nothing");
}

#[test]
fn a_drive_needs_a_written_live_unblended_flat_camera() {
	let g = gains();
	let on = drive_of(3, true, true, false, true, 6.0, 0.3, &g);
	assert!(on.on && on.field == 3 && on.len == 6.0);
	assert!((on.room[0] - (0.3 - PITCH.0)).abs() < 1e-6 && (on.room[1] - (PITCH.1 - 0.3)).abs() < 1e-6);
	for (w, l, b, f, len) in [(false, true, false, true, 6.0), (true, false, false, true, 6.0), (true, true, true, true, 6.0), (true, true, false, false, 6.0), (true, true, false, true, 0.0), (true, true, false, true, f32::NAN)] {
		let d = drive_of(3, w, l, b, f, len, 0.3, &g);
		assert!(!d.on && d.field == 3, "{w} {l} {b} {f} {len}");
	}
}

#[test]
fn the_ring_sums_what_the_blended_scene_misses() {
	let mut s = Sim::new(0.0);
	for n in 0..10i16 {
		s.field([n * 10, -n]);
	}
	let p = &s.poses;
	// Scene 8 holds pad field 7; blended from scene 7 at alpha 0.25: 0.75 of field 7's turn, all of 8's and 9's.
	let t = s.ring.late([0.0; 2], 8, 0.25).unwrap();
	let want_y = wrap(p[7][0] - p[6][0]) * 0.75 + wrap(p[9][0] - p[7][0]);
	let want_p = (p[7][1] - p[6][1]) * 0.75 + (p[9][1] - p[7][1]);
	assert!((t[0] - want_y).abs() < 1e-5 && (t[1] - want_p).abs() < 1e-5, "{t:?} {want_y} {want_p}");
	// The newest scene as is (alpha 1): nothing.
	assert_eq!(s.ring.late([0.0; 2], 10, 1.0), None);
	// A new session (field numbers from 0 again): the old session's higher fields are left out.
	let mut r = s.ring;
	r.push(0, [3, 4]);
	r.publish(Drive { field: 0, ..s.ring.drive() }, Some([0.0, 0.0]), true);
	r.push(1, [3, 4]);
	let k = s.ring.drive().k;
	let t = r.late([0.0; 2], 1, 1.0).unwrap();
	assert!((t[0] - 3.0 * k[0]).abs() < 1e-6, "only the new session's field 1: {t:?}");
}

#[test]
fn an_axis_without_counts_adds_nothing_of_the_hands_own_drift() {
	// Smooth's recentring, the bias or the stick move the pose without the mouse: only the mouse's fields and axes are drawn early.
	let mut s = Sim::new(0.2);
	for _ in 0..3 {
		s.field([0, 0]);
	}
	s.bias = 0.05; // the pose's pitch moves by 0.05 in the next field, the mouse only turns yaw
	s.field([40, 0]);
	let t = s.ring.late([0.0; 2], 4, 0.0).unwrap();
	assert!((t[0] - turn([40, 0], [0.0; 2], &s.g).0).abs() < 1e-6 && t[1] == 0.0, "{t:?}");
}

#[test]
fn a_hand_that_missed_a_field_or_a_held_scene_turns_nothing() {
	// Review A n2: retail stops calling the follow update (pause, frozen screen, state load): the game still takes pad fields.
	let mut s = Sim::new(0.2);
	for _ in 0..5 {
		s.field([0, 0]);
	}
	s.take([50, 0]);
	assert!(s.ring.late([0.0; 2], 5, 1.0).is_some(), "the field running now: its counts show");
	s.ring.push(6, [50, 0]); // field 5 ran without the hand, field 6 is taken
	assert_eq!(s.ring.late([0.0; 2], 5, 1.0), None, "the hand missed field 5");
	assert_eq!(s.ring.late([20.0, 0.0], 5, 1.0), None, "nor the window's");
	// The drawn scene holds a pad field the hand did not drive.
	let mut h = Sim::new(0.2);
	for _ in 0..5 {
		h.field([0, 0]);
	}
	h.take([50, 0]);
	assert_eq!(h.ring.late([0.0; 2], 7, 1.0), None);
}

#[test]
fn the_side_restore_is_armed_only_while_the_mouse_is_in_use() {
	let mut s = Sim::new(0.2);
	for _ in 0..5 {
		s.field([0, 0]);
	}
	assert!(!s.ring.armed([0.0; 2]), "no counts yet");
	assert!(s.ring.armed([1.0, 0.0]), "the window holds counts");
	s.field([5, 0]);
	// The count's own field and the ARM fields after it.
	for _ in 0..=ARM {
		assert!(s.ring.armed([0.0; 2]));
		s.field([0, 0]);
	}
	assert!(!s.ring.armed([0.0; 2]), "more than ARM fields after the last count");
	assert!(!Ring::new().armed([3.0, 0.0]), "no drive");
}

#[test]
fn no_counts_leave_the_view_bit_for_bit() {
	// Review A n3: pure, no process-wide state. A drive on, the pose drifting (Smooth), no mouse counts: the view as it was.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	assert!(late_of(&Ring::new(), [0.0; 2], v, 5, 0.5).is_none(), "nothing pushed");
	let mut s = Sim::new(0.1);
	for n in 0..8 {
		s.bias = n as f32 * 0.01;
		s.yaw += 0.02;
		s.field([0, 0]);
	}
	for sc in 2..=9u64 {
		for alpha in [0.0f32, 0.3, 1.0] {
			assert!(late_of(&s.ring, [0.0; 2], v, sc, alpha).is_none(), "scene {sc} alpha {alpha}");
		}
	}
	let (a, b) = (bits(&v), bits(&late_of(&s.ring, [0.0; 2], v, 8, 0.5).unwrap_or(v)));
	assert_eq!(a, b);
}

#[test]
fn the_switch_reads_zero_as_off() {
	assert!(switch_of(None));
	assert!(switch_of(Some("1")));
	assert!(!switch_of(Some("0")));
	assert!(!switch_of(Some(" 0 ")));
	assert!(switch_of(Some("on")));
}

/// [b75 M] A level that is a floor at z = `.0`: the segment test's first contact with it.
struct Floor(f32);

impl Probe for Floor {
	fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
		let (da, db) = (a[2] - self.0, b[2] - self.0);
		if da * db > 0.0 || da == db {
			return None;
		}
		let t = da / (da - db);
		Some(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
	}
}

const PIVOT: V3 = [3.0, 4.0, 5.0];
/// 0.9 m under the pivot: M2's log of fg1 0357 (b74 m `stop`), the contact 1.88 m out along the up stop's boom.
const FLOOR: f32 = 4.1;

/// [b75 M] The hand over that floor: per field it turns by the counts, its boom reaches to the floor as Static's wall test (0.2 m
/// short of the contact, goal 6 m) and it publishes its drive with the late look's walls (`walls` on) or without. `poses[n]` = the
/// (eye, yaw, pitch) written in pad field n = what scene n + 1 shows.
struct FloorSim {
	ring: Ring,
	yaw: f32,
	pitch: f32,
	poses: Vec<(V3, f32, f32)>,
	g: Gains,
	walls: bool,
}

impl FloorSim {
	fn new(walls: bool) -> FloorSim {
		FloorSim { ring: Ring::new(), yaw: 0.2, pitch: 0.1, poses: Vec::new(), g: gains(), walls }
	}

	fn hand(&mut self) {
		let n = self.poses.len() as u32;
		let look = self.ring.counts(n).unwrap();
		let (dy, dp) = turn(look, [0.0; 2], &self.g);
		self.yaw = wrap(self.yaw + dy);
		self.pitch = (self.pitch + dp).clamp(PITCH.0, PITCH.1);
		let mut floor = Floor(FLOOR);
		let len = floor.seg(PIVOT, eye(PIVOT, self.yaw, self.pitch, 6.0)).map_or(6.0, |h| (len3(sub(h, PIVOT)) - 0.2).max(0.2));
		let d = drive_of(n, true, true, false, true, len, self.pitch, &self.g);
		let walls = if self.walls { walls_of(&mut floor, (PIVOT, self.yaw, self.pitch, 6.0)) } else { [[0.0; 4]; 4] };
		self.ring.publish(Drive { walls, ..d }, Some([self.yaw, self.pitch]), n == 0);
		self.poses.push((eye(PIVOT, self.yaw, self.pitch, len), self.yaw, self.pitch));
	}

	/// The drawn view of scene `s` at `alpha` (the blend of the eyes and angles of pad fields s - 2, s - 1) and what the late look shows.
	fn shown(&self, s: usize, alpha: f32) -> (View, View) {
		let (a, b) = (self.poses[s - 2], self.poses[s - 1]);
		let e = std::array::from_fn(|i| a.0[i] + (b.0[i] - a.0[i]) * alpha);
		let v = view_at(e, a.1 + wrap(b.1 - a.1) * alpha, a.2 + (b.2 - a.2) * alpha);
		(v, late_of(&self.ring, [0.0; 2], v, s as u64, alpha).unwrap_or(v))
	}
}

#[test]
fn a_late_turn_into_the_floor_keeps_the_eye_above_it() {
	// b74 tour `b74_ml_stop` (fg1 0357, Static): a big mouse flick up into the stop drew one dark frame at 99.x, the eye 2.4 m under
	// the floor (the late turn orbited the 6.9 m boom of field 99 to the stop, where the hand's boom is 1.7 m). Every scene the window
	// can draw, every alpha, before / after the hand ran: the shown eye stays above the floor (at the stop by the hand's margin);
	// without the walls the same run puts it under the floor.
	let up = (-0.25 / (crate::modcam_pose::MOUSE)) as i16;
	let feed: Vec<[i16; 2]> = [[0, 0]; 4].into_iter().chain([[0, up]; 5]).chain([[0, -up]; 4]).chain([[0, 0]; 4]).collect();
	let mut lowest = [f32::MAX; 2];
	for (k, walls) in [true, false].into_iter().enumerate() {
		let mut s = FloorSim::new(walls);
		for (i, &look) in feed.iter().enumerate() {
			s.ring.push(s.poses.len() as u32, look);
			for ran in [false, true] {
				if ran {
					s.hand();
				}
				let done = s.poses.len();
				for lag in 0..4 {
					let Some(sc) = done.checked_sub(lag).filter(|&x| x >= 2) else { continue };
					for alpha in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
						let (drawn, shown) = s.shown(sc, alpha);
						assert!(drawn.eye[2] > FLOOR, "the blend of two eyes above the floor is above it");
						let z = shown.eye[2];
						lowest[k] = lowest[k].min(z);
						let at_stop = (drawn_pitch(&shown) - PITCH.0).abs() < 1e-3;
						// [b75 M] The pivot is found with the drawn view's boom: the eye orbits the hero's pivot at the newest boom,
						// never at the old long one (build 74 at 100.x: the pivot estimate 5.2 m behind the hero).
						let r = len3(sub(shown.eye, PIVOT));
						let newest = s.ring.drive().len;
						assert!(bits(&shown) == bits(&drawn) || r <= newest + 0.15, "field {i} ran {ran} scene {sc} alpha {alpha}: orbit {r} > boom {newest}");
						if walls {
							assert!(z > FLOOR + 1e-3, "field {i} ran {ran} scene {sc} alpha {alpha}: eye z {z}");
							assert!(!at_stop || z >= FLOOR + 0.05, "field {i} ran {ran} scene {sc} alpha {alpha}: at the stop eye z {z}");
						}
					}
				}
			}
		}
	}
	assert!(lowest[1] < FLOOR - 0.5, "without walls the old orbit goes under the floor: {}", lowest[1]);
}

#[test]
fn far_walls_keep_the_orbit_bit_for_bit() {
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let far = [[0.0, 0.0, -1.0, 100.0], [0.0, 0.0, 1.0, 100.0], [0.0; 4], [0.0; 4]];
	for (dy, dp) in [(0.1f32, -0.2f32), (-0.3, 0.25), (0.0, 0.05)] {
		assert_eq!(bits(&turn_view(v, dy, dp, 5.0)), bits(&turn_view_in(v, dy, dp, [5.0, 5.0], &far)), "{dy} {dp}");
	}
	// A pivot estimate already under the floor: the view turns in place.
	let under = [[0.0, 0.0, -1.0, -10.0]];
	assert_eq!(turn_view_in(v, 0.0, -0.3, [5.0, 5.0], &under).eye, v.eye);
}

#[test]
fn the_walls_come_from_the_four_tests_of_the_hand_s_probe() {
	let mut floor = Floor(FLOOR);
	let w = walls_of(&mut floor, (PIVOT, 0.2, 0.1, 6.0));
	assert!(w[0][..3] == [0.0, 0.0, -1.0] && (w[0][3] + FLOOR).abs() < 1e-5, "the up stop finds the floor: {:?}", w[0]);
	assert_eq!(w[1], [0.0; 4], "nothing above");
	assert_eq!(w[2..], [[0.0; 4]; 2], "the sides at pitch 0.1 (looking down: the eye above the pivot) hit nothing");
	assert_eq!(walls_of(&mut floor, (PIVOT, 0.2, 0.1, f32::NAN)), [[0.0; 4]; 4], "no goal, no tests");
}

#[test]
fn a_second_publish_in_one_field_keeps_that_field_s_turn() {
	// Review b74 M n1: the second publish compared with the first (same field) and wrote 0 into the field's turn.
	let d = |n: u32| Drive { on: true, field: n, len: 5.0, k: [0.01, 0.01], room: [1.0, 1.0], ..Drive::default() };
	let mut r = Ring::new();
	r.push(0, [0, 0]);
	r.publish(d(0), Some([0.0, 0.0]), true);
	r.push(1, [5, 5]);
	r.publish(d(1), Some([0.05, 0.05]), false);
	assert_eq!(r.late([0.0; 2], 1, 0.0), Some([0.05, 0.05]));
	r.publish(d(1), Some([0.05, 0.05]), false);
	assert_eq!(r.late([0.0; 2], 1, 0.0), Some([0.05, 0.05]), "the same after the second publish");
}

#[test]
fn a_scene_older_than_the_ring_adds_nothing() {
	// Review b74 M n3: the ring holds the last KEEP pad fields; a scene whose field before is gone has an unknown turn.
	let d = Drive { on: true, field: 20, len: 5.0, k: [0.01, 0.01], room: [1.0, 1.0], ..Drive::default() };
	let mut r = Ring::new();
	for n in 0..=20 {
		r.push(n, [0, 0]);
	}
	r.publish(d, Some([0.0, 0.0]), false);
	let oldest = 20 + 2 - KEEP as u64;
	assert!(r.late([5.0, 0.0], oldest, 0.5).is_some(), "field {} still in the ring", oldest - 1);
	assert_eq!(r.late([5.0, 0.0], oldest - 1, 0.5), None);
}

#[test]
fn the_drawn_boom_blends_the_two_fields_the_scene_shows() {
	let d = |n: u32, len: f32| Drive { on: true, field: n, len, k: [0.01, 0.01], room: [1.0, 1.0], ..Drive::default() };
	let mut r = Ring::new();
	for (n, len) in [(0u32, 6.9f32), (1, 1.7)] {
		r.push(n, [0, 0]);
		r.publish(d(n, len), Some([0.0, 0.0]), n == 0);
	}
	assert_eq!(r.drawn_len(2, 0.0), Some(6.9), "alpha 0 = the scene before: pad field 0");
	assert_eq!(r.drawn_len(2, 1.0).map(f32::to_bits), Some(1.7f32.to_bits()), "alpha 1 = pad field 1 exactly");
	assert!((r.drawn_len(2, 0.5).unwrap() - 4.3).abs() < 1e-5);
	assert_eq!(r.drawn_len(1, 0.5), None, "no field before field 0");
	assert_eq!(r.drawn_len(3, 0.5), None, "pad field 2 not run yet");
	r.push(2, [0, 0]);
	r.publish(Drive { field: 2, ..Drive::default() }, None, false);
	assert_eq!(r.drawn_len(3, 0.5), None, "no pose written in pad field 2");
}

/// [b76 M] The pivot estimate 5 m ahead of `v`'s eye (`turn_view_in`'s, with `[5.0, 5.0]`).
fn pivot_of(v: &View) -> [f32; 3] {
	let f = col(v, 2);
	let l = len3(f);
	std::array::from_fn(|i| v.eye[i] + f[i] / l * 5.0)
}

#[test]
fn a_pivot_under_the_floor_turns_in_place_also_while_the_eye_moves_away_from_it() {
	// [b76 M, review b75 A M-m2] Pitching down moves the eye up, away from the floor: build 75 skipped the plane and orbited a pivot
	// that lies under it.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let floor = [[0.0, 0.0, -1.0, -(p[2] + 0.3)]];
	assert_eq!(turn_view_in(v, 0.0, 0.3, [5.0, 5.0], &floor).eye, v.eye, "pivot 0.3 m under the floor: in place");
	assert_eq!(turn_view_in(v, 0.2, 0.0, [5.0, 5.0], &floor).eye, v.eye, "a yaw along the floor: in place too");
	// The same floor under the pivot: the view pitching down orbits as without it.
	let below = [[0.0, 0.0, -1.0, -(p[2] - 0.3)]];
	assert_eq!(bits(&turn_view_in(v, 0.0, 0.3, [5.0, 5.0], &below)), bits(&turn_view(v, 0.0, 0.3, 5.0)));
}

#[test]
fn the_cap_keeps_the_active_mode_s_own_boom_floor() {
	// [b76 M n1] A contact under 0.4 m: Static's boom stops at MIN_LEN 0.2, Smooth's at min(0.2, half the contact).
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let floor = [[0.0, 0.0, -1.0, -(p[2] - 0.1)]];
	let orbit = |smooth: bool| {
		let t = turn_view_walled(v, 0.0, -0.6, [5.0, 5.0], &floor, WallFrame { piv: None, smooth, skipped: false, reach: None });
		len3(sub(t.eye, p))
	};
	let (st, sm) = (orbit(false), orbit(true));
	assert!((st - 0.2).abs() < 1e-3, "Static {st}");
	assert!(sm < 0.15 && sm > 0.05, "Smooth {sm}");
}

#[test]
fn a_rising_hero_s_older_pivot_under_the_newest_floor_still_orbits() {
	// [b76 M n2] The newest field's pivot 0.4 m above the drawn one, its floor 0.3 m under it = 0.1 m above the drawn pivot.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let floor = [[0.0, 0.0, -1.0, -(p[2] + 0.1)]];
	let wf = |rise: f32| WallFrame { piv: Some([p[0], p[1], p[2] + rise]), smooth: false, skipped: false, reach: None };
	let t = turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &floor, wf(0.4));
	assert_eq!(bits(&t), bits(&turn_view(v, 0.0, 0.3, 5.0)), "within RISE: the orbit as without the floor (the eye moves away)");
	assert_eq!(turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &floor, WallFrame::default()).eye, v.eye, "no pivot known: in place");
	// A drawn pivot far under the newest floor (more than RISE): the estimate is wrong, in place.
	let deep = [[0.0, 0.0, -1.0, -(p[2] + 1.0)]];
	assert_eq!(turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &deep, wf(2.0)).eye, v.eye);
	// The newest pivot BELOW the drawn one gives no allowance (a fall): the plane counts as it is.
	assert_eq!(turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &floor, wf(-0.4)).eye, v.eye);
}

/// [b77 K1] The plane [n, c] with unit normal `n` that lies `gap` (m) from `p` along `n` (negative = `p` past it).
fn plane_at(n: [f32; 3], p: [f32; 3], gap: f32) -> [[f32; 4]; 1] {
	[[n[0], n[1], n[2], dot3(n, p) + gap]]
}

/// [b77 K1] The WallFrame of a newest pivot at `p + d`.
fn moved(p: [f32; 3], d: [f32; 3]) -> WallFrame {
	WallFrame { piv: Some(std::array::from_fn(|i| p[i] + d[i])), smooth: false, skipped: false, reach: None }
}

#[test]
fn a_jump_while_looking_up_keeps_the_eye_above_the_floor() {
	// [b77 K1, review b76 A M1] Ratchet jumps on static ground while the mouse looks up (the eye pitches toward the floor). The newest
	// pivot is 0.4 m above the drawn one; the floor was found from it. Build 76 added that rise to the gap of the CAP: the eye ended
	// 0.4 m - 0.2 x toward under the floor.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let n = [0.0, 0.0, -1.0];
	let up = moved(p, [0.0, 0.0, 0.4]);
	for (gap, dp) in [(0.15f32, -0.3f32), (0.3, -0.5), (0.05, -0.2)] {
		let floor = plane_at(n, p, gap);
		let fz = p[2] - gap;
		for smooth in [false, true] {
			let wf = WallFrame { smooth, ..up };
			let t = turn_view_walled(v, 0.0, dp, [5.0, 5.0], &floor, wf);
			assert!(t.eye[2] > fz, "gap {gap} dpitch {dp} smooth {smooth}: eye z {} under the floor {fz}", t.eye[2]);
			// The rise never changes the cap: the same as with no newest pivot known.
			let none = turn_view_walled(v, 0.0, dp, [5.0, 5.0], &floor, WallFrame { piv: None, ..wf });
			assert_eq!(bits(&t), bits(&none), "gap {gap} dpitch {dp} smooth {smooth}: the cap uses the true gap");
		}
	}
	// The drawn pivot 0.1 m under the newest floor (within RISE) and the eye moving toward it: in place, never under it.
	let floor = plane_at(n, p, -0.1);
	assert_eq!(turn_view_walled(v, 0.0, -0.3, [5.0, 5.0], &floor, up).eye, v.eye);
	// The same while the eye moves away (pitch down): it still orbits as without the floor (build 76 n2 kept).
	assert_eq!(bits(&turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &floor, up)), bits(&turn_view(v, 0.0, 0.3, 5.0)));
}

#[test]
fn a_side_wall_while_moving_away_turns_in_place_toward_it() {
	// [b77 K1] The hero moved 0.4 m away from a side wall since the drawn field; the drawn pivot is 0.2 m past the newest wall. A yaw
	// that swings the eye toward that wall turns in place; a yaw the other way orbits.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let swing = turn_view(v, 0.4, 0.0, 5.0).eye;
	let h = [swing[0] - p[0], swing[1] - p[1], 0.0];
	let hl = len3(h);
	let n = [h[0] / hl, h[1] / hl, 0.0];
	let away = moved(p, [-0.4 * n[0], -0.4 * n[1], 0.0]);
	let wall = plane_at(n, p, -0.2);
	assert_eq!(turn_view_walled(v, 0.4, 0.0, [5.0, 5.0], &wall, away).eye, v.eye, "toward the wall: in place");
	// The wall 1 m past the drawn pivot: the eye stops 0.2 x toward in front of it, the same as without the rise.
	let far = plane_at(n, p, 1.0);
	let t = turn_view_walled(v, 0.4, 0.0, [5.0, 5.0], &far, away);
	assert!(dot3(n, t.eye) < far[0][3], "the eye in front of the wall");
	let none = turn_view_walled(v, 0.4, 0.0, [5.0, 5.0], &far, WallFrame { piv: None, ..away });
	assert_eq!(bits(&t), bits(&none));
}

#[test]
fn a_ceiling_while_falling_turns_in_place_toward_it() {
	// [b77 K1] The hero fell 0.4 m since the drawn field; the drawn pivot is 0.1 m above the newest ceiling. Pitching down swings the
	// eye up, toward the ceiling: in place. A ceiling above the drawn pivot caps with the true gap: the eye stays under it.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let p = pivot_of(&v);
	let n = [0.0, 0.0, 1.0];
	let fall = moved(p, [0.0, 0.0, -0.4]);
	let ceil = plane_at(n, p, -0.1);
	assert_eq!(turn_view_walled(v, 0.0, 0.3, [5.0, 5.0], &ceil, fall).eye, v.eye, "toward the ceiling: in place");
	let high = plane_at(n, p, 0.3);
	let t = turn_view_walled(v, 0.0, 0.5, [5.0, 5.0], &high, fall);
	assert!(t.eye[2] < high[0][3], "eye z {} over the ceiling {}", t.eye[2], high[0][3]);
	let none = turn_view_walled(v, 0.0, 0.5, [5.0, 5.0], &high, WallFrame { piv: None, ..fall });
	assert_eq!(bits(&t), bits(&none));
}

#[test]
fn skipped_wall_tests_add_no_late_turn() {
	// [b76 M m1] No mouse count seen before this field: the hand ran no wall tests, the first flick's redraws show the drawn view.
	let v = view_at([1.0, 2.0, 3.0], 0.4, 0.1);
	let ring = |skipped: bool| {
		let mut r = Ring::new();
		r.push(0, [0, 0]);
		let d = drive_of(0, true, true, false, true, 5.0, 0.1, &gains());
		r.publish(Drive { frame: WallFrame { skipped, ..WallFrame::default() }, ..d }, Some([0.4, 0.1]), true);
		r
	};
	assert!(late_of(&ring(false), [10.0, 0.0], v, 1, 1.0).is_some(), "tests ran: the window's counts turn the view");
	assert_eq!(late_of(&ring(true), [10.0, 0.0], v, 1, 1.0), None, "tests skipped: no late turn");
	let t = turn_view_walled(v, 0.2, -0.1, [5.0, 5.0], &[], WallFrame { piv: None, smooth: false, skipped: true, reach: None });
	assert_eq!(t.eye, v.eye, "the orbit itself never runs without the tests");
	let mut r = Ring::new();
	r.push(0, [0, 0]);
	r.publish(Drive { field: 0, ..Drive::default() }, None, false);
	assert!(!r.drive().frame.skipped, "a drive without tests wanted is not 'skipped'");
}

#[test]
fn a_shoulder_shift_swings_with_the_late_yaw_like_the_next_field_s_pivot() {
	// [b88 F, review b87 B M3] The pivot stands `side` m to the camera's right of the hero; the next field rebuilds it for the new yaw.
	let (hero, side, len, pitch, yaw) = ([10.0f32, 20.0, 3.0], 1.3f32, 3.7f32, 0.1f32, 0.4f32);
	let eye_at = |y: f32| {
		let r = rows(y, pitch);
		let right = rows(y, 0.0)[1].map(|x| -x);
		std::array::from_fn::<f32, 3, _>(|i| hero[i] + right[i] * side - r[0][i] * len)
	};
	let v = view_at(eye_at(yaw), yaw, pitch);
	for dyaw in [0.02f32, -0.05, 0.1] {
		let t = turn_view_shifted(v, dyaw, 0.0, [len, len], &[], WallFrame::default(), side);
		let want = eye_at(yaw + dyaw);
		assert!(len3(sub(t.eye, want)) < 2e-4, "dyaw {dyaw}: {:?} vs {:?}", t.eye, want);
		// Without the shift the eye misses by about side x dyaw.
		let old = turn_view_walled(v, dyaw, 0.0, [len, len], &[], WallFrame::default());
		assert!(len3(sub(old.eye, want)) > 0.5 * side * dyaw.abs(), "dyaw {dyaw}: the old turn was already right");
	}
	assert_eq!(bits(&turn_view_shifted(v, 0.05, 0.02, [len, len], &[], WallFrame::default(), 0.0)), bits(&turn_view_walled(v, 0.05, 0.02, [len, len], &[], WallFrame::default())), "no shift: bit for bit");
}

/// [b131 C5] The hand's probe against vertical walls along the polyline (x, y): the first contact.
struct Poly(&'static [[f32; 2]]);

impl Probe for Poly {
	fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
		let r = [b[0] - a[0], b[1] - a[1]];
		let mut best: Option<f32> = None;
		for w in self.0.windows(2) {
			let (p, q) = (w[0], w[1]);
			let s = [q[0] - p[0], q[1] - p[1]];
			let den = r[0] * s[1] - r[1] * s[0];
			if den.abs() < 1e-9 {
				continue;
			}
			let ap = [p[0] - a[0], p[1] - a[1]];
			let (t, u) = ((ap[0] * s[1] - ap[1] * s[0]) / den, (ap[0] * r[1] - ap[1] * r[0]) / den);
			if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && best.is_none_or(|b| t < b) {
				best = Some(t);
			}
		}
		best.map(|t| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
	}
}

/// R&C1's Kerwan pillar (tour 130 B item 6, `late_walls_tests.rs KERWAN`): the logged contacts joined by vertical walls.
static KERWAN: [[f32; 2]; 8] = [[209.3625, 144.4799], [209.2119, 144.3483], [209.0274, 144.1871], [208.6366, 144.0196], [208.4425, 143.9371], [208.0255, 143.4379], [207.1788, 143.4379], [205.9417, 143.4379]];
const K_PIV: V3 = [209.940, 140.756, 56.884];

#[test]
fn the_reach_samples_run_six_more_tests_and_reuse_the_side_hits_and_the_hands_boom() {
	assert!((REACH_STEP * REACH_HALF as f32 - YAW_MAX).abs() < 1e-6, "the outermost samples are the side tests");
	struct Count(Poly, u32);
	impl Probe for Count {
		fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
			self.1 += 1;
			self.0.seg(a, b)
		}
	}
	let mut p = Count(Poly(&KERWAN), 0);
	let at = (K_PIV, -1.55083, 0.23472, 5.64);
	let (w, r) = tests_of(&mut p, at, 5.64, false);
	assert_eq!(p.1, 10, "4 plane tests + 6 reach samples");
	assert_eq!(w, walls_of(&mut Poly(&KERWAN), at), "the same planes as before");
	let r = r.expect("samples");
	assert_eq!(r.len[REACH_HALF], 5.64, "the middle is the hand's own boom limit");
	let h = Poly(&KERWAN).seg(K_PIV, eye(K_PIV, -1.55083 + YAW_MAX, 0.23472, 5.64)).unwrap();
	assert!((r.len[REACH_N - 1] - (len3(sub(h, K_PIV)) - 0.2)).abs() < 1e-5, "{:?}", r.len);
	assert_eq!(tests_of(&mut Poly(&KERWAN), at, f32::NAN, false).1, None, "no boom limit, no samples");
	assert_eq!(reach_cap([1.0, 0.0, 0.0], WallFrame::default()), f32::INFINITY, "no samples, no cap");
}

#[test]
fn a_late_turn_past_the_newest_tested_yaw_stays_in_front_of_a_pillar_edge() {
	// R&C1's Kerwan case on R&C2's turn: the drawn view on the older drive (boom 5.64 at yaw -1.55083) plus 0.36 rad in flight. The
	// side plane (parallel to the boom through the +0.6 hit) left the eye 5.23 m out at yaw -1.19 where the rock is 3.613 m away;
	// with the reach samples it stays in front of it.
	let at = (K_PIV, -1.55083, 0.23472, 5.64);
	let (walls, reach) = tests_of(&mut Poly(&KERWAN), at, 5.64, false);
	let v = view_at([209.830, 146.240, 58.196], -1.55083, 0.23472);
	let wf = WallFrame { piv: Some(K_PIV), smooth: false, skipped: false, reach: None };
	let old = turn_view_walled(v, 0.36, 0.0, [5.64, 5.64], &walls, wf);
	let lo = len3(sub(old.eye, K_PIV));
	assert!(lo > 5.0 && Poly(&KERWAN).seg(K_PIV, old.eye).is_some(), "without the samples: {lo} m, inside the rock");
	let t = turn_view_walled(v, 0.36, 0.0, [5.64, 5.64], &walls, WallFrame { reach, ..wf });
	let l = len3(sub(t.eye, K_PIV));
	assert!(l < 3.6134 - 0.15 && l > 3.2, "eye {:?} {l} m from the pivot (rock at 3.613)", t.eye);
	assert!(Poly(&KERWAN).seg(K_PIV, t.eye).is_none(), "in front of the rock");
	assert_eq!(bits(&t).1, bits(&old).1, "the view turns as before");
	// No samples (the default frame) and no planes: bit for bit the old orbit.
	assert_eq!(bits(&turn_view_walled(v, 0.36, 0.0, [5.64, 5.64], &[], wf)), bits(&turn_view(v, 0.36, 0.0, 5.64)));
}

#[test]
fn turning_slowly_along_a_wall_keeps_the_boom_steady() {
	// A long wall 3 m behind the pivot (x = -3), met ever more obliquely as the boom turns 0.02 rad a field: the late eye 0..0.05 rad
	// past the newest yaw gets the boom the next field's hand will give there to within 4 cm, at 0 the hand's own (a plain min over
	// the samples around it would jump by the next sample's difference, over 0.15 m here, and back when the field lands).
	static WALL: [[f32; 2]; 2] = [[-3.0, 30.0], [-3.0, -30.0]];
	let piv = [0.0f32, 0.0, 1.0];
	let reach = |yaw: f32| match Poly(&WALL).seg(piv, eye(piv, yaw, 0.2, 6.0)) {
		Some(h) => (len3(sub(h, piv)) - 0.2).max(0.2),
		None => 6.0,
	};
	for n in 0..20 {
		let yaw = 0.3 + 0.02 * n as f32;
		let (_, r) = tests_of(&mut Poly(&WALL), (piv, yaw, 0.2, 6.0), reach(yaw), false);
		let wf = WallFrame { piv: Some(piv), smooth: false, skipped: false, reach: r };
		let r = r.unwrap();
		for o in [0.0f32, 0.005, 0.01, 0.02, 0.05] {
			let cap = reach_cap(rows(yaw + o, 0.2)[0], wf);
			assert!((cap - reach(yaw + o)).abs() < 0.04, "yaw {yaw} + {o}: cap {cap} vs the next field's {}", reach(yaw + o));
			if o == 0.0 {
				assert!((cap - r.len[REACH_HALF]).abs() < 1e-4, "at the newest yaw: the hand's own");
			}
		}
		let jump = (r.len[REACH_HALF] - r.len[REACH_HALF + 1]).abs().max((r.len[REACH_HALF] - r.len[REACH_HALF - 1]).abs());
		assert!(jump > 0.15, "a plain min would jump {jump} m");
	}
}

/// [b132 L] The segment tests one field runs at R&C1's Kerwan pillar for `want` (4 planes + the reach samples).
fn calls_of(want: [usize; 2]) -> (u32, Option<Reach>) {
	struct Count(Poly, u32);
	impl Probe for Count {
		fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
			self.1 += 1;
			self.0.seg(a, b)
		}
	}
	let mut p = Count(Poly(&KERWAN), 0);
	let r = tests_in(&mut p, (K_PIV, -1.55083, 0.23472, 5.64), 5.64, false, want).1;
	(p.1, r)
}

#[test]
fn the_reach_band_runs_only_the_tests_the_turn_can_reach() {
	// [b132 L] Tour 131 A F-1: build 131 ran all six reach samples every field (walls ~100 -> ~250 us). Now: none while the mouse
	// rests on x (build 130's four plane tests), one for a slow turn, up to three on the turn's side for a flick, all six when the
	// field before is not known.
	assert_eq!(want_of(Some(0.0)), [0, 0]);
	assert_eq!(want_of(Some(0.02)), [1, 0]);
	assert_eq!(want_of(Some(-0.05)), [0, 2]);
	assert_eq!(want_of(Some(0.18)), [3, 0]);
	assert_eq!(want_of(Some(-2.0)), [0, 3]);
	assert_eq!(want_of(None), [3, 3]);
	assert_eq!(want_of(Some(f32::NAN)), [0, 0]);
	for (want, n) in [([0, 0], 4), ([1, 0], 5), ([0, 2], 6), ([3, 0], 7), ([3, 3], 10)] {
		let (calls, r) = calls_of(want);
		assert_eq!(calls, n, "{want:?}");
		let r = r.unwrap();
		assert_eq!(r.tested.count_ones() as usize, 3 + want[0] + want[1], "{want:?} {:#x}", r.tested);
		assert!(r.has(0) && r.has(REACH_HALF) && r.has(REACH_N - 1));
	}
	let (full, part) = (calls_of([3, 3]).1.unwrap(), calls_of([0, 2]).1.unwrap());
	for k in (0..REACH_N).filter(|&k| part.has(k)) {
		assert_eq!((part.len[k], part.hits(k)), (full.len[k], full.hits(k)), "sample {k}");
	}
	assert_eq!(turn_since(Some((9, 3.1)), 10, -3.1, true).map(|d| (d * 1e4).round()), Some(832.0), "wraps through pi");
	assert_eq!(turn_since(Some((8, 0.0)), 10, 0.3, true), None, "a gap: not known");
	assert_eq!(turn_since(None, 10, 0.3, false), Some(0.0), "no x count: rest");
	let mut t = Turns::default();
	assert_eq!(t.see(10, 0.1), None);
	assert_eq!(t.see(11, 0.2), Some((10, 0.1)));
	assert_eq!(t.see(11, 0.25), Some((10, 0.1)), "a second step in field 11 turns against field 10");
	assert_eq!(t.see(12, 0.3), Some((11, 0.25)));
}

#[test]
fn the_kerwan_flick_with_the_band_stays_in_front_of_the_pillar_edge() {
	// [b132 L] Turn 0.18 a field -> three samples on the + side: the 0.36 rad in flight still ends in front of the rock, at the eye
	// all six samples give.
	let want = want_of(turn_since(Some((63, -1.73083)), 64, -1.55083, true));
	assert_eq!(want, [3, 0]);
	let at = (K_PIV, -1.55083, 0.23472, 5.64);
	let (walls, reach) = tests_in(&mut Poly(&KERWAN), at, 5.64, false, want);
	let v = view_at([209.830, 146.240, 58.196], -1.55083, 0.23472);
	let wf = WallFrame { piv: Some(K_PIV), smooth: false, skipped: false, reach };
	let t = turn_view_walled(v, 0.36, 0.0, [5.64, 5.64], &walls, wf);
	let l = len3(sub(t.eye, K_PIV));
	assert!(l < 3.6134 - 0.15 && l > 3.2, "eye {:?} {l} m from the pivot (rock at 3.613)", t.eye);
	assert!(Poly(&KERWAN).seg(K_PIV, t.eye).is_none(), "in front of the rock");
	let a = turn_view_walled(v, 0.36, 0.0, [5.64, 5.64], &walls, WallFrame { reach: tests_of(&mut Poly(&KERWAN), at, 5.64, false).1, ..wf });
	assert_eq!(bits(&a), bits(&t), "the same view as with all six samples");
}

#[test]
fn an_edge_between_a_free_sample_and_a_hit_caps_at_the_hits_hold() {
	// RV131 m1's numbers: the newest yaw free (5.64), +0.15 hits the rock at 3.61 (holds 3.41), edge at +0.05, the late eye at +0.10:
	// C5's line gave 5.64 + (3.41 - 5.64) x 0.667 = 4.15 m (0.5 m inside the rock). Now the hit's hold.
	let mut len = [5.64f32; REACH_N];
	len[REACH_HALF + 1] = 3.41;
	let r = Reach { yaw: 0.0, len, tested: (1 << REACH_N) - 1, hit: 1 << (REACH_HALF + 1) };
	let wf = WallFrame { piv: Some([0.0; 3]), smooth: false, skipped: false, reach: Some(r) };
	let f = |o: f32| rows(o, 0.2)[0];
	let cap = reach_cap(f(0.10), wf);
	assert!(cap <= 3.41 + 1e-5 && cap < 3.61 - 0.15, "cap {cap} (C5's line: 4.15)");
	for o in [0.002f32, 0.05, 0.10, 0.1499, 0.2] {
		assert!((reach_cap(f(o), wf) - 3.41).abs() < 1e-5, "o {o}: {}", reach_cap(f(o), wf));
	}
	assert!((reach_cap(f(0.0), wf) - 5.64).abs() < 1e-5, "at the newest yaw: the hand's own boom");
	assert!((reach_cap(f(-0.1), wf) - 5.64).abs() < 1e-5, "the free side keeps the goal");
	let mut w = r;
	w.len[REACH_HALF + 2] = 3.0;
	w.hit |= 1 << (REACH_HALF + 2);
	// b133 L2 (RV132 m1): two hits 0.41 m apart, no third hit in line beside them: not known to be one wall, the smaller.
	assert!((reach_cap(f(0.225), WallFrame { reach: Some(w), ..wf }) - 3.0).abs() < 1e-3, "two hits on unknown surfaces: the smaller");
	let mut u = w;
	u.tested &= !(1 << (REACH_HALF + 1));
	assert!((reach_cap(f(0.15), WallFrame { reach: Some(u), ..wf }) - 4.32).abs() < 1e-3, "an untested sample: the line between the tested ones");
}

#[test]
fn turning_slowly_along_a_wall_with_the_band_keeps_the_boom_steady() {
	// [b132 L] C5's slow turn (0.02 rad a field) with only the sample the turn reaches (`want_of` = one on the + side).
	static WALL: [[f32; 2]; 2] = [[-3.0, 30.0], [-3.0, -30.0]];
	let piv = [0.0f32, 0.0, 1.0];
	let reach = |yaw: f32| match Poly(&WALL).seg(piv, eye(piv, yaw, 0.2, 6.0)) {
		Some(h) => (len3(sub(h, piv)) - 0.2).max(0.2),
		None => 6.0,
	};
	let mut turns = Turns::default();
	for n in 0..20 {
		let yaw = 0.3 + 0.02 * n as f32;
		let want = want_of(turn_since(turns.see(n, yaw), n, yaw, true));
		assert_eq!(want, if n == 0 { [3, 3] } else { [1, 0] }, "field {n}");
		let (_, r) = tests_in(&mut Poly(&WALL), (piv, yaw, 0.2, 6.0), reach(yaw), false, want);
		let wf = WallFrame { piv: Some(piv), smooth: false, skipped: false, reach: r };
		for o in [0.0f32, 0.005, 0.01, 0.02, 0.05] {
			let cap = reach_cap(rows(yaw + o, 0.2)[0], wf);
			assert!((cap - reach(yaw + o)).abs() < 0.04, "yaw {yaw} + {o}: cap {cap} vs the next field's {}", reach(yaw + o));
		}
	}
}

/// [b133 L2] A Reach with every sample tested: `len` holds, `hit` the samples that met a wall.
fn reach_of_lens(len: [f32; REACH_N], hit: u16) -> Reach {
	Reach { yaw: 0.0, len, tested: (1 << REACH_N) - 1, hit }
}

#[test]
fn two_hits_on_different_surfaces_cap_at_the_smaller() {
	// [b133 L2] RV132 m1: the hand's own boom held by a back wall (contact 5.5, hold 5.3 < goal 5.64: a hit), the pillar at +0.15
	// (contact 3.61, hold 3.41), its edge at +0.05, the late eye at +0.10 (t = 4.667). Build 132's line gave 4.04 m (0.4 m inside
	// the pillar); now the pillar's hold.
	let mut len = [5.64f32; REACH_N];
	len[REACH_HALF] = 5.3;
	len[REACH_HALF + 1] = 3.41;
	let r = reach_of_lens(len, 1 << REACH_HALF | 1 << (REACH_HALF + 1));
	let t = REACH_HALF as f32 + 0.10 / REACH_STEP;
	assert!((r.cap_at(t) - 3.41).abs() < 1e-5, "cap {} (b132's line: 4.04)", r.cap_at(t));
	assert!(!r.one_wall(REACH_HALF, REACH_HALF + 1));
	// The back wall also at -0.15 (in line with the newest yaw's contact) does not make the pillar the same wall.
	let mut b = len;
	b[REACH_HALF - 1] = 5.5 / (-REACH_STEP).cos() - 0.2;
	let rb = reach_of_lens(b, 1 << (REACH_HALF - 1) | 1 << REACH_HALF | 1 << (REACH_HALF + 1));
	assert!((rb.cap_at(t) - 3.41).abs() < 1e-5, "{}", rb.cap_at(t));
	// Holds within 0.1 m of each other: the line (it never runs past the nearer contact).
	let mut c = len;
	c[REACH_HALF + 1] = 5.22;
	let rc = reach_of_lens(c, 1 << REACH_HALF | 1 << (REACH_HALF + 1));
	assert!((rc.cap_at(REACH_HALF as f32 + 0.5) - 5.26).abs() < 1e-5, "{}", rc.cap_at(REACH_HALF as f32 + 0.5));
}

#[test]
fn hits_in_line_with_a_third_are_one_wall_and_keep_the_line() {
	// [b133 L2] A flat wall met obliquely (normal 0.9 rad off the samples' yaw, 2 m from the pivot): every sample's contact
	// 2 / cos(o - 0.9) lies on one line, so two hits 0.6 m apart are joined by the line, also when only one other sample is tested.
	let o = |k: usize| (k as f32 - REACH_HALF as f32) * REACH_STEP;
	let mut len = [6.0f32; REACH_N];
	let mut hit = 0u16;
	for k in 0..REACH_N {
		let c = 2.0 / (o(k) - 0.9).cos();
		if c < 6.0 {
			len[k] = c - 0.2;
			hit |= 1 << k;
		}
	}
	let r = reach_of_lens(len, hit);
	let (i, j) = (REACH_HALF + 1, REACH_HALF + 2);
	assert!(r.hits(i) && r.hits(j) && (len[i] - len[j]).abs() > 0.1, "{len:?}");
	assert!(r.one_wall(i, j));
	let mid = r.cap_at(i as f32 + 0.5);
	assert!((mid - 0.5 * (len[i] + len[j])).abs() < 1e-5, "the line: {mid}");
	// Only the bracket, the newest yaw and the ends tested (a slow turn's band): the newest yaw's contact is in line.
	let mut band = r;
	band.tested = 1 | 1 << REACH_HALF | 1 << i | 1 << j | 1 << (REACH_N - 1);
	assert!(band.one_wall(i, j));
	// Only the far end in line (sample 0 misses the wall, the newest yaw untested): the +0.6 contact is enough.
	band.tested = 1 | 1 << i | 1 << j | 1 << (REACH_N - 1);
	assert!(!band.hits(0) && band.hits(REACH_N - 1) && band.one_wall(i, j));
	// A third sample off the line (a pillar 1 m nearer at +0.45) and nothing in line on the other side: not one wall.
	let mut q = r;
	q.len[j + 1] -= 1.0;
	q.tested = 1 | 1 << i | 1 << j | 1 << (j + 1) | 1 << (REACH_N - 1);
	assert!(!q.one_wall(i, j), "only the pillar sample beside the bracket");
	assert!((q.cap_at(i as f32 + 0.5) - len[j]).abs() < 1e-5, "the smaller: {}", q.cap_at(i as f32 + 0.5));
}

#[test]
fn the_edge_bracket_ramps_in_from_the_newest_yaws_own_boom() {
	// [b133 L2] RV132 m2: build 132 gave 5.64 at t = 4 and 3.41 at t = 4 + 1e-4 (a float hair of the drawn blend), so the boom
	// alternated within one field at the end of a turn. Now a ramp over 0.01 sample (1.5 mrad): continuous, the hold reached at
	// 4.01 and kept to 4.99.
	let mut len = [5.64f32; REACH_N];
	len[REACH_HALF + 1] = 3.41;
	let r = reach_of_lens(len, 1 << (REACH_HALF + 1));
	let h = REACH_HALF as f32;
	assert_eq!(r.cap_at(h), 5.64);
	for d in [1e-5f32, 1e-4, 1.5e-4] {
		assert!((r.cap_at(h + d) - 5.64).abs() < 0.04, "+{d}: {}", r.cap_at(h + d));
		assert!((r.cap_at(h - d) - 5.64).abs() < 1e-5, "-{d}: {}", r.cap_at(h - d));
	}
	let mut last = r.cap_at(h);
	for n in 1..=12 {
		let c = r.cap_at(h + 0.001 * n as f32);
		assert!(c <= last + 1e-6 && c >= 3.41 - 1e-5, "step {n}: {c} after {last}");
		last = c;
	}
	for t in [h + 0.0101, h + 0.5, h + 0.989] {
		assert!((r.cap_at(t) - 3.41).abs() < 1e-5, "{t}: {}", r.cap_at(t));
	}
	// Toward the free sample after the hit: the hold, ramped out to the free sample's own goal.
	assert!((r.cap_at(h + 1.5) - 3.41).abs() < 1e-5);
	assert!((r.cap_at(h + 2.0 - 1e-4) - 5.64).abs() < 0.04 + 1e-3, "{}", r.cap_at(h + 2.0 - 1e-4));
	assert_eq!(r.cap_at(h + 2.0), 5.64);
}

#[test]
fn past_the_last_sample_the_cap_is_that_sample() {
	// [b133 L2] RV132 nit 2: a t above REACH_N - 1 gave infinity (no upper bracket).
	let mut len = [5.64f32; REACH_N];
	len[REACH_N - 1] = 2.5;
	len[0] = 1.5;
	let r = reach_of_lens(len, 1 | 1 << (REACH_N - 1));
	let end = (REACH_N - 1) as f32;
	assert_eq!(r.cap_at(end), 2.5);
	assert_eq!(r.cap_at(end + 0.5), 2.5);
	assert_eq!(r.cap_at(f32::INFINITY), 2.5);
	assert_eq!(r.cap_at(f32::NAN), f32::INFINITY);
	assert_eq!(r.cap_at(-0.5), 1.5, "below the first sample: the first");
	assert_eq!(r.cap_at(f32::NEG_INFINITY), 1.5);
	// An end not tested: the nearest tested sample.
	let mut u = r;
	u.tested &= !(1 << (REACH_N - 1));
	assert_eq!(u.cap_at(end + 3.0), 5.64);
	assert_eq!(Reach::default().cap_at(end + 1.0), f32::INFINITY, "nothing tested");
}
