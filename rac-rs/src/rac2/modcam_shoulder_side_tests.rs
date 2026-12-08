//! [b87 S] Tests of `modcam_shoulder_side.rs` (R&C1's shoulder tests, ported; the R&C1-only tuning knob is not ported).
use super::*;
use rac_engine::fmath::Fm;

/// The PAL field's rates (k_of(TAU_IN), k_of(TAU_OUT), CLAMP_RATE * 0.02).
const PAL: Rates = Rates { k_in: 0.181, k_out: 0.077, clamp: 0.12 };
const USA_DT: f32 = 1001.0 / 60000.0;
const REACH: f32 = SIDE + MARGIN + LOOK;
const NO_LEAD: [f32; 2 * LEAD.len()] = [f32::INFINITY; 2 * LEAD.len()];

fn wall(d: f32, hard: bool) -> Option<Contact> {
	Some(Contact { d, hard })
}

/// `ease_side` without the snapped flag.
fn ease(cur: f32, main: Option<Contact>, lead: &[f32]) -> f32 {
	ease_side(cur, SIDE, main, lead, PAL).0
}

/// A probe that counts its calls and finds a wall `at` metres along +y (the camera's right in `apply_*` tests), `hard` as given.
struct Count {
	calls: u32,
	at: Option<(f32, bool)>,
}

impl Probe for Count {
	fn seg(&mut self, a: V3, b: V3) -> Option<V3> {
		self.seg_hard(a, b).map(|h| h.0)
	}
	fn seg_hard(&mut self, a: V3, b: V3) -> Option<(V3, bool)> {
		self.calls += 1;
		let (d, hard) = self.at?;
		let dy = b[1] - a[1];
		(dy > d).then(|| ([a[0] + (b[0] - a[0]) * d / dy, a[1] + d, a[2]], hard))
	}
}

#[test]
fn the_numbers_frame_ratchet_left_of_centre() {
	let tan = SIDE / DIST;
	assert!((0.19..0.47).contains(&tan), "{tan}");
	assert!(LIFT < AIM_LIFT && MARGIN < SIDE && HARD < MARGIN);
}

#[test]
fn the_row_reads_r_and_c1_keys() {
	let o = |t: &str| from_opts(&PcOptions::parse(t));
	assert!(o("strafe=on\naimcam=shoulder\n") && o("aimcam=Shoulder\n"), "no strafe key = on");
	assert!(!o("") && !o("strafe=on\n") && !o("strafe=on\naimcam=steady\n") && !o("aimcam=level\n"), "Raised");
	assert!(!o("strafe=off\naimcam=shoulder\n"), "Off keeps the key but is Off");
}

#[test]
fn raised_and_off_keep_the_old_lift_constants_on_both_discs() {
	// The row not on Shoulder: every field gives Raised's constants bit for bit, PAL and USA, and the mix stays 0.
	for dt in [0.02, USA_DT] {
		let mut sh = Sh::ZERO;
		for _ in 0..30 {
			let lp = sh.lift_params(dt);
			assert_eq!((lp.max.to_bits(), lp.blend, lp.cap_step.to_bits()), (AIM_LIFT.to_bits(), AIM_BLEND, AIM_CAP_STEP.to_bits()), "dt {dt}");
		}
		assert_eq!(sh.mix, 0.0);
		sh.reset();
		assert_eq!(sh, Sh::ZERO);
	}
	// The row on Shoulder but mix still 0 (no field yet): the Shoulder blend, the old cap step.
	let (b, cap) = raised_params(0.0, true, USA_DT);
	assert_eq!((b, cap.to_bits()), (14, AIM_CAP_STEP.to_bits()));
	let (b, cap) = raised_params(0.4, false, USA_DT);
	assert_eq!(b, 14);
	assert!((cap - AIM_CAP_STEP * USA_DT / PAL_DT).abs() < 1e-7);
	assert_eq!(raised_params(1.0, true, 0.02).0, AIM_BLEND);
}

