//! Tests of hud_steps.rs (moved out of the file in b62 with the new picture-rect cases).
use super::*;

/// The picture of a 1920x1080 window with a 16:9 picture: a tall left box piece for the first rows, a narrow one below.
fn segs() -> Vec<Seg> {
	vec![Seg { v0: 0.0, v1: 0.08, l: 0.31, r: 0.30 }, Seg { v0: 0.08, v1: 0.13, l: 0.20, r: 0.30 }]
}

fn find(qs: &[Quad], rect_x: f32, rect_y: f32) -> Option<&Quad> {
	qs.iter().find(|q| (q.rect[0] - rect_x).abs() < 0.5 && (q.rect[1] - rect_y).abs() < 0.5)
}

const FULL: [f32; 4] = [0.0, 0.0, 1920.0, 1080.0];
const UW: [f32; 4] = [320.0, 0.0, 1920.0, 1080.0];

#[test]
fn the_middle_stays_in_place_and_the_pieces_go_to_the_corners() {
	let qs = quads(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.0, 1.0, &segs()).expect("quads");
	let (pw, x0) = (1920.0, 320.0);
	// The meter's rows: the first segment's middle starts at the left box's end, the second one's further left (the tip stays whole).
	let m1 = find(&qs, x0 + 0.31 * pw, 0.0).expect("middle 1");
	assert_eq!(m1.uv, [0.31, 0.0, 0.70, 0.08]);
	let m2 = find(&qs, x0 + 0.20 * pw, 0.08 * 1080.0).expect("middle 2");
	assert_eq!(m2.uv, [0.20, 0.08, 0.70, 0.13]);
	// The pieces: left at the window's left edge, right at its right edge, same size as in the picture at 100 %.
	let l1 = qs.iter().find(|q| q.rect[0] == 0.0 && (q.rect[2] - 0.31 * pw).abs() < 0.5 && q.uv[0] == 0.0).expect("left piece 1");
	assert_eq!(l1.uv, [0.0, 0.0, 0.31, 0.08]);
	let r1 = qs.iter().find(|q| q.uv == [0.70, 0.0, 1.0, 0.08] && (q.rect[0] + q.rect[2] - 2560.0).abs() < 0.5).expect("right piece 1");
	assert!((r1.rect[2] - 0.30 * pw).abs() < 0.5);
	// A margin stretch exists on both sides.
	assert!(find(&qs, 0.0, 0.0).is_some() && find(&qs, x0 + pw, 0.0).is_some());
}

#[test]
fn the_scale_grows_the_pieces_about_their_corner_and_stops_where_they_would_touch() {
	let qs = quads(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.4, 1.0, &segs()).expect("quads");
	let l2 = qs.iter().find(|q| q.uv == [0.0, 0.08, 0.20, 0.13]).expect("left piece 2");
	assert!((l2.rect[0]).abs() < 0.5 && (l2.rect[1] - 0.08 * 1080.0 * 1.4).abs() < 0.5 && (l2.rect[2] - 0.20 * 1920.0 * 1.4).abs() < 0.5);
	// Too big to fit side by side: the scale is cut where the two pieces meet.
	let wide = [Seg { v0: 0.0, v1: 0.1, l: 0.45, r: 0.45 }];
	let q3 = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, true, 1.5, 1.0, &wide).expect("quads");
	let l = q3.iter().find(|q| q.uv == [0.0, 0.0, 0.45, 0.1]).unwrap();
	assert!(l.rect[2] <= 960.5, "{:?}", l.rect);
	// The same with the square HUD: the cut takes the narrower pieces into account (they may grow further) and they still never meet.
	let q4 = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.5, 0.75, &wide).expect("quads");
	let (l, r) = (q4.iter().find(|q| q.uv == [0.0, 0.0, 0.45, 0.1]).unwrap(), q4.iter().find(|q| q.uv == [0.55, 0.0, 1.0, 0.1]).unwrap());
	assert!(l.rect[0] + l.rect[2] <= r.rect[0] + 0.5 && l.rect[2] > 0.45 * 1920.0 * 0.75, "{:?} {:?}", l.rect, r.rect);
}