#[test]
fn the_mode_blends_over_the_blend_and_a_reset_takes_the_row_at_once() {
	let mut sh = Sh::ZERO;
	sh.set_on(true);
	let first = sh.lift_params(0.02);
	assert!(first.max < AIM_LIFT && first.max > LIFT, "one field in: {}", first.max);
	for _ in 0..20 {
		sh.lift_params(0.02);
	}
	assert_eq!((sh.mix, sh.lift_params(0.02).max), (1.0, LIFT));
	// Back to Raised: eases down again, then the old constants.
	sh.set_on(false);
	for _ in 0..20 {
		sh.lift_params(0.02);
	}
	assert_eq!(sh.lift_params(0.02), LiftParams::RAISED);
	// A reset (seed, hand-back) starts the next aim in the row's mode at once.
	sh.set_on(true);
	sh.reset();
	assert_eq!(sh.mix, 1.0);
	assert!(sh.side().is_infinite());
}

#[test]
fn the_blend_takes_the_same_time_on_both_discs() {
	assert_eq!(blend_fields(0.02), 12);
	let n = blend_fields(USA_DT);
	assert!((n as f32 * USA_DT - BLEND_S).abs() < USA_DT, "{n} USA fields");
	assert!(blend_fields(0.0) >= 1);
	assert_eq!(max_lift(0.0, LIFT).to_bits(), AIM_LIFT.to_bits());
	assert_eq!(max_lift(1.0, LIFT), LIFT);
	assert!((max_lift(0.5, LIFT) - 0.5 * (AIM_LIFT + LIFT)).abs() < 1e-6);
}

#[test]
fn raised_and_off_leave_the_camera_alone_without_a_probe() {
	let (piv, right, fwd) = ([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
	let mut p = Count { calls: 0, at: Some((0.5, true)) };
	let mut sh = Sh::ZERO;
	for aim_t in 0..=AIM_BLEND {
		sh.lift_params(0.02);
		let (q, g) = sh.apply(&mut p, piv, right, fwd, aim_t, 5.64, 2.0, 5.64, 0.02);
		assert_eq!((q, g.to_bits()), (piv, 5.64f32.to_bits()), "aim_t {aim_t}");
	}
	assert_eq!(p.calls, 0, "no probe in Raised");
	assert!(inert(0.7, 0) && !inert(0.7, 1) && !inert(1.0, AIM_BLEND));
	// The boom release of Raised is the old fixed step on both discs, held aim or not.
	for dt in [0.02, USA_DT] {
		for aiming in [false, true] {
			assert_eq!(sh.release(aiming, dt).to_bits(), RELEASE.to_bits());
		}
	}
	assert_eq!(RELEASE.to_bits(), 0.1f32.to_bits());
}

#[test]
fn a_shoulder_aim_shifts_right_shortens_the_boom_and_lets_go_after() {
	let (piv, right, fwd) = ([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
	let mut p = Count { calls: 0, at: None };
	let mut sh = Sh::ZERO;
	sh.set_on(true);
	sh.reset();
	let blend = sh.lift_params(0.02).blend;
	let (q, g) = sh.apply(&mut p, piv, right, fwd, blend, 5.64, 5.64, 5.64, 0.02);
	assert!((q[1] - SIDE).abs() < 1e-6 && q[0] == 0.0 && q[2] == 0.0, "full shift to the right: {q:?}");
	assert!((g - DIST).abs() < 1e-6, "{g}");
	assert_eq!(p.calls, 1 + 2 * LEAD.len() as u32, "side line + lead probes");
	// The aim ends: the boom grows back fast until it has its goal, then the normal release.
	let (q, g) = sh.apply(&mut p, piv, right, fwd, 0, 5.64, DIST, 5.64, 0.02);
	assert_eq!((q, g), (piv, 5.64));
	assert!((sh.release(false, 0.02) - 0.3).abs() < 1e-6 && sh.release(true, 0.02) == RELEASE);
	sh.apply(&mut p, piv, right, fwd, 0, 5.64, 5.64, 5.64, 0.02);
	assert_eq!(sh.release(false, 0.02), RELEASE, "boom back: normal release");
	// A terrain wall 0.5 m to his right: the shifted pivot never goes behind it.
	let mut w = Count { calls: 0, at: Some((0.5, true)) };
	let (q, _) = sh.apply(&mut w, piv, right, fwd, blend, 5.64, 5.64, 5.64, 0.02);
	assert!(q[1] <= 0.5 - HARD + 1e-6, "{q:?}");
}

#[test]
fn the_boom_caps_to_the_shoulder_distance() {
	assert!((goal(5.64, 0.0, DIST, 1.0) - DIST).abs() < 1e-6);
	assert!((goal(2.5, 0.0, DIST, 1.0) - 2.5).abs() < 1e-6, "a closer boom is not pushed out");
	assert!((goal(5.64, 0.0, DIST, 0.5) - 0.5 * (5.64 + DIST)).abs() < 1e-5);
	assert_eq!(goal(5.64, 0.0, DIST, 0.0), 5.64);
}

#[test]
fn a_fresh_state_takes_the_wanted_value_at_once() {
	assert_eq!(ease(f32::INFINITY, None, &NO_LEAD), SIDE);
	let want = ease(f32::INFINITY, wall(1.0, false), &NO_LEAD);
	assert!((want - soft_min(1.0 - MARGIN, SIDE, LOOK)).abs() < 1e-6 && want < SIDE);
	assert!(Sh::ZERO.side.is_infinite() && Sh::ZERO.mix == 0.0 && !Sh::ZERO.out);
}

#[test]
fn the_pal_rates_are_the_springs() {
	let r = rates(0.02);
	assert!((r.k_in - PAL.k_in).abs() < 1e-3 && (r.k_out - PAL.k_out).abs() < 1e-3 && (r.clamp - PAL.clamp).abs() < 1e-6);
}

#[test]
fn a_wall_beyond_the_shift_only_eases_the_shift_in() {
	for d in [1.5f32, 1.6, 1.8, 2.0, 2.2, 3.0] {
		let next = ease(SIDE, wall(d, true), &NO_LEAD);
		assert!(SIDE - next <= 0.12, "wall at {d}: {SIDE} -> {next}");
		assert!(next <= SIDE && next >= 0.0);
	}
	let mut s = SIDE;
	for _ in 0..200 {
		s = ease(s, wall(1.0, true), &NO_LEAD);
	}
	assert!((s - soft_min(1.0 - MARGIN, SIDE, LOOK)).abs() < 1e-3 && (0.45..=0.75).contains(&s), "{s}");
	let next = ease(s, None, &NO_LEAD);
	assert!(next > s && next - s <= (SIDE - s) * PAL.k_out + 1e-6);
}

#[test]
fn a_wall_the_shifted_pivot_is_past_ends_the_shift_at_once_but_an_enemy_does_not() {
	let (next, snapped) = ease_side(SIDE, SIDE, wall(0.5, true), &NO_LEAD, PAL);
	assert!(snapped && (next - (0.5 - HARD)).abs() < 1e-6, "{next}");
	assert_eq!(ease_side(SIDE, SIDE, wall(0.0, true), &NO_LEAD, PAL), (0.0, true));
	let (moby, snapped) = ease_side(SIDE, SIDE, wall(0.5, false), &NO_LEAD, PAL);
	assert!(!snapped && SIDE - moby <= (SIDE - 0.2) * PAL.k_in + 1e-6 && moby > next);
	assert_eq!(ease_side(SIDE, SIDE, wall(f32::NAN, true), &[f32::NAN; 4], PAL), (SIDE, false));
}

#[test]
fn a_wall_within_the_margin_is_not_snapped_to_but_pulled_to_at_the_clamp_rate() {
	let (next, snapped) = ease_side(SIDE, SIDE, wall(1.4, true), &NO_LEAD, PAL);
	assert!(!snapped && next <= SIDE && SIDE - next <= PAL.clamp + 1e-6 && next >= 1.4 - HARD - 1e-6, "{next}");
	let (next, snapped) = ease_side(SIDE, SIDE, None, &[0.2, f32::INFINITY, f32::INFINITY, f32::INFINITY], PAL);
	assert!(!snapped && (SIDE - next - (SIDE - 0.0) * PAL.k_in).abs() < 1e-6, "{next}");
}

#[test]
fn the_shift_follows_an_approaching_wall_without_jumps() {
	for speed in [0.01f32, 0.03, 0.06, 0.1] {
		let (mut cur, mut d) = (f32::INFINITY, 4.0f32);
		while d > 0.3 {
			d -= speed;
			let (next, snapped) = ease_side(cur, SIDE, wall(d, true), &NO_LEAD, PAL);
			assert!(!snapped, "speed {speed}, wall at {d}: snapped to {next} from {cur}");
			assert!(next <= d + 1e-6, "past the wall: {next} at {d}");
			if cur.is_finite() {
				assert!((cur - next).abs() <= 0.15, "speed {speed}, wall at {d}: {cur} -> {next}");
			}
			cur = next;
		}
	}
	assert_eq!(ease(SIDE, wall(0.1, true), &NO_LEAD), 0.0);
}

/// Segment from the pivot (0, 0) to `e` against the box `[x0, x1, y0, y1]` (x to the right, y ahead): the hit fraction.
fn ray_box(e: [f32; 2], b: [f32; 4]) -> Option<f32> {
	let (mut t0, mut t1) = (0.0f32, 1.0f32);
	for (d, lo, hi) in [(e[0], b[0], b[1]), (e[1], b[2], b[3])] {
		if d.abs() < 1e-9 {
			if lo > 0.0 || hi < 0.0 {
				return None;
			}
			continue;
		}
		let (a, z) = (lo / d, hi / d);
		(t0, t1) = (t0.max(a.min(z)), t1.min(a.max(z)));
		if t0 > t1 {
			return None;
		}
	}
	Some(t0)
}

/// What `probes` finds for the box `b` (a pillar, in world axes, pivot at the origin) with the camera turned by `rot`.
fn cast_box(rot: f32, b: [f32; 4]) -> (Option<Contact>, [f32; 2 * LEAD.len()]) {
	let (s, c) = rot.fsin_cos();
	let proj = |off: f32| {
		let e = [REACH * c - off * s, REACH * s + off * c];
		ray_box(e, b).map(|t| t * (e[0] * c + e[1] * s))
	};
	let main = proj(0.0).map(|d| Contact { d, hard: true });
	let mut lead = NO_LEAD;
	for (slot, off) in lead.iter_mut().zip(LEAD.iter().flat_map(|&l| [l, -l])) {
		*slot = proj(off).unwrap_or(f32::INFINITY);
	}
	(main, lead)
}

/// Which probes `sweep` feeds `ease_side`: the side line alone, plus the raw lead probes, plus the lead probes held (what `apply` does).
#[derive(Clone, Copy, PartialEq)]
enum Lead {
	Off,
	Raw,
	Held,
}

/// Runs a pillar through the probes (`pose(f)` gives the camera turn and the box at field `f`): the largest one-field change of the
/// shift and the fields where it snapped.
fn sweep(pose: impl Fn(i32) -> (f32, [f32; 4]), leads: Lead) -> (f32, Vec<i32>) {
	let (mut cur, mut worst, mut snaps, mut hold) = (f32::INFINITY, 0.0f32, Vec::new(), Hold::NONE);
	for f in -60..120 {
		let (rot, b) = pose(f);
		let (main, lead) = cast_box(rot, b);
		let held = [hold_lead(&mut hold, &lead, 10)];
		let lead: &[f32] = match leads {
			Lead::Off => &NO_LEAD,
			Lead::Raw => &lead,
			Lead::Held => &held,
		};
		let (next, snapped) = ease_side(cur, SIDE, main, lead, PAL);
		if cur.is_finite() {
			worst = worst.max((next - cur).abs());
		}
		if snapped {
			snaps.push(f);
		}
		cur = next;
	}
	(worst, snaps)
}

#[test]
fn walking_past_a_pillar_edge_never_snaps_the_shift() {
	for xp in [0.8f32, 1.0, 1.2, 1.4] {
		for v in [0.08f32, 0.12, 0.16] {
			let (worst, snaps) = sweep(|f| (0.0, [xp, xp + 1.0, 3.0 - v * f as f32, 4.0 - v * f as f32]), Lead::Held);
			assert!(worst <= 0.15 && snaps.is_empty(), "pillar at {xp}, {v} m a field: worst {worst}, snaps {snaps:?}");
		}
		let (alone, snaps) = sweep(|f| (0.0, [xp, xp + 1.0, 3.0 - 0.12 * f as f32, 4.0 - 0.12 * f as f32]), Lead::Off);
		if xp <= 1.0 {
			assert!(alone > 0.3 && !snaps.is_empty(), "pillar at {xp}: worst {alone}");
		}
	}
}

#[test]
fn turning_the_camera_past_a_pillar_edge_never_snaps_the_shift() {
	for xp in [0.8f32, 1.0, 1.2, 1.4] {
		for turn in [0.03f32, 0.06, 0.1, 0.15] {
			let (worst, snaps) = sweep(|f| (turn * f as f32, [xp, xp + 1.0, 0.5, 1.5]), Lead::Held);
			assert!(worst <= 0.15 && snaps.is_empty(), "pillar at {xp}, turn {turn}: worst {worst}, snaps {snaps:?}");
		}
	}
	for xp in [0.5f32, 0.6] {
		let (worst, snaps) = sweep(|f| (0.0, [xp, xp + 1.0, 3.0 - 0.16 * f as f32, 4.0 - 0.16 * f as f32]), Lead::Held);
		assert!(worst <= 0.25 && snaps.len() <= 2, "pillar at {xp}: worst {worst}, snaps {snaps:?}");
	}
}

#[test]
fn a_thin_post_walked_past_pulls_the_shift_in_without_a_pop() {
	let post = |xp: f32, v: f32| move |f: i32| (0.0, [xp, xp + 0.1, 3.0 - v * f as f32, 3.1 - v * f as f32]);
	for xp in [0.8f32, 0.9, 1.0, 1.2] {
		for v in [0.08f32, 0.12, 0.16] {
			let (worst, snaps) = sweep(post(xp, v), Lead::Held);
			assert!(worst <= if xp < 0.9 { 0.16 } else { 0.15 } && snaps.is_empty(), "post at {xp}, {v} m a field: worst {worst}, snaps {snaps:?}");
			if xp <= 0.9 {
				let (raw, snaps) = sweep(post(xp, v), Lead::Raw);
				assert!(raw > 0.25 && !snaps.is_empty(), "without the hold, post at {xp}, {v} m a field: worst {raw}, snaps {snaps:?}");
			}
		}
	}
	for v in [0.08f32, 0.12] {
		let (worst, snaps) = sweep(post(0.7, v), Lead::Held);
		assert!(worst <= 0.16 && snaps.is_empty(), "post at 0.7, {v} m a field: worst {worst}, snaps {snaps:?}");
	}
}

#[test]
fn the_lead_hold_keeps_the_nearest_contact_for_a_fifth_of_a_second() {
	let (inf, mut h) = (f32::INFINITY, Hold::NONE);
	assert_eq!(hold_lead(&mut h, &[inf; 4], 10), inf);
	assert_eq!(hold_lead(&mut h, &[inf, 0.8, f32::NAN, 1.1], 10), 0.8);
	for _ in 0..10 {
		assert_eq!(hold_lead(&mut h, &[inf, f32::NAN], 10), 0.8);
	}
	assert_eq!(hold_lead(&mut h, &[inf; 4], 10), inf);
	assert_eq!(hold_lead(&mut h, &[0.8], 10), 0.8);
	assert_eq!(hold_lead(&mut h, &[0.6], 10), 0.6);
	for _ in 0..10 {
		assert_eq!(hold_lead(&mut h, &[0.9], 10), 0.6);
	}
	assert_eq!(hold_lead(&mut h, &[0.9], 10), 0.9);
	assert_eq!((hold_fields(0.02), hold_fields(USA_DT), hold_fields(0.0) >= 1), (10, 12, true));
}

#[test]
fn a_lead_probe_counts_walls_only() {
	let contact = |hard| Some(Contact { d: 1.2, hard });
	assert_eq!([lead_d(contact(true)), lead_d(contact(false)), lead_d(None)], [1.2, f32::INFINITY, f32::INFINITY]);
}

#[test]
fn the_boom_releases_at_the_old_rate_unless_a_shoulder_aim_is_blending_out() {
	assert_eq!(release_rate(false, false, 0.02).to_bits(), RELEASE.to_bits());
	assert_eq!(release_rate(true, true, 0.02).to_bits(), RELEASE.to_bits(), "held aim: the normal release");
	assert!((release_rate(true, false, 0.02) - 0.3).abs() < 1e-6);
	assert!(release_rate(true, false, USA_DT) < release_rate(true, false, 0.02));
	assert!(idle_out(0.3, true, 2.0, 5.0, 5.0) && !idle_out(0.3, true, 5.0, 5.0, 5.0) && !idle_out(0.3, false, 2.0, 5.0, 5.0));
	assert!(!idle_out(0.0, true, 0.0, 5.0, 5.0));
}