/// [b61] Square HUD at 16:9 in a 1920x1080 window (picture = window): the pieces stay at the picture's corners, 3/4 as wide; the
/// middle is 3/4 as wide about the centre; the room between them is the stretched inner column; nothing changes height.
#[test]
fn the_square_hud_narrows_the_pieces_at_their_corners_and_the_middle_about_the_centre() {
	let sx = 0.75;
	let qs = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, sx, &segs()).expect("quads");
	let l1 = qs.iter().find(|q| q.uv == [0.0, 0.0, 0.31, 0.08]).expect("left piece 1");
	assert!(l1.rect[0].abs() < 0.5 && (l1.rect[2] - 0.31 * 1920.0 * sx).abs() < 0.5 && (l1.rect[3] - 0.08 * 1080.0).abs() < 0.5, "{:?}", l1.rect);
	let r1 = qs.iter().find(|q| q.uv == [0.70, 0.0, 1.0, 0.08]).expect("right piece 1");
	assert!((r1.rect[0] + r1.rect[2] - 1920.0).abs() < 0.5 && (r1.rect[2] - 0.30 * 1920.0 * sx).abs() < 0.5, "{:?}", r1.rect);
	let m1 = qs.iter().find(|q| q.uv == [0.31, 0.0, 0.70, 0.08]).expect("middle 1");
	let (a, b) = (960.0 + (0.31 * 1920.0 - 960.0) * sx, 960.0 + (0.70 * 1920.0 - 960.0) * sx);
	assert!((m1.rect[0] - a).abs() < 0.5 && (m1.rect[0] + m1.rect[2] - b).abs() < 0.5, "{:?}", m1.rect);
	// [b62] The gap left of the middle at 100 %: from this segment's piece end to the middle's new start, the piece's inner column.
	let gap = qs.iter().find(|q| q.uv[0] == q.uv[2] && q.uv[1] == 0.0 && q.rect[0] < 960.0).expect("left gap");
	assert!((gap.rect[0] - 0.31 * 1920.0 * sx).abs() < 0.5 && (gap.rect[0] + gap.rect[2] - a).abs() < 0.5, "{:?}", gap.rect);
	assert!((gap.uv[0] - (0.31 - 0.5 / 1920.0)).abs() < 1e-6);
	// The gap right of the middle: from the middle's new end to the right piece's new start.
	let rgap = qs.iter().find(|q| q.uv[0] == q.uv[2] && q.uv[1] == 0.0 && q.rect[0] > 960.0).expect("right gap");
	assert!((rgap.rect[0] - b).abs() < 0.5 && (rgap.rect[0] + rgap.rect[2] - r1.rect[0]).abs() < 0.5, "{:?}", rgap.rect);
	// sx = 1 is the old drawing: the middle in place.
	let old = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 1.0, &segs()).expect("quads");
	let m = old.iter().find(|q| q.uv == [0.31, 0.0, 0.70, 0.08]).unwrap();
	assert!((m.rect[0] - 0.31 * 1920.0).abs() < 0.5 && (m.rect[2] - 0.39 * 1920.0).abs() < 0.5);
	// An out-of-range factor is refused.
	assert!(quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 1.2, &segs()).is_none());
}

/// How many quads of `qs` cover the window pixel centre (x, y).
fn cover(qs: &[Quad], x: f32, y: f32) -> usize {
	qs.iter().filter(|q| x >= q.rect[0] && x < q.rect[0] + q.rect[2] && y >= q.rect[1] && y < q.rect[1] + q.rect[3]).count()
}

/// [b62] At 100 % the square HUD covers every pixel of the picture exactly once (a fade over the whole picture keeps its level), also
/// in rows without a left piece (the field HUD: the nanotech meter is the middle, only the bolt box is a piece) and in a letterboxed picture.
#[test]
fn the_square_hud_covers_the_picture_exactly_once() {
	let field = vec![Seg { v0: 0.0, v1: 0.05, l: 0.0, r: 0.25 }, Seg { v0: 0.05, v1: 0.09, l: 0.0, r: 0.18 }, Seg { v0: 0.09, v1: 0.11, l: 0.12, r: 0.0 }];
	for (sw, sh, pic) in [(1920.0, 1080.0, FULL), (1280.0, 800.0, [0.0, 40.0, 1280.0, 720.0])] {
		for s in [segs(), field.clone()] {
			let qs = quads(1, sw, sh, pic, 1280, 720, false, 1.0, 0.75, &s).expect("quads");
			for yi in 0..40 {
				let y = pic[1] + (yi as f32 + 0.5) * pic[3] / 40.0;
				for xi in 0..(pic[2] as usize) {
					let x = pic[0] + xi as f32 + 0.5;
					assert_eq!(cover(&qs, x, y), 1, "pixel ({x}, {y}) of {pic:?} with {s:?}");
				}
			}
		}
	}
}

/// [b62] A letterboxed picture (Steam Deck 1280x800, 16:9 picture 1280x720 at y 40; review M1): the square HUD acts there, every
/// quad is moved down by the bar, the pieces stay at the picture's corners.
#[test]
fn a_letterboxed_picture_gets_the_square_hud() {
	let pic = [0.0, 40.0, 1280.0, 720.0];
	let qs = quads(1, 1280.0, 800.0, pic, 1280, 720, false, 1.0, 0.75, &segs()).expect("letterboxed picture");
	let r1 = qs.iter().find(|q| q.uv == [0.70, 0.0, 1.0, 0.08]).expect("right piece 1");
	assert!((r1.rect[1] - 40.0).abs() < 0.5 && (r1.rect[0] + r1.rect[2] - 1280.0).abs() < 0.5 && (r1.rect[2] - 0.30 * 1280.0 * 0.75).abs() < 0.5, "{:?}", r1.rect);
	let l2 = qs.iter().find(|q| q.uv == [0.0, 0.08, 0.20, 0.13]).expect("left piece 2");
	assert!((l2.rect[1] - (40.0 + 0.08 * 720.0)).abs() < 0.5 && (l2.rect[3] - 0.05 * 720.0).abs() < 0.5, "{:?}", l2.rect);
	let below = qs.iter().find(|q| q.uv == [0.0, 0.13, 1.0, 1.0]).expect("rows below");
	assert!((below.rect[1] - (40.0 + 0.13 * 720.0)).abs() < 0.5 && (below.rect[1] + below.rect[3] - 760.0).abs() < 0.5, "{:?}", below.rect);
	assert!(qs.iter().all(|q| q.rect[1] >= 39.5 && q.rect[1] + q.rect[3] <= 760.5), "nothing on the bars");
	// Corners on an ultrawide window with the square HUD: the left piece at the window's edge, 3/4 as wide.
	let uw = quads(1, 3440.0, 1440.0, [440.0, 0.0, 2560.0, 1440.0], 1920, 1440, true, 1.0, 0.75, &segs()).expect("ultrawide");
	let l1 = uw.iter().find(|q| q.uv == [0.0, 0.0, 0.31, 0.08]).unwrap();
	assert!(l1.rect[0].abs() < 0.5 && (l1.rect[2] - 0.31 * 2560.0 * 0.75).abs() < 0.5, "{:?}", l1.rect);
}

#[test]
fn a_picture_outside_the_window_or_bad_segments_give_none() {
	assert!(quads(1, 1000.0, 1080.0, UW, 1920, 1080, true, 1.0, 1.0, &segs()).is_none());
	assert!(quads(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.0, 1.0, &[]).is_none());
	assert!(quads(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.0, 1.0, &[Seg { v0: 0.1, v1: 0.1, l: 0.2, r: 0.2 }]).is_none());
	assert!(quads(1, 1920.0, 1080.0, [0.0, 0.0, 0.0, 1080.0], 1920, 1080, false, 1.0, 0.75, &segs()).is_none());
}

/// [b63 m5] Exact cover also with the picture off the window's left edge (x0 > 0: a 16:9 picture filling an ultrawide window without
/// Corners, margins included) and in the pixel rows on both sides of every segment boundary (the cover test above samples 40 rows).
#[test]
fn the_square_hud_covers_exactly_once_beside_margins_and_at_segment_boundaries() {
	let field = vec![Seg { v0: 0.0, v1: 0.05, l: 0.0, r: 0.25 }, Seg { v0: 0.05, v1: 0.09, l: 0.0, r: 0.18 }, Seg { v0: 0.09, v1: 0.11, l: 0.12, r: 0.0 }];
	for (sw, sh, pic) in [(2560.0, 1080.0, UW), (3440.0, 1440.0, [440.0, 0.0, 2560.0, 1440.0])] {
		for s in [segs(), field.clone()] {
			let qs = quads(1, sw, sh, pic, 1920, 1080, false, 1.0, 0.75, &s).expect("quads");
			let mut ys: Vec<f32> = Vec::new();
			for g in &s {
				for v in [g.v0, g.v1] {
					let b = (pic[1] + v * pic[3]).floor();
					ys.extend([b - 0.5, b + 0.5, b + 1.5].into_iter().filter(|&y| y > 0.0 && y < sh));
				}
			}
			for y in ys {
				for xi in 0..(sw as usize) {
					let x = xi as f32 + 0.5;
					assert_eq!(cover(&qs, x, y), 1, "pixel ({x}, {y}) of {pic:?} in a {sw}x{sh} window with {s:?}");
				}
			}
		}
	}
}

/// [b64] A bottom band (segments counted from the picture's bottom edge): the arena's round counter (right) and a box above a narrower
/// left one.
fn bot() -> Vec<Seg> {
	vec![Seg { v0: 0.0, v1: 0.06, l: 0.0, r: 0.2 }, Seg { v0: 0.06, v1: 0.1, l: 0.1, r: 0.25 }]
}

/// [b64] At 100 % with the square HUD a top and a bottom band (or the bottom one alone) cover every pixel of the picture exactly once:
/// every row, every column, also beside margins and in a letterboxed picture.
#[test]
fn a_bottom_band_covers_the_picture_exactly_once() {
	for (sw, sh, pic) in [(1920.0, 1080.0, FULL), (1280.0, 800.0, [0.0, 40.0, 1280.0, 720.0]), (2560.0, 1080.0, UW)] {
		for top in [segs(), Vec::new()] {
			let qs = quads_tb(1, sw, sh, pic, 1920, 1080, false, 1.0, 0.75, &top, &bot()).expect("quads");
			for yi in (pic[1] as usize)..((pic[1] + pic[3]) as usize) {
				let y = yi as f32 + 0.5;
				for xi in 0..(sw as usize) {
					let x = xi as f32 + 0.5;
					assert_eq!(cover(&qs, x, y), 1, "pixel ({x}, {y}) of {pic:?} in a {sw}x{sh} window, top {top:?}");
				}
			}
		}
	}
}

/// [b64] The bottom band's pieces are anchored at the bottom corners (picture corners at 100 %, window corners with Corners), their
/// texture rows the band's rows counted from the bottom; a scaled piece grows up from the bottom edge.
#[test]
fn the_bottom_pieces_sit_at_the_bottom_corners() {
	let near = |a: f32, b: f32| (a - b).abs() < 0.5;
	let qs = quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &segs(), &bot()).expect("quads");
	let r0 = qs.iter().find(|q| q.uv[2] == 1.0 && (q.uv[3] - 1.0).abs() < 1e-6).expect("bottom-right piece");
	assert!((r0.uv[0] - 0.8).abs() < 1e-6 && (r0.uv[1] - 0.94).abs() < 1e-6, "{:?}", r0.uv);
	assert!(near(r0.rect[0] + r0.rect[2], 1920.0) && near(r0.rect[1] + r0.rect[3], 1080.0) && near(r0.rect[2], 0.2 * 1920.0 * 0.75) && near(r0.rect[3], 0.06 * 1080.0), "{:?}", r0.rect);
	let l1 = qs.iter().find(|q| q.uv[0] == 0.0 && (q.uv[2] - 0.1).abs() < 1e-6 && (q.uv[1] - 0.9).abs() < 1e-6).expect("bottom-left piece");
	assert!((l1.uv[3] - 0.94).abs() < 1e-6, "{:?}", l1.uv);
	assert!(near(l1.rect[0], 0.0) && near(l1.rect[1], 1080.0 - 0.1 * 1080.0) && near(l1.rect[3], 0.04 * 1080.0) && near(l1.rect[2], 0.1 * 1920.0 * 0.75), "{:?}", l1.rect);
	// The rows between the bands as the game draws them.
	let mid = qs.iter().find(|q| q.uv[0] == 0.0 && q.uv[2] == 1.0 && (q.uv[1] - 0.13).abs() < 1e-6).expect("rows between");
	assert!((mid.uv[3] - 0.9).abs() < 1e-6 && near(mid.rect[1], 0.13 * 1080.0) && near(mid.rect[1] + mid.rect[3], 0.9 * 1080.0), "{:?}", mid.rect);
	// Corners at 125 % on an ultrawide window: at the window's bottom corners, grown up from the bottom edge.
	let qs = quads_tb(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.25, 1.0, &segs(), &bot()).expect("quads");
	let r0 = qs.iter().find(|q| q.uv[2] == 1.0 && (q.uv[3] - 1.0).abs() < 1e-6).expect("bottom-right piece");
	assert!(near(r0.rect[0] + r0.rect[2], 2560.0) && near(r0.rect[1] + r0.rect[3], 1080.0) && near(r0.rect[2], 0.2 * 1920.0 * 1.25) && near(r0.rect[3], 0.06 * 1080.0 * 1.25), "{:?}", r0.rect);
	let l1 = qs.iter().find(|q| q.uv[0] == 0.0 && (q.uv[2] - 0.1).abs() < 1e-6 && (q.uv[1] - 0.9).abs() < 1e-6).expect("bottom-left piece");
	assert!(near(l1.rect[0], 0.0) && near(l1.rect[1] + l1.rect[3], 1080.0 - 0.06 * 1080.0 * 1.25) && near(l1.rect[3], 0.04 * 1080.0 * 1.25), "{:?}", l1.rect);
	// The top band's pieces are where `quads` alone puts them.
	let alone = quads(1, 2560.0, 1080.0, UW, 1920, 1080, true, 1.25, 1.0, &segs()).expect("quads");
	for p in alone.iter().filter(|q| q.uv[3] <= 0.13 + 1e-6 && q.uv[0] == 0.0 && q.uv[2] > 0.0) {
		assert!(qs.iter().any(|q| q.uv == p.uv && q.rect == p.rect), "{:?} {:?}", p.uv, p.rect);
	}
}

/// [b64] Bands that overlap (more than the whole height) or are both empty are refused.
#[test]
fn overlapping_or_empty_bands_give_none() {
	let tall = [Seg { v0: 0.0, v1: 0.6, l: 0.2, r: 0.2 }];
	assert!(quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &tall, &tall).is_none());
	assert!(quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &[], &[]).is_none());
	assert!(quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &segs(), &[Seg { v0: 0.0, v1: 0.1, l: 0.5, r: 0.5 }]).is_none());
	assert!(quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &[], &bot()).is_some());
}

/// [b67] Under a piece that shrank (HUD scale below 100 %) the fill never repeats box art: in the flights the strict deep try ends the
/// bottom band right at the radar's top tab, so the band's last row holds the radar's frame (tour b66_fl_scale75: a solid pale-blue block
/// above the shrunken radar). No quad stretches a texture row (each fill is in place: its texture rows = its screen rows), the fill under
/// a piece is the segment's inner column, and every pixel of the band's rows is covered (no hole where the box used to be). Top band too.
#[test]
fn a_shrunken_piece_leaves_no_stretched_box_row() {
	let radar = vec![Seg { v0: 0.0, v1: 0.12, l: 0.0, r: 0.22 }, Seg { v0: 0.12, v1: 0.16, l: 0.0, r: 0.1 }];
	for (top, b) in [(Vec::new(), radar.clone()), (segs(), bot()), (segs(), Vec::new())] {
		for scale in [0.75f32, 0.5] {
			let qs = quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, scale, 0.75, &top, &b).expect("quads");
			for qd in &qs {
				let row_stretch = (qd.uv[3] - qd.uv[1]).abs() < 1e-6 && qd.uv[0] != qd.uv[2];
				assert!(!row_stretch, "a stretched texture row {:?} at {:?} (scale {scale})", qd.uv, qd.rect);
				// Every quad with uv rows inside a band is drawn either as a piece (scaled rows) or in place (same rows as on screen).
				let in_place = |v0: f32, v1: f32| (qd.rect[1] - v0 * 1080.0).abs() < 0.5 && (qd.rect[1] + qd.rect[3] - v1 * 1080.0).abs() < 0.5;
				let piece = qd.uv[0] == 0.0 || qd.uv[2] == 1.0;
				let column = qd.uv[0] == qd.uv[2];
				if column {
					assert!(in_place(qd.uv[1], qd.uv[3]), "a column fill not in place {:?} at {:?}", qd.uv, qd.rect);
				} else if !piece {
					assert!(in_place(qd.uv[1], qd.uv[3]), "{:?} at {:?}", qd.uv, qd.rect);
				}
			}
			for yi in (0..1080).step_by(2) {
				let y = yi as f32 + 0.5;
				for xi in (0..1920).step_by(3) {
					assert!(cover(&qs, xi as f32 + 0.5, y) >= 1, "hole at ({xi}, {yi}) scale {scale} top {top:?} bot {b:?}");
				}
			}
		}
	}
	// The radar alone at 75 %: under the shrunken piece (screen rows from the bottom 0.16 * 0.75 .. 0.16) the fill is the inner column of
	// the segment of those rows, right-aligned at the picture's edge, as wide as the narrowest piece; flipped to the bottom like the band.
	let qs = quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 0.75, 0.75, &[], &radar).expect("quads");
	let w = 0.1 * 1920.0 * 0.75 * 0.75;
	let under: Vec<([f32; 4], [f32; 4])> = qs.iter().filter(|q| q.uv[0] == q.uv[2] && (q.rect[0] + q.rect[2] - 1920.0).abs() < 0.5 && (q.rect[2] - w).abs() < 0.5).map(|q| (q.rect, q.uv)).collect();
	// 0.16 * 0.75 = 0.12: only the second segment's rows (0.12 .. 0.16), its inner column in place.
	assert_eq!(under.len(), 1, "{under:?}");
	let (r, u) = under[0];
	assert!((r[1] - 1080.0 * (1.0 - 0.16)).abs() < 0.5 && (r[1] + r[3] - 1080.0 * (1.0 - 0.12)).abs() < 0.5, "{r:?}");
	assert!((u[0] - (1.0 - 0.1 + 0.5 / 1920.0)).abs() < 1e-6 && (u[1] - 0.84).abs() < 1e-6 && (u[3] - 0.88).abs() < 1e-6, "{u:?}");
	// At 50 % the rows 0.08 .. 0.16: the first segment's inner column for 0.08 .. 0.12, the second's below.
	let qs = quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 0.5, 0.75, &[], &radar).expect("quads");
	let w = 0.1 * 1920.0 * 0.5 * 0.75;
	let mut under: Vec<([f32; 4], [f32; 4])> = qs.iter().filter(|q| q.uv[0] == q.uv[2] && (q.rect[0] + q.rect[2] - 1920.0).abs() < 0.5 && (q.rect[2] - w).abs() < 0.5).map(|q| (q.rect, q.uv)).collect();
	under.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
	assert_eq!(under.len(), 2, "{under:?}");
	assert!((under[0].1[0] - (1.0 - 0.1 + 0.5 / 1920.0)).abs() < 1e-6 && (under[1].1[0] - (1.0 - 0.22 + 0.5 / 1920.0)).abs() < 1e-6, "{under:?}");
	assert!((under[1].0[1] + under[1].0[3] - 1080.0 * (1.0 - 0.08)).abs() < 0.5, "{under:?}");
}

/// [b67 n4] The two pieces of a row never cover the same columns: rows whose pieces would overlap (or meet, l + r > 0.95) or hold
/// NaN fractions are refused; a negative width is no piece.
#[test]
fn overlapping_pieces_are_refused_and_widths_clamped() {
	for g in [Seg { v0: 0.0, v1: 0.1, l: 0.6, r: 0.5 }, Seg { v0: 0.0, v1: 0.1, l: f32::NAN, r: 0.2 }, Seg { v0: 0.0, v1: f32::NAN, l: 0.2, r: 0.2 }] {
		assert!(quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 0.75, 0.75, &[g]).is_none(), "{g:?}");
	}
	let qs = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 0.75, &[Seg { v0: 0.0, v1: 0.1, l: -0.2, r: 0.3 }]).expect("quads");
	assert!(qs.iter().all(|q| q.uv[0] >= 0.0 && q.uv[2] <= 1.0), "uv out of the picture");
	let l = clamped(&[Seg { v0: 0.0, v1: 0.1, l: 0.7, r: 0.6 }]);
	assert!((l[0].l + l[0].r - 1.0).abs() < 1e-6 && l[0].l == 0.7, "{l:?}");
	for sx in [1.0f32, 0.75] {
		for scale in [0.5f32, 1.0, 1.5] {
			let qs = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, scale, sx, &[Seg { v0: 0.0, v1: 0.1, l: 0.47, r: 0.47 }]).expect("quads");
			let (l, r) = (qs.iter().find(|q| q.uv == [0.0, 0.0, 0.47, 0.1]).unwrap(), qs.iter().find(|q| q.uv == [0.53, 0.0, 1.0, 0.1]).unwrap());
			assert!(l.rect[0] + l.rect[2] <= r.rect[0] + 0.5, "{:?} {:?}", l.rect, r.rect);
		}
	}
}

/// [b68 n1-67] Piece segments that are not contiguous (a piece, rows without one, a piece again): the rows a shrunken piece leaves in its
/// own segment are filled in place too (build 67 filled only rows `end * s .. end` and left a hole in the first piece's rows).
#[test]
fn a_shrunken_piece_above_rows_without_one_leaves_no_hole() {
	let segs = vec![Seg { v0: 0.0, v1: 0.08, l: 0.2, r: 0.15 }, Seg { v0: 0.08, v1: 0.16, l: 0.0, r: 0.15 }, Seg { v0: 0.16, v1: 0.24, l: 0.2, r: 0.0 }];
	for scale in [0.75f32, 0.5] {
		for flip in [false, true] {
			let (top, b) = if flip { (Vec::new(), segs.clone()) } else { (segs.clone(), Vec::new()) };
			let qs = quads_tb(1, 1920.0, 1080.0, FULL, 1920, 1080, false, scale, 0.75, &top, &b).expect("quads");
			for qd in &qs {
				assert!(!((qd.uv[3] - qd.uv[1]).abs() < 1e-6 && qd.uv[0] != qd.uv[2]), "a stretched texture row {:?}", qd.uv);
			}
			for yi in (0..1080).step_by(2) {
				for xi in (0..1920).step_by(3) {
					assert!(cover(&qs, xi as f32 + 0.5, yi as f32 + 0.5) >= 1, "hole at ({xi}, {yi}) scale {scale} flip {flip}");
				}
			}
		}
	}
	// The ranges left uncovered.
	assert_eq!(uncovered(0.0, 0.08, &[(0.0, 0.06), (0.12, 0.18)]), vec![(0.06, 0.08)]);
	assert_eq!(uncovered(0.16, 0.24, &[(0.0, 0.06), (0.12, 0.18)]), vec![(0.18, 0.24)]);
	assert_eq!(uncovered(0.0, 0.1, &[(0.02, 0.04), (0.03, 0.05)]), vec![(0.0, 0.02), (0.05, 0.1)]);
	assert!(uncovered(0.0, 0.1, &[(0.0, 0.2)]).is_empty());
}

/// [b68 n4-67] Any non-finite piece width is refused (l = -inf with a finite r summed to -inf and passed), and the widest pieces are
/// taken from the clamped segments: a left piece wider than the picture with a negative right one is drawn as the whole picture's
/// width, not shrunken by 1 / 1.2.
#[test]
fn non_finite_widths_are_refused_and_the_scale_uses_the_clamped_pieces() {
	for g in [Seg { v0: 0.0, v1: 0.1, l: f32::NEG_INFINITY, r: 0.2 }, Seg { v0: 0.0, v1: 0.1, l: 0.2, r: f32::INFINITY }] {
		assert!(quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 1.0, &[g]).is_none(), "{g:?}");
	}
	let qs = quads(1, 1920.0, 1080.0, FULL, 1920, 1080, false, 1.0, 1.0, &[Seg { v0: 0.0, v1: 0.1, l: 1.2, r: -0.5 }]).expect("quads");
	let p = qs.iter().find(|q| q.uv == [0.0, 0.0, 1.0, 0.1]).expect("the left piece");
	assert!((p.rect[2] - 1920.0).abs() < 0.5 && (p.rect[3] - 108.0).abs() < 0.5, "{:?}", p.rect);
}
