//! Tests of hud_layout.rs (moved out in b62 with the new ones).
use super::*;

#[test]
fn the_rows_round_trip_and_the_defaults_write_no_key() {
	let mut o = PcOptions::default();
	assert_eq!((value(&o, KEY_POS), value(&o, KEY_SCALE), value(&o, KEY_SHAPE)), (Some(0), Some(100), Some(0)));
	assert!(apply(&mut o, KEY_POS, 1) && apply(&mut o, KEY_SCALE, 125) && apply(&mut o, KEY_SHAPE, 1));
	assert_eq!((o.extra_get(KEY_POS), o.extra_get(KEY_SCALE), o.extra_get(KEY_SHAPE)), (Some("corners"), Some("125"), Some("ps2")));
	assert_eq!((value(&o, KEY_POS), value(&o, KEY_SCALE), value(&o, KEY_SHAPE)), (Some(1), Some(125), Some(1)));
	assert!(!square(&PcOptions::parse(&o.to_text())), "the shape survives the file");
	assert!(apply(&mut o, KEY_POS, 0) && apply(&mut o, KEY_SCALE, 100) && apply(&mut o, KEY_SHAPE, 0));
	assert_eq!((o.extra_get(KEY_POS), o.extra_get(KEY_SCALE), o.extra_get(KEY_SHAPE)), (None, None, None));
	assert!(!apply(&mut o, "hud", 1) && value(&o, "hud").is_none());
	// A hand-edited file snaps into the row's range.
	assert_eq!(scale_pct(&PcOptions::parse("hudscale=300\n")), 150);
	assert_eq!(scale_pct(&PcOptions::parse("hudscale=33\n")), 75);
	assert_eq!(scale_pct(&PcOptions::parse("hudscale=x\n")), 100);
}

const W: usize = 512;
const H: usize = 288;
fn rect(x0: usize, x1: usize, y0: usize, y1: usize) -> impl Fn(usize) -> bool {
	move |i: usize| i % W >= x0 && i % W < x1 && i / W >= y0 && i / W < y1
}

/// The combat HUD: nanotech box, the meter between with a tip under the box's tail, bolt box.
fn combat(i: usize) -> bool {
	rect(10, 150, 0, 18)(i) || rect(10, 60, 18, 30)(i) || rect(160, 350, 0, 18)(i) || rect(120, 350, 18, 30)(i) || rect(370, 500, 0, 30)(i)
}

/// The segment that holds row `y`.
fn at(segs: &[Seg], y: usize) -> Seg {
	*segs.iter().find(|s| (s.v0 * H as f32).round() as usize <= y && y < (s.v1 * H as f32).round() as usize).unwrap()
}

#[test]
fn the_boxes_are_cut_from_the_meter_by_rows() {
	let segs = segs_of(W, H, &combat, true).expect("combat HUD");
	let top = at(&segs, 5);
	assert!((top.l * W as f32 - 152.0).abs() < 1.5 && (top.r * W as f32 - 144.0).abs() < 1.5, "{top:?}");
	// Where the meter's tip is (rows 18 .. 30) the left piece is the narrow lower box only.
	let low = at(&segs, 25);
	assert!((low.l * W as f32 - 62.0).abs() < 1.5 && low.l * (W as f32) < 120.0, "{low:?}");
	assert!(segs.last().unwrap().v1 * (H as f32) <= 32.0 && segs[0].v0 == 0.0);
	assert!(segs.windows(2).all(|p| p[0].v1 == p[1].v0), "contiguous");
}

/// The meter's bottom frame ends in short pieces left and right of the centre below its tip rows (st23/0188): they stay with the
/// meter, not with the boxes (they were the two thin lines beside the meter with Corners).
#[test]
fn the_meters_bottom_pieces_stay_in_the_middle() {
	let pic = |i: usize| combat(i) || rect(10, 90, 30, 33)(i) || rect(160, 200, 30, 33)(i) || rect(320, 360, 30, 33)(i);
	let segs = segs_of(W, H, &pic, true).expect("combat HUD with the meter's bottom pieces");
	let low = at(&segs, 31);
	assert!((low.l * W as f32 - 92.0).abs() < 1.5, "left piece = the box's tail only: {low:?}");
	assert!(low.r * (W as f32) < (W - 360) as f32, "right piece clear of the meter piece: {low:?}");
}

#[test]
fn pictures_that_would_tear_are_kept_in_place() {
	assert!(segs_of(W, H, &|i| combat(i) || rect(130, 400, 0, 20)(i), true).is_none(), "the meter runs into the boxes");
	assert!(segs_of(W, H, &|i| combat(i) || rect(10, 100, 30, 80)(i), true).is_none(), "a stack of boxes goes on below");
	assert!(segs_of(W, H, &|i| i / W < 20, true).is_none(), "a letterbox bar covers the outer columns");
	assert!(segs_of(32, 32, &|_| false, true).is_none(), "a tiny picture is not trusted");
	assert!(segs_of(W, H, &|_| false, true).is_none(), "no HUD, nothing to move");
	// [b62 M5] The middle element goes on below the boxes' last row down past the scanned rows: cutting it there would tear it.
	assert!(segs_of(W, H, &|i| combat(i) || rect(200, 300, 30, 120)(i), true).is_none(), "the middle element goes on below the top");
}

/// [b62 M5] The middle element ends a few rows below the boxes: those rows are cut with it (squeezed about the centre), so the
/// segments reach its last row and the boxes' pieces stay as they were.
#[test]
fn the_middle_element_below_the_boxes_is_cut_with_them() {
	let segs = segs_of(W, H, &|i| combat(i) || rect(200, 300, 30, 40)(i), true).expect("a meter that ends below the boxes");
	assert!((segs.last().unwrap().v1 * H as f32 - 40.0).abs() < 0.5, "{segs:?}");
	let below = at(&segs, 35);
	assert_eq!((below.l, below.r), (0.0, 0.0), "no box piece below the boxes");
	assert!((at(&segs, 25).l * W as f32 - 62.0).abs() < 1.5);
}

/// [b62 M3] Only the scanned top rows' outer columns must be clear: an effect at the picture's edge lower down keeps the cut.
#[test]
fn an_edge_texel_below_the_top_keeps_the_cut() {
	assert!(segs_of(W, H, &|i| combat(i) || rect(0, 3, 200, 210)(i) || rect(W - 3, W, 150, 151)(i), true).is_some());
	assert!(segs_of(W, H, &|i| combat(i) || rect(0, 3, 40, 41)(i), true).is_none(), "an edge texel in the top rows still drops it");
}

/// A sharp HUD picture `W` x `H`: background `bg`, the combat HUD's texels `hud`.
fn hd_pic(bg: [u8; 4], hud: [u8; 4]) -> Vec<[u8; 4]> {
	(0..W * H).map(|i| if combat(i) { hud } else { bg }).collect()
}

/// [b62 M3] A fade or the pause dimming covers the sharp HUD's background: the boxes are found against it, for the square HUD at
/// 100 % only.
#[test]
fn the_sharp_hud_is_cut_against_its_background() {
	let (clear, soft) = hd_segs(W, H, &hd_pic([0, 0, 0, 255], [200, 180, 40, 0]), false, true);
	assert_eq!(clear, segs_of(W, H, &combat, true));
	assert!(clear.is_some() && !soft);
	let faded = hd_pic([0, 0, 0, 128], [100, 90, 20, 0]);
	let (segs, soft) = hd_segs(W, H, &faded, true, true);
	assert_eq!(segs, segs_of(W, H, &combat, true), "the same cut as without the fade");
	assert!(soft);
	assert_eq!(hd_segs(W, H, &faded, false, true), (None, false), "Corners or a scale would carry the fade along");
	assert_eq!(hd_segs(W, H, &vec![[0, 0, 0, 128]; W * H], true, true).0, None, "a plain fade has nothing to cut");
	assert_eq!(hd_segs(W, H, &[], true, true), (None, false));
	// A texel that differs from the fade by a rounding step is still the fade.
	let mut near = vec![[0, 0, 0, 128]; W * H];
	near[3] = [2, 1, 0, 130];
	assert_eq!(hd_segs(W, H, &near, true, true).0, None);
}

#[test]
fn default_options_use_no_layout_on_the_4_3_picture() {
	assert!(quads(1440.0, 1080.0, 4.0 / 3.0, [0.0, 0.0, 1440.0, 1080.0], &PcOptions::default()).is_none());
	let ps2 = PcOptions::parse("hudshape=ps2\n");
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, [0.0, 0.0, 1920.0, 1080.0], &ps2).is_none());
}

/// [b61] The square HUD is on by default and narrows only a picture wider than 4:3; [b62] it acts only on the sharp HUD.
#[test]
fn the_square_hud_factor() {
	let d = PcOptions::default();
	let wide = 16.0 / 9.0;
	assert!(square(&d) && acts(&d, wide, true) && !acts(&d, wide, false) && !acts(&d, 4.0 / 3.0, true));
	assert!((square_x(&d, wide) - 0.75).abs() < 1e-6);
	assert_eq!(square_x(&d, 4.0 / 3.0), 1.0);
	assert_eq!(square_x(&PcOptions::parse("hudshape=ps2\n"), wide), 1.0);
	assert_eq!(square_x(&PcOptions::parse("hudshape= PS2 \n"), wide), 1.0);
	assert!(square(&PcOptions::parse("hudshape=square\n")));
	assert!(!acts(&PcOptions::parse("hudshape=ps2\n"), wide, true));
	assert!(acts(&PcOptions::parse("hudpos=corners\n"), 4.0 / 3.0, false) && acts(&PcOptions::parse("hudscale=125\n"), 4.0 / 3.0, false));
}

/// [b62 M1 / M2] A picture too small for the sharp HUD gets it at the least height that has it while the square HUD acts.
#[test]
fn the_square_hud_asks_for_the_sharp_hud() {
	let d = PcOptions::default();
	let least = least_hd_h(448);
	assert_eq!(least, 896);
	let wide = 16.0 / 9.0;
	assert_eq!(hd_height_for(&d, 720, 720, 448, wide, true), least, "1280 x 720, the Steam Deck");
	assert_eq!(hd_height_for(&d, 1080, 1080, 448, wide, true), 1080);
	assert_eq!(hd_height_for(&d, 720, 720, 448, wide, false), 720, "HUD Original");
	assert_eq!(hd_height_for(&d, 720, 720, 448, 4.0 / 3.0, true), 720, "the 4:3 picture");
	assert_eq!(hd_height_for(&PcOptions::parse("hudshape=ps2\n"), 720, 720, 448, wide, true), 720);
	// [b63 N1] Decided by the window: a render scale or an upscaler below 100 % on a large window keeps the engine's rule.
	assert_eq!(hd_height_for(&d, 540, 1080, 448, wide, true), 540, "1080p window at 50 %: not forced");
	assert_eq!(hd_height_for(&d, 360, 720, 448, wide, true), least, "a small window at 50 %: still forced");
	// [b63 m5] Other frame rows: the least height follows them.
	assert_eq!(least_hd_h(512), 1024);
	assert_eq!(hd_height_for(&d, 1000, 1000, 512, wide, true), 1024, "a 512-row frame needs 1024");
	assert_eq!(hd_height_for(&d, 900, 900, 448, wide, true), 900, "900 >= 896 for 448 rows");
	assert_eq!(hd_height_for(&d, 700, 700, 320, wide, true), 700, "a 320-row frame has it from 640");
}

/// [b62] `quads` against the newest picture's cut (all cases in one test: `INFO` is shared).
#[test]
fn quads_follow_the_cut_and_the_hud_kind() {
	let set = |segs: Option<Vec<Seg>>, hd: Option<(u32, u32)>, soft: bool| {
		*INFO.lock().unwrap() = Info { top: Band { segs, soft, ..Band::default() }, bot: Band::default(), ov: (512, 448), hd };
	};
	let segs = segs_of(W, H, &combat, true);
	let d = PcOptions::default();
	let full = [0.0, 0.0, 1920.0, 1080.0];
	set(segs.clone(), Some((1440, 1080)), false);
	let (ov, hd) = quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).expect("the square HUD on the sharp HUD");
	assert_eq!(ov.len(), 1);
	assert!(ov[0].tex == RETAIL_OV_TEX && ov[0].rect == full, "the effects stay as the game draws them");
	assert!(hd.iter().all(|q| q.tex == RETAIL_HD_TEX) && !hd.is_empty());
	// The letterboxed picture of a 16:10 window.
	let lb = [0.0, 40.0, 1280.0, 720.0];
	let (_, hd) = quads(1280.0, 800.0, 16.0 / 9.0, lb, &d).expect("the letterboxed picture");
	assert!(hd.iter().all(|q| q.rect[1] >= 40.0 - 1e-3 && q.rect[1] + q.rect[3] <= 760.0 + 1e-3), "inside the picture");
	// A cut found against a fade: the square HUD at 100 % only.
	set(segs.clone(), Some((1440, 1080)), true);
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).is_some());
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &PcOptions::parse("hudpos=corners\n")).is_none());
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &PcOptions::parse("hudscale=120\n")).is_none());
	// The Original HUD: never the square HUD, Corners still.
	set(segs.clone(), None, false);
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).is_none());
	let (ov, hd) = quads(1920.0, 1080.0, 16.0 / 9.0, full, &PcOptions::parse("hudpos=corners\n")).expect("Corners on the Original HUD");
	assert!(hd.is_empty() && ov.len() > 1 && ov.iter().all(|q| q.tex == RETAIL_OV_TEX));
	// No cut (or a forgotten one): the picture as the game draws it.
	set(segs.clone(), Some((1440, 1080)), false);
	forget();
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).is_none());
	// [b64] A bottom band alone (the arena's round counter): the sharp HUD's pieces sit at the picture's bottom-right corner.
	let round = segs_bot(W, H, &rect(400, 500, 260, 280), true);
	*INFO.lock().unwrap() = Info { top: Band::default(), bot: Band { segs: round, ..Band::default() }, ov: (512, 448), hd: Some((1440, 1080)) };
	let (_, hd) = quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).expect("the bottom band alone");
	// The box ends 8 rows above the bottom edge (of 288): its lowest piece ends there, at the right edge.
	let pieces: Vec<&Quad> = hd.iter().filter(|q| q.uv[2] == 1.0 && q.uv[0] > 0.5).collect();
	let piece = *pieces.iter().max_by(|a, b| (a.rect[1] + a.rect[3]).total_cmp(&(b.rect[1] + b.rect[3]))).expect("bottom-right piece");
	assert!((piece.uv[3] - (1.0 - 8.0 / H as f32)).abs() < 1e-6, "{:?}", piece.uv);
	assert!((piece.rect[0] + piece.rect[2] - 1920.0).abs() < 0.5 && (piece.rect[1] + piece.rect[3] - 1080.0 * (1.0 - 8.0 / H as f32)).abs() < 0.5, "{:?}", piece.rect);
	assert!((piece.rect[2] - 114.0 / W as f32 * 1920.0 * 0.75).abs() < 0.5, "3/4 as wide: {:?}", piece.rect);
	// [b64 M2] `note_still`: a kept (held) cut is dropped once it is more than HOLD_FIELDS fields older than the field it was found in;
	// a cut found in its own picture is not touched (the next read decides).
	let band = |held: bool, found: u64| Band { segs: segs.clone(), soft: false, found, held, ext: true, strict: false, deep: false };
	*INFO.lock().unwrap() = Info { top: band(true, 100), bot: band(false, 100), ov: (512, 448), hd: Some((1440, 1080)) };
	note_still(100 + HOLD_FIELDS);
	{
		let i = INFO.lock().unwrap();
		assert!(i.top.segs.is_some() && i.bot.segs.is_some(), "HOLD_FIELDS old: still kept");
	}
	note_still(101 + HOLD_FIELDS);
	{
		let i = INFO.lock().unwrap();
		assert!(i.top.segs.is_none() && !i.top.held, "held too long: dropped");
		assert!(i.bot.segs.is_some(), "found in its own picture: not a held cut");
	}
	*INFO.lock().unwrap() = Info { top: Band::default(), bot: band(true, 5), ov: (512, 448), hd: Some((1440, 1080)) };
	note_still(5 + HOLD_FIELDS);
	assert!(INFO.lock().unwrap().bot.segs.is_some(), "HOLD_FIELDS old: still kept");
	note_still(6 + HOLD_FIELDS);
	assert!(INFO.lock().unwrap().bot.segs.is_none(), "the bottom band is dropped the same way");
	// [b65 m2] A field before the found one (a restarted count: a quick load, a state start): the hold is over.
	*INFO.lock().unwrap() = Info { top: Band::default(), bot: band(true, 5), ov: (512, 448), hd: Some((1440, 1080)) };
	note_still(3);
	assert!(INFO.lock().unwrap().bot.segs.is_none(), "a field before the found one: dropped");
	assert!(quads(1920.0, 1080.0, 16.0 / 9.0, full, &d).is_none(), "nothing left to draw");
	forget();
}

/// [b63] The meter slides in after the pause with its top rows split at the centre (B62 FOUND, field 145 of `b63\h\fade_log`): the
/// halves touch the meter below, so they are the middle element, not a left and a right box piece drawn at the corners.
#[test]
fn the_meters_split_top_rows_stay_in_the_middle() {
	let meter = |i: usize| rect(170, 229, 0, 6)(i) || rect(284, 341, 0, 6)(i) || rect(170, 341, 6, 30)(i);
	let pic = |i: usize| meter(i) || rect(370, 500, 0, 30)(i);
	let segs = segs_of(W, H, &pic, true).expect("the slide-in HUD");
	for y in [0, 3, 5, 6, 20] {
		let s = at(&segs, y);
		assert!(s.l == 0.0 && (s.r * W as f32 - 144.0).abs() < 1.5, "row {y}: only the bolt box is a piece: {s:?}");
	}
	// A box's own run reaches its outer part: a box tail over the meter's tip stays a box (the combat HUD's cut is unchanged).
	let top = at(&segs_of(W, H, &combat, true).unwrap(), 5);
	assert!((top.l * W as f32 - 152.0).abs() < 1.5, "{top:?}");
}

/// [b63 N3] Without the square HUD (Corners on the Original HUD, `hudshape=ps2`) the middle is not squeezed: the cut ends at the boxes,
/// and a middle element that goes on below them neither moves the cut nor drops it.
#[test]
fn the_middle_is_cut_with_the_boxes_only_when_it_is_squeezed() {
	let pic = |i: usize| combat(i) || rect(200, 300, 30, 120)(i);
	let segs = segs_of(W, H, &pic, false).expect("not squeezed: the cut ends at the boxes");
	assert!((segs.last().unwrap().v1 * H as f32 - 30.0).abs() < 0.5, "{segs:?}");
	assert!(segs_of(W, H, &pic, true).is_none(), "squeezed: it would tear");
}

/// [b63 M5] A middle piece below a few clear rows (a digit line under the meter) is cut with the middle when it is squeezed.
#[test]
fn a_middle_piece_below_clear_rows_is_cut_with_the_middle() {
	let pic = |i: usize| combat(i) || rect(200, 300, 32, 36)(i);
	let segs = segs_of(W, H, &pic, true).expect("a digit line two rows under the meter");
	assert!((segs.last().unwrap().v1 * H as f32 - 36.0).abs() < 0.5, "{segs:?}");
	let s = at(&segs, 33);
	assert!(s.l * (W as f32) < 200.0 && (1.0 - s.r) * (W as f32) > 300.0, "the digit line is in the middle: {s:?}");
	// Further down than `sep_rows` it is its own element below the cut (drawn in place, whole).
	let far = |i: usize| combat(i) || rect(200, 300, 40, 44)(i);
	assert!((segs_of(W, H, &far, true).unwrap().last().unwrap().v1 * H as f32 - 30.0).abs() < 0.5);
}

/// [b63 M3] A picture without a cut of its own keeps the last one while it still fits; never one that a box crossed, never longer than
/// `HOLD_MAX` pictures.
#[test]
fn the_last_cut_is_kept_only_while_it_still_fits() {
	let old = segs_of(W, H, &combat, true).unwrap();
	// A sprite in the outer columns of the top rows (no cut of its own), below the cut: the old cut still fits.
	let edge = |i: usize| combat(i) || rect(0, 2, 40, 41)(i);
	assert!(segs_of(W, H, &edge, true).is_none());
	assert_eq!(hold(None, Some(&old), 0, true, W, H, &edge), Some(old.clone()));
	assert_eq!(hold(None, Some(&old), HOLD_FIELDS + 1, true, W, H, &edge), None, "[b64 M2] held long enough (fields)");
	assert_eq!(hold(None, Some(&old), 0, true, W, H, &|i| rect(160, 350, 0, 30)(i)), None, "[b64 M2] no boxes left: nothing kept");
	// A box that goes on below the cut, or crosses a piece's inner padding: refused.
	assert!(!fits(&old, W, H, &|i| combat(i) || rect(370, 500, 30, 60)(i), true));
	assert!(!fits(&old, W, H, &|i| combat(i) || rect(150, 153, 0, 5)(i), true));
	// The outer column a side without a piece is filled from.
	let field = vec![Seg { v0: 0.0, v1: 30.0 / H as f32, l: 0.0, r: 144.0 / W as f32 }];
	assert!(fits(&field, W, H, &|i| rect(160, 350, 0, 30)(i) || rect(370, 500, 0, 30)(i), true));
	assert!(!fits(&field, W, H, &|i| rect(160, 350, 0, 30)(i) || rect(370, 500, 0, 30)(i) || rect(20, 50, 10, 20)(i), true), "[b64 m1] a box part in the zone of a side without a piece");
	assert!(!fits(&field, W, H, &|i| rect(160, 350, 0, 30)(i) || rect(370, 500, 0, 30)(i) || rect(0, 1, 10, 11)(i), true));
	// A cut of its own wins and resets the count; no old cut, nothing kept.
	assert_eq!(hold(Some(old.clone()), None, 7, true, W, H, &combat), Some(old.clone()));
	assert_eq!(hold(None, None, 3, true, W, H, &edge), None);
}

/// [b63 M3] A fade that changes from top to bottom is cut as a uniform one; a vignette (changing along the row) is not.
#[test]
fn a_vertical_fade_is_cut_and_a_vignette_is_not() {
	let grad: Vec<[u8; 4]> = (0..W * H).map(|i| if combat(i) { [200, 180, 40, 0] } else { [0, 0, 0, (128 + i / W / 8) as u8] }).collect();
	let (segs, soft) = hd_segs(W, H, &grad, true, true);
	assert_eq!(segs, segs_of(W, H, &combat, true));
	assert!(soft);
	let vig: Vec<[u8; 4]> = (0..W * H).map(|i| if combat(i) { [200, 180, 40, 0] } else { [0, 0, 0, (100 + i % W / 8) as u8] }).collect();
	assert_eq!(hd_segs(W, H, &vig, true, true).0, None);
	// A covered row whose first texel is a box at the edge (not the layer): HUD all over, no cut.
	let mut boxed = hd_pic([0, 0, 0, 128], [100, 90, 20, 0]);
	boxed[10 * W] = [90, 90, 90, 100];
	assert_eq!(hd_segs(W, H, &boxed, true, true).0, None);
}

/// [b63 N5] The HUD shape row is live only on the sharp HUD the player really gets.
#[test]
fn the_shape_row_follows_the_effective_sharp_hud() {
	let d = PcOptions::default();
	assert!(shape_live(&d, true, true));
	assert!(!shape_live(&d, false, true), "the 4:3 picture");
	assert!(!shape_live(&d, true, false), "no sharp HUD arrives (no GPU capture)");
	assert!(!shape_live(&PcOptions::parse("hud=original\n"), true, true), "HUD Original");
}

/// [b64] A box at the picture's bottom-right corner (the Joba arena's "round" counter): the top band finds nothing, `segs_bot` cuts it
/// from the bottom edge (rows counted from the bottom: the box's rows 260 .. 280 of 288 are 8 .. 28), also on the sharp HUD.
#[test]
fn a_bottom_box_is_cut_from_the_bottom_edge() {
	let round = rect(400, 500, 260, 280);
	assert!(segs_of(W, H, &round, true).is_none(), "nothing in the top rows");
	let segs = segs_bot(W, H, &round, true).expect("the round counter");
	assert!(segs[0].v0 == 0.0 && segs.windows(2).all(|p| p[0].v1 == p[1].v0), "contiguous from the bottom edge: {segs:?}");
	assert!((segs.last().unwrap().v1 * H as f32 - 28.0).abs() < 0.5, "{segs:?}");
	let s = at(&segs, 15);
	assert!(s.l == 0.0 && (s.r * W as f32 - 114.0).abs() < 1.5, "{s:?}");
	assert_eq!((at(&segs, 3).l, at(&segs, 3).r), (0.0, 0.0), "the clear rows under the box have no piece");
	// A bottom-left box beside it: both pieces.
	let both = |i: usize| round(i) || rect(10, 100, 262, 280)(i);
	let s = at(&segs_bot(W, H, &both, true).expect("two bottom boxes"), 15);
	assert!((s.l * W as f32 - 102.0).abs() < 1.5 && (s.r * W as f32 - 114.0).abs() < 1.5, "{s:?}");
	// The sharp HUD (`HdTest` read through `Flip`): the same cut.
	let px: Vec<[u8; 4]> = (0..W * H).map(|i| if round(i) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	let t = hd_test(W, H, &px).expect("a picture");
	assert!(!t.soft_bot && !t.soft_top);
	assert_eq!(segs_bot(W, H, &t, true), Some(segs));
	// A box that reaches the bottom edge's outer columns (a letterbox bar at the bottom) keeps the picture in place.
	assert!(segs_bot(W, H, &|i| round(i) || rect(0, W, 284, 288)(i), true).is_none());
}

/// One try of the top band over the opaque `o` (`segs_band` on its runs).
fn band_try<F: Fn(usize) -> bool>(o: &F, scan_f: f32, max_f: f32, strict: bool) -> Option<Vec<Seg>> {
	let gap = gap_of(W);
	let runs: Vec<Vec<(usize, usize)>> = (0..rows_of(scan_f, H)).map(|y| runs_of(W, y, gap, o)).collect();
	let add = vec![None; runs.len()];
	match segs_band(W, H, &Scan { runs, add, msg: true }, true, max_f, strict) {
		Try::Cut(s) => Some(s),
		_ => None,
	}
}

/// [b64] The race HUD: a left box from 0.02 to 0.45 of the width down to 0.28 of the height and a right box from 0.52 to 0.97, nothing in
/// the middle. Too deep for the normal try; the deep try cuts it. With a middle element it is refused (it would be squeezed off its boxes).
fn race(i: usize) -> bool {
	rect(10, 231, 0, 81)(i) || rect(266, 497, 0, 60)(i)
}

#[test]
fn race_boxes_are_found_by_the_deep_try() {
	assert!(band_try(&race, SCAN, MAX_H, false).is_none(), "the normal try: the boxes go on below its rows");
	let segs = segs_of(W, H, &race, true).expect("the race HUD");
	assert!((segs.last().unwrap().v1 * H as f32 - 81.0).abs() < 0.5, "{segs:?}");
	let s = at(&segs, 10);
	assert!((s.l * W as f32 - 233.0).abs() < 1.5 && (s.r * W as f32 - 248.0).abs() < 1.5, "{s:?}");
	let s = at(&segs, 70);
	assert!((s.l * W as f32 - 233.0).abs() < 1.5 && s.r == 0.0, "below the right box only the left piece: {s:?}");
	assert_eq!(segs_of(W, H, &race, false), Some(segs), "the same cut without the square HUD");
	// A middle element (a lap counter in the top middle): refused, also without the square HUD.
	let mid = |i: usize| race(i) || rect(240, 260, 0, 10)(i);
	assert!(segs_of(W, H, &mid, true).is_none() && segs_of(W, H, &mid, false).is_none());
	// Boxes deeper than DEEP_MAX_H: refused.
	assert!(segs_of(W, H, &|i| rect(10, 231, 0, 100)(i) || rect(266, 497, 0, 60)(i), true).is_none());
	// The normal HUD is still cut by the normal try (the deep try never runs for it).
	assert_eq!(segs_of(W, H, &combat, true), band_try(&combat, SCAN, MAX_H, false));
}

/// [b64 M2] A kept cut needs its boxes: a texel inside one of its box pieces.
#[test]
fn a_kept_cut_needs_its_boxes() {
	let old = segs_of(W, H, &combat, true).unwrap();
	assert!(has_boxes(&old, W, H, &combat));
	assert!(!has_boxes(&old, W, H, &|_| false), "an empty picture");
	assert!(has_boxes(&old, W, H, &rect(20, 21, 5, 6)), "one texel in the left piece");
	assert!(has_boxes(&old, W, H, &rect(480, 481, 25, 26)), "one texel in the right piece");
	assert!(!has_boxes(&old, W, H, &rect(200, 300, 0, 30)), "the middle element alone");
	assert!(!has_boxes(&old, W, H, &rect(20, 21, 40, 41)), "below the cut");
	assert!(!has_boxes(&[], W, H, &combat), "no cut");
}

/// [b64 B1] Whether the HUD pass reaches the sharp HUD the square HUD needs (448-row frame: 896 rows), or would be forced to it.
#[test]
fn the_hud_pass_fits_the_sharp_hud() {
	assert!(!hd_fits(540, 1080, 448), "1080p window at render scale 50 %: not forced, no sharp HUD");
	assert!(hd_fits(1080, 1080, 448), "an upscaler: the HUD pass at the window's 1080");
	assert!(hd_fits(800, 800, 448), "1280 x 800 (the Steam Deck): forced");
	assert!(hd_fits(400, 800, 448), "the Steam Deck at render scale 50 %: forced by the window");
	assert!(hd_fits(896, 1440, 448) && !hd_fits(895, 1440, 448), "the least height itself");
	// It agrees with `hd_height_for` on the square HUD: the forced height reaches the least one exactly when it fits.
	let d = PcOptions::default();
	for (p, win) in [(540, 1080), (1080, 1080), (800, 800), (400, 800), (720, 1440)] {
		assert_eq!(hd_fits(p, win, 448), hd_height_for(&d, p, win, 448, 16.0 / 9.0, true) >= least_hd_h(448), "{p} {win}");
	}
}

/// [b64 m5] A run between the outer parts that touches both the middle element and a box in the row below (a box's top edge reaching
/// over the meter) stays a box piece: forcing it into the middle put the box below "under the middle" and dropped the whole cut.
#[test]
fn a_run_over_a_box_and_the_meter_is_not_forced_into_the_middle() {
	let pic = |i: usize| rect(70, 140, 0, 4)(i) || rect(10, 100, 4, 30)(i) || rect(120, 350, 4, 30)(i) || rect(370, 500, 0, 30)(i);
	let gap = ((RUN_GAP * W as f32) as usize).max(2);
	let runs: Vec<Vec<(usize, usize)>> = (0..40).map(|y| runs_of(W, y, gap, &pic)).collect();
	let rows = classify(W, &runs, gap, false, 0).expect("classified");
	assert!(rows[3].mid.is_empty() && rows[3].l == 142, "row 3: a left box piece");
	assert!(rows[4].mid == vec![(120, 349)] && rows[4].l == 102, "row 4: the box and the meter");
	let segs = segs_of(W, H, &pic, true).expect("the cut is kept");
	assert!((at(&segs, 1).l * W as f32 - 142.0).abs() < 1.5 && (at(&segs, 10).l * W as f32 - 102.0).abs() < 1.5, "{segs:?}");
	// A run that touches only the meter below is still forced (b63: the meter's split top rows).
	let split = |i: usize| rect(130, 200, 0, 4)(i) || rect(10, 100, 4, 30)(i) || rect(120, 350, 4, 30)(i) || rect(370, 500, 0, 30)(i);
	let runs: Vec<Vec<(usize, usize)>> = (0..40).map(|y| runs_of(W, y, gap, &split)).collect();
	assert!(classify(W, &runs, gap, false, 0).expect("classified")[3].mid == vec![(130, 199)]);
}

/// [b64 M1] The sharp HUD's row-based runs (bit masks per 64 texels) equal the per-texel test's, over a clear and a covered background,
/// widths that are no multiple of 64, runs across a 64-texel word and at both edges.
#[test]
fn the_sharp_hud_row_runs_match_the_texel_test() {
	for w in [64usize, 200, 301] {
		let rows = 12;
		let px: Vec<[u8; 4]> = (0..w * rows)
			.map(|i| {
				let (y, x) = (i / w, i % w);
				let hud = x > 0 && ((x * 7 + y * 13) % 11 < 3 || (60..70).contains(&x) || x + 1 == w && y % 3 == 0);
				match (y < 6, hud) {
					(true, true) => [200, 180, 40, (y * 40) as u8],
					(true, false) => [0, 0, 0, 255],
					(false, true) => [200, 180, 40, 0],
					(false, false) => [10, 10, 10, 128],
				}
			})
			.collect();
		let t = hd_test(w, rows, &px).expect("a picture");
		let old = |i: usize| t.at(w, i / w, i % w);
		for y in 0..rows {
			for gap in [2, 5] {
				assert_eq!(t.runs(w, y, gap), Opaque::runs(&old, w, y, gap), "w {w} row {y} gap {gap}");
			}
		}
	}
}

/// [b64 M1] Timing: `HdTest::runs` against the per-texel closure of build 63 (`bgs.get(i / w)`) over a 2560 x 1440 sharp HUD picture
/// (every row, and the rows `note_frame` scans: the top and the bottom `DEEP_SCAN`). Run with `--ignored --nocapture hud_runs_bench`.
#[test]
#[ignore]
fn hud_runs_bench() {
	let (w, rows) = (2560usize, 1440usize);
	let px: Vec<[u8; 4]> = (0..w * rows).map(|i| if combat((i / w * W / w) * W + i % w * W / w) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	let t = hd_test(w, rows, &px).expect("a picture");
	let gap = ((RUN_GAP * w as f32) as usize).max(2);
	let old = |i: usize| HdTest::hit(px[i], t.bgs.get(i / w).copied().flatten());
	for y in 0..rows {
		assert_eq!(t.runs(w, y, gap), Opaque::runs(&old, w, y, gap), "row {y}");
	}
	let scan = ((DEEP_SCAN * rows as f32) as usize + 1).min(rows);
	let band: Vec<usize> = (0..scan).chain(rows - scan..rows).collect();
	let reps = 20u32;
	let time = |ys: &[usize], f: &dyn Fn(usize) -> usize| {
		let t0 = std::time::Instant::now();
		let mut n = 0;
		for _ in 0..reps {
			for &y in ys {
				n += f(y);
			}
		}
		std::hint::black_box(n);
		t0.elapsed() / reps
	};
	let all: Vec<usize> = (0..rows).collect();
	let new_f = |y: usize| t.runs(w, y, gap).len();
	let old_f = |y: usize| Opaque::runs(&old, w, y, gap).len();
	println!("hud_runs_bench 2560x1440 every row: new {:?} old {:?}", time(&all, &new_f), time(&all, &old_f));
	println!("hud_runs_bench 2560x1440 scanned bands ({} rows): new {:?} old {:?}", band.len(), time(&band, &new_f), time(&band, &old_f));
}

/// [b65 F1] A sharp HUD picture `W` x `H` over a clear background: `cover` texels are HUD that covers ([200, 180, 40, 0]), `add` texels
/// are world art drawn additively (alpha 255, coloured: the space flights' ship, nebula and stars).
fn flight_pic(cover: &dyn Fn(usize) -> bool, add: &dyn Fn(usize) -> bool) -> Vec<[u8; 4]> {
	(0..W * H).map(|i| if cover(i) { [200, 180, 40, 0] } else if add(i) { [180, 120, 60, 255] } else { [0, 0, 0, 255] }).collect()
}

/// The flight's bottom boxes: "Enemy Ships" and "Wave" at the bottom left, the radar at the bottom right (shallow enough for the band).
fn flight_boxes(i: usize) -> bool {
	rect(10, 215, 250, 262)(i) || rect(10, 215, 266, 278)(i) || rect(400, 500, 250, 280)(i)
}

/// [b65 F1 / M2] Build 64's tour: in the space flight the bottom cut also took the ship and the nebula (drawn additively into the sharp HUD
/// picture, so the texel test saw clear picture) and squeezed them beside the boxes. A coloured texel is HUD now, and the bottom band
/// is strict: world art in its rows (above, beside or touching the boxes) drops the band; the boxes alone are still cut.
#[test]
fn world_art_in_the_bottom_band_keeps_the_picture_in_place() {
	let none = |_: usize| false;
	// The boxes alone: cut (both corners).
	let px = flight_pic(&flight_boxes, &none);
	let t = hd_test(W, H, &px).expect("a picture");
	let s = at(&segs_bot(W, H, &t, true).expect("the boxes alone"), 20);
	assert!((s.l * W as f32 - 217.0).abs() < 1.5 && (s.r * W as f32 - 114.0).abs() < 1.5, "{s:?}");
	// The ship (additive) above the boxes, touching their top rows: no cut, and the additive texels are HUD to the test.
	let ship = |i: usize| rect(80, 240, 215, 252)(i);
	let px = flight_pic(&flight_boxes, &ship);
	let t = hd_test(W, H, &px).expect("a picture");
	// [b66 N1] An additive texel is no covering texel: it is in the added mask, which only vetoes.
	assert!(!t.at(W, 230, 100) && !t.soft_bot, "an additive texel covers nothing");
	assert!(t.add_row(W, 230).is_some_and(|m| m[100 / 64] >> (100 % 64) & 1 == 1), "an additive texel is an added one");
	assert_eq!(segs_bot(W, H, &t, true), None, "the ship would be squeezed");
	// The nebula (additive) beside the boxes in their rows: no cut.
	let nebula = |i: usize| rect(240, 330, 245, 275)(i);
	assert_eq!(segs_bot(W, H, &hd_test(W, H, &flight_pic(&flight_boxes, &nebula)).unwrap(), true), None);
	// [b66] One star in the band's middle: a star moves with the HUD, the cut is the boxes' alone.
	let star = |i: usize| rect(300, 302, 240, 242)(i);
	let alone = segs_bot(W, H, &hd_test(W, H, &flight_pic(&flight_boxes, &none)).unwrap(), true);
	assert_eq!(segs_bot(W, H, &hd_test(W, H, &flight_pic(&flight_boxes, &star)).unwrap(), true), alone);
	// Art that covers (alpha) and overlaps the boxes' rows into the middle: no cut.
	let cover = |i: usize| flight_boxes(i) || rect(150, 300, 240, 252)(i);
	assert_eq!(segs_bot(W, H, &hd_test(W, H, &flight_pic(&cover, &none)).unwrap(), true), None);
	// A dark texel (below ADD_MIN) is still clear picture.
	let mut dim = flight_pic(&flight_boxes, &none);
	dim[245 * W + 300] = [10, 8, 12, 255];
	assert!(segs_bot(W, H, &hd_test(W, H, &dim).unwrap(), true).is_some());
}

/// [b65 M2] A subtitle or help line in the bottom band: its words are separate runs (RUN_GAP), which the lenient rule took for a left and
/// a right box piece and spread apart. Strict: words in the middle, or a line that starts in the outer zone and goes on, are no boxes.
#[test]
fn subtitle_words_are_no_boxes() {
	let words = |i: usize| rect(100, 140, 262, 270)(i) || rect(150, 200, 262, 270)(i) || rect(210, 250, 262, 270)(i) || rect(330, 400, 262, 270)(i);
	assert_eq!(segs_bot(W, H, &words, true), None, "a centred subtitle");
	let help = |i: usize| rect(20, 60, 262, 270)(i) || rect(70, 120, 262, 270)(i) || rect(130, 180, 262, 270)(i);
	assert_eq!(segs_bot(W, H, &help, true), None, "a help line from the left edge");
	let round = rect(400, 500, 260, 280);
	assert_eq!(segs_bot(W, H, &|i| round(i) || words(i), true), None, "the round box with a subtitle: PS2 width while it shows");
	// A lone word right of the centre that does not reach the outer zone is no right box either.
	assert_eq!(segs_bot(W, H, &rect(300, 420, 262, 270), true), None);
	// The Original HUD's overlay: fire low in the picture beside the round box (Corners / a scale would carry it to the corner).
	let fire = rect(80, 200, 235, 285);
	assert_eq!(segs_bot(W, H, &|i| round(i) || fire(i), false), None);
}

/// [b65 M2] The top band's deep try is strict too: a world mark (lock-on) or an effect below the normal try's rows is no box.
#[test]
fn the_deep_try_takes_only_boxes() {
	assert!(segs_of(W, H, &race, true).is_some());
	assert_eq!(segs_of(W, H, &|i| race(i) || rect(240, 252, 85, 95)(i), true), None, "a lock-on mark between the boxes");
	assert_eq!(segs_of(W, H, &|i| race(i) || rect(240, 252, 40, 50)(i), true), None, "a mark between the boxes' rows");
	// An effect off the edge that ends in the left half: a box to the lenient rule, the middle to the strict one.
	let fx = |i: usize| rect(70, 150, 20, 90)(i) || rect(266, 497, 0, 60)(i);
	assert_eq!(segs_of(W, H, &fx, true), None);
	// Nothing in the outer zone below the normal try's rows: the deep try does not run (`zone_hit`).
	assert!(!zone_hit(W, rows_of(MAX_H, H), rows_of(DEEP_MAX_H, H), &combat));
	assert!(zone_hit(W, rows_of(MAX_H, H), rows_of(DEEP_MAX_H, H), &race));
	// [b66 item 3] The bottom band has a deep try again: a bottom box as tall as the race's left box is cut, a deeper one is not.
	assert!(segs_bot(W, H, &rect(10, 231, 207, 288), true).is_some());
	assert_eq!(segs_bot(W, H, &rect(10, 231, 190, 288), true), None);
}

/// [b65 m1] The top band's soft flag per try: a covered texel at the left edge below the normal try's rows (0.20 .. 0.36 of the height)
/// makes only the deep try soft, so Corners / a scale keep the normal try's cut.
#[test]
fn the_soft_flag_is_per_try() {
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[80 * W] = [90, 90, 90, 100];
	let t = hd_test(W, H, &px).expect("a picture");
	assert!(!t.soft_top && t.soft_deep && !t.soft_bot);
	let (segs, soft) = hd_segs(W, H, &px, false, true);
	assert_eq!(segs, segs_of(W, H, &combat, true));
	assert!(segs.is_some() && !soft);
	// The race HUD over the same texel: the deep try is soft, refused without `soft_ok`.
	let mut rp: Vec<[u8; 4]> = (0..W * H).map(|i| if race(i) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	rp[100 * W] = [90, 90, 90, 100];
	assert_eq!(hd_segs(W, H, &rp, false, true), (None, false));
	// [b66 m6] A uniform covered row in the deep try's rows (a fade's band): the deep try is soft; without `soft_ok` no cut, with it the
	// race's cut, soft.
	let mut rq: Vec<[u8; 4]> = (0..W * H).map(|i| if race(i) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	rq[100 * W..101 * W].fill([90, 90, 90, 100]);
	assert_eq!(hd_segs(W, H, &rq, false, true), (None, false));
	let (segs, soft) = hd_segs(W, H, &rq, true, true);
	assert!(segs.is_some() && soft, "{segs:?}");
	assert_eq!(segs, segs_of(W, H, &race, true));
}

/// [b66 N1] Added texels alone make no box: a star field in the top rows is nothing to cut; a star beside a box moves with the HUD; a star
/// in a piece's stretched inner column moves the piece's inner edge out to clear columns.
#[test]
fn added_stars_make_no_boxes() {
	let none = |_: usize| false;
	let stars = |i: usize| (i / W) < 60 && ((i % W) * 7 + (i / W) * 13) % 97 == 0;
	assert_eq!(segs_of(W, H, &hd_test(W, H, &flight_pic(&none, &stars)).unwrap(), true), None);
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[10 * W + 154] = [180, 120, 60, 255];
	assert_eq!(segs_of(W, H, &hd_test(W, H, &px).unwrap(), true), segs_of(W, H, &combat, true));
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[5 * W + 151] = [180, 120, 60, 255];
	let segs = segs_of(W, H, &hd_test(W, H, &px).unwrap(), true).expect("a cut");
	assert!((at(&segs, 5).l * W as f32 - 154.0).abs() < 0.5, "{segs:?}");
}

/// [b66 m4] A box drawn as several runs per row (the race's "1st" tag beside its map box, joined by the box's top outline) is one box.
#[test]
fn a_box_of_several_runs_per_row_is_one_box() {
	let split = |i: usize| rect(10, 231, 0, 81)(i) || rect(266, 300, 0, 60)(i) || rect(310, 497, 0, 60)(i) || rect(266, 497, 0, 3)(i);
	let segs = segs_of(W, H, &split, true).expect("the race HUD with a split right box");
	assert_eq!(Some(segs), segs_of(W, H, &race, true));
}

/// [b66 item 3] The flights' bottom boxes with the radar 0.31 of the height tall and scattered stars: cut by the bottom band's deep try;
/// the ship (a big added patch) in the moved rows vetoes it.
#[test]
fn the_flights_radar_is_cut_by_the_bottom_deep_try() {
	let boxes = |i: usize| rect(10, 215, 250, 262)(i) || rect(10, 215, 266, 278)(i) || rect(400, 500, 200, 280)(i);
	let stars = |i: usize| (4..W - 4).contains(&(i % W)) && ((i % W) * 31 + (i / W) * 17) % 251 == 0;
	let segs = segs_bot(W, H, &hd_test(W, H, &flight_pic(&boxes, &stars)).unwrap(), true).expect("boxes, radar and stars");
	assert!((segs.last().unwrap().v1 * H as f32 - 88.0).abs() < 0.5, "{segs:?}");
	let ship = rect(80, 240, 215, 252);
	assert_eq!(segs_bot(W, H, &hd_test(W, H, &flight_pic(&boxes, &|i| stars(i) || ship(i))).unwrap(), true), None);
}

/// [b66 m3] A uniform added layer over the whole picture (a flash drawn additively) is cut against as a fade (soft); a lone star at a row's
/// first texel is no layer.
#[test]
fn a_uniform_added_layer_is_cut_as_a_fade() {
	let px = hd_pic([40, 40, 40, 255], [200, 180, 40, 0]);
	let (segs, soft) = hd_segs(W, H, &px, true, true);
	assert!(segs.is_some() && soft, "{segs:?}");
	assert_eq!(segs, segs_of(W, H, &combat, true));
	assert_eq!(hd_segs(W, H, &px, false, true), (None, false));
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[3 * W] = [180, 120, 60, 255];
	assert_eq!(hd_segs(W, H, &px, false, true), (segs_of(W, H, &combat, true), false));
}

/// [b66 m2] The Original HUD's overlay: fire (added light, alpha 0 and coloured) beside the round box is no box; squeezed with the middle
/// it would move, so the square HUD's cut is vetoed.
#[test]
fn the_original_huds_fire_is_no_box() {
	let round = rect(400, 500, 260, 280);
	let fire = rect(80, 200, 235, 285);
	let mut rgba = vec![0u8; W * H * 4];
	for i in 0..W * H {
		let p: [u8; 4] = if round(i) { [200, 180, 40, 255] } else if fire(i) { [255, 120, 20, 0] } else { [0; 4] };
		rgba[i * 4..i * 4 + 4].copy_from_slice(&p);
	}
	let ov = cut::OvTest { rgba: &rgba };
	assert!(segs_bot(W, H, &round, false).is_some());
	assert_eq!(segs_bot(W, H, &ov, false), segs_bot(W, H, &round, false));
	assert_eq!(segs_bot(W, H, &ov, true), None, "squeezed with the middle: the fire would move");
}

/// [b66 H2] `masks64` (SSE2 on a full chunk) equals the per-texel masks, around the thresholds (alpha 246 / 247, a channel 12 / 13).
#[test]
fn the_texel_masks_match_per_texel() {
	let vals = [0u8, 5, 12, 13, 14, 128, 200, 246, 247, 248, 255];
	let mut seed = 0x2545_f491u32;
	for _ in 0..400 {
		let chunk: Vec<[u8; 4]> = (0..64)
			.map(|_| {
				let mut p = [0u8; 4];
				for b in &mut p {
					seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
					*b = vals[(seed >> 24) as usize % vals.len()];
				}
				p
			})
			.collect();
		assert_eq!(cut::masks64(&chunk), cut::masks64_scalar(&chunk), "{chunk:?}");
		assert_eq!(cut::masks64(&chunk[..37]), cut::masks64_scalar(&chunk[..37]));
	}
}

/// [b66 H2] A held cut gets the added texels' veto (`fits`), and below 100 % scale a star in a piece's last row (stretched down) vetoes.
#[test]
fn added_texels_veto_held_and_scaled_cuts() {
	let old = segs_of(W, H, &combat, true).unwrap();
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	assert!(fits(&old, W, H, &hd_test(W, H, &px).unwrap(), true));
	px[5 * W + 151] = [180, 120, 60, 255];
	assert!(!fits(&old, W, H, &hd_test(W, H, &px).unwrap(), true), "a star in a piece's stretched inner column");
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[29 * W + 5] = [180, 120, 60, 255];
	let t = hd_test(W, H, &px).unwrap();
	// [b68 n3-67, changed on purpose] A star in a piece's LAST row (below the inner column's rows) no longer vetoes: hud_steps.rs does
	// not stretch that row any more (build 67: the last-row check under a HUD scale below 100 % is gone).
	assert_eq!(top_band(W, H, &t, true, true, true).segs, segs_of(W, H, &combat, true));
}

/// [b65 m3] A held band keeps the soft flag of the picture its cut was found in.
#[test]
fn a_held_band_keeps_its_soft_flag() {
	let segs = segs_of(W, H, &combat, true);
	let prev = Band { segs: segs.clone(), soft: true, found: 10, held: false, ext: true, strict: false, deep: false };
	let b = band_step(&prev, true, Found::default(), false, 20, true, W, H, &combat);
	assert!(b.held && b.soft && b.segs == segs);
	// [b65 m2] A field before the found one: nothing held.
	assert!(band_step(&prev, true, Found::default(), false, 5, true, W, H, &combat).segs.is_none());
}

/// [b65 M1] Timing of one new HUD picture's read (`hd_test` + the top band + the bottom band, as `note_frame`) at 2560 x 1440 with the
/// combat HUD, against build 64's runs (normal + deep try of both bands = 0.20 + 0.20 + 0.36 + 0.36 of the rows, each try its own runs).
/// Run with `--ignored --nocapture hud_note_bench`.
#[test]
#[ignore]
fn hud_note_bench() {
	let (w, rows) = (2560usize, 1440usize);
	let px: Vec<[u8; 4]> = (0..w * rows).map(|i| if combat((i / w * W / w) * W + i % w * W / w) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	let reps = 40u32;
	let t0 = std::time::Instant::now();
	let mut n = 0usize;
	for _ in 0..reps {
		let t = hd_test(w, rows, &px).expect("a picture");
		n += top_band(w, rows, &t, true, true, true).segs.map_or(0, |s| s.len());
		n += segs_bot(w, rows, &t, true).map_or(0, |s| s.len());
	}
	let new = t0.elapsed() / reps;
	assert!(n > 0, "the combat HUD is cut");
	let t = hd_test(w, rows, &px).expect("a picture");
	// [b66 H2] The parts: the texel test, the top band, the bottom band.
	let part = |f: &dyn Fn() -> usize| {
		let t0 = std::time::Instant::now();
		let mut n = 0;
		for _ in 0..reps {
			n += f();
		}
		std::hint::black_box(n);
		t0.elapsed() / reps
	};
	let a = part(&|| hd_test(w, rows, &px).map_or(0, |t| t.bgs.len()));
	let b = part(&|| top_band(w, rows, &t, true, true, true).segs.map_or(0, |s| s.len()));
	let c = part(&|| segs_bot(w, rows, &t, true).map_or(0, |s| s.len()));
	println!("hud_note_bench parts: hd_test {a:?} top {b:?} bottom {c:?}");
	let gap = gap_of(w);
	let old_rows: Vec<usize> = (0..rows_of(SCAN, rows)).chain(0..rows_of(SCAN, rows)).chain(0..rows_of(DEEP_SCAN, rows)).collect();
	let t0 = std::time::Instant::now();
	for _ in 0..reps {
		for &y in &old_rows {
			n += t.runs(w, y, gap).len();
		}
	}
	std::hint::black_box(n);
	println!("hud_note_bench 2560x1440 combat: b65 note {:?}; b64's runs alone (top 0.20 + bottom 0.20 + 0.36) {:?}", new, t0.elapsed() / reps);
}

/// [b67 item 2] The Giant Clank fight (0376): tall top boxes down to 0.24 of the height with a centred message ("Health Acquired") just
/// below them, its top rows beside the boxes' last rows. The deep try keeps the message as the middle element (squeezed with the middle,
/// cut down to its last row) instead of refusing; without the squeeze the cut ends at the boxes and the message stays in place. A message
/// off the centre, or one in the bottom band, is still refused.
fn clank(i: usize) -> bool {
	rect(10, 215, 0, 40)(i) || rect(10, 110, 40, 70)(i) || rect(297, 502, 0, 40)(i) || rect(402, 502, 40, 70)(i)
}

#[test]
fn the_giant_clank_boxes_are_cut_with_the_message_on() {
	let msg = rect(170, 342, 66, 90);
	let pic = |i: usize| clank(i) || msg(i);
	let segs = segs_of(W, H, &pic, true).expect("the boxes with the message");
	assert!((segs.last().unwrap().v1 * H as f32 - 90.0).abs() < 0.5, "{segs:?}");
	let low = at(&segs, 68);
	assert!((low.l * W as f32 - 112.0).abs() < 0.5 && (low.r * W as f32 - 112.0).abs() < 0.5, "{low:?}");
	assert_eq!(at(&segs, 80).l, 0.0, "the message's own rows: no piece");
	// Corners / a scale (no squeeze): the cut ends with the boxes.
	let segs = segs_of(W, H, &pic, false).expect("no squeeze");
	assert!((segs.last().unwrap().v1 * H as f32 - 70.0).abs() < 0.5, "{segs:?}");
	assert_eq!(Some(segs), segs_of(W, H, &clank, false));
	// Off the centre, too narrow, or a mark between the boxes: refused as before.
	assert_eq!(segs_of(W, H, &|i| clank(i) || rect(140, 312, 66, 90)(i), true), None);
	assert_eq!(segs_of(W, H, &|i| clank(i) || rect(236, 276, 66, 90)(i), true), None);
	assert_eq!(segs_of(W, H, &|i| clank(i) || msg(i) || rect(240, 252, 20, 30)(i), true), None);
	// The same in the bottom band: no message rule there (a subtitle line).
	let flip = |i: usize| pic((H - 1 - i / W) * W + i % W);
	assert!(segs_bot(W, H, &|i| clank((H - 1 - i / W) * W + i % W), true).is_some());
	assert_eq!(segs_bot(W, H, &flip, true), None);
}

/// [b67 item 3] The Hrugis flight (0461): its "Berserk Repair Drones: 29" box ends at 0.51 of the width, so the bottom band was refused
/// in every field (a strict box had to stay in its half). A box may reach 0.56 of the width now; one that goes on further is not a box.
#[test]
fn a_bottom_box_a_little_past_the_centre_is_a_box() {
	let radar = rect(400, 500, 200, 280);
	let drones = rect(10, 262, 262, 280);
	let segs = segs_bot(W, H, &hd_test(W, H, &flight_pic(&|i| drones(i) || radar(i), &|_| false)).unwrap(), true).expect("the drones box and the radar");
	let s = at(&segs, 15);
	assert!((s.l * W as f32 - 264.0).abs() < 0.5 && (s.r * W as f32 - 114.0).abs() < 0.5, "{s:?}");
	assert_eq!(segs_bot(W, H, &|i| rect(10, 300, 262, 280)(i) || radar(i), true), None, "a line that goes on past 0.56 of the width");
	// The ship (a big added patch) in the moved rows still vetoes.
	let ship = rect(150, 250, 220, 240);
	assert_eq!(segs_bot(W, H, &hd_test(W, H, &flight_pic(&|i| drones(i) || radar(i), &ship)).unwrap(), true), None);
}

/// [b67 m1-66] Under a uniform added layer a star is added art, not a covering element (it made a stars-only cut), and a big added patch
/// still vetoes the cut.
#[test]
fn an_added_layer_keeps_the_veto() {
	let mut px = vec![[40u8, 40, 40, 255]; W * H];
	for y in 10..13 {
		px[y * W + 20..y * W + 23].fill([200, 200, 200, 255]);
	}
	assert_eq!(hd_segs(W, H, &px, true, true), (None, false));
	let t = hd_test(W, H, &px).unwrap();
	assert!(!t.at(W, 11, 21) && t.add_row(W, 11).is_some_and(|m| m[0] >> 21 & 1 == 1));
	let mut px = hd_pic([40, 40, 40, 255], [200, 180, 40, 0]);
	assert!(hd_segs(W, H, &px, true, true).0.is_some());
	for y in 20..28 {
		px[y * W + 62..y * W + 110].fill([220, 200, 180, 255]);
	}
	assert_eq!(hd_segs(W, H, &px, true, true).0, None, "the ship beside the boxes under the layer");
}

/// [b67 m2-66] A strict band's kept cut is not held when nothing is in the outer zone any more (the boxes hid; a subtitle word inside a
/// piece's columns used to keep it for up to `HOLD_FIELDS`).
#[test]
fn a_strict_cut_is_not_held_without_its_boxes() {
	let round = rect(400, 500, 260, 280);
	let segs = segs_bot(W, H, &round, true);
	assert!(segs.is_some());
	let prev = Band { segs, soft: false, found: 10, held: false, ext: true, strict: true, deep: false };
	let word = rect(420, 440, 265, 272);
	let f = bot_band(W, H, &word, true, true, true);
	assert!(f.segs.is_none() && f.refused[1]);
	assert!(band_step(&prev, true, f, false, 20, true, W, H, &Flip { o: &word, h: H }).segs.is_none());
	// The boxes still there with the word: found (not held).
	let both = |i: usize| round(i) || word(i);
	assert!(bot_band(W, H, &both, true, true, true).segs.is_some());
}

/// [b67 n1] A held DEEP top cut takes the deep try's soft flag (a covered texel below the normal try's rows), not the normal try's.
#[test]
fn a_held_deep_cut_takes_the_deep_soft_flag() {
	let segs = segs_of(W, H, &race, true);
	let prev = Info { top: Band { segs: segs.clone(), soft: false, found: 10, held: false, ext: true, strict: true, deep: true }, bot: NO_BAND, ov: (0, 0), hd: None };
	let mut px: Vec<[u8; 4]> = (0..W * H).map(|i| if race(i) { [200, 180, 40, 0] } else { [0, 0, 0, 255] }).collect();
	px[100 * W..101 * W].fill([90, 90, 90, 100]);
	let t = hd_test(W, H, &px).unwrap();
	assert!(!t.soft_top && t.soft_deep);
	let (top, _) = hd_bands(&prev, true, &t, W, H, false, true, 20);
	assert!(top.held && top.soft && top.segs == segs, "{:?}", top.segs);
}

/// [b68 n3-67, changed on purpose: was `a_held_cut_checks_its_last_row_only_when_scaled`] A held cut has no last-row check any more (at
/// any scale): a star in a piece's last row keeps it; a star in a piece's inner column still drops it.
#[test]
fn a_held_cut_has_no_last_row_check() {
	let old = segs_of(W, H, &combat, true).unwrap();
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[29 * W + 5] = [180, 120, 60, 255];
	assert!(fits(&old, W, H, &hd_test(W, H, &px).unwrap(), true));
	px[5 * W + 151] = [180, 120, 60, 255];
	assert!(!fits(&old, W, H, &hd_test(W, H, &px).unwrap(), true));
}

/// [b67 n3] Two specks of one colour at both ends of a row (a star field) are no uniform added layer: the row stays clear.
#[test]
fn specks_at_both_row_ends_are_no_layer() {
	let mut px = hd_pic([0, 0, 0, 255], [200, 180, 40, 0]);
	px[10 * W..10 * W + 2].fill([150, 150, 150, 255]);
	px[11 * W - 2..11 * W].fill([150, 150, 150, 255]);
	let t = hd_test(W, H, &px).unwrap();
	assert!(!t.soft_top && t.bgs[10] == Some(CLEAR_BG));
	assert_eq!(hd_segs(W, H, &px, false, true).0, segs_of(W, H, &combat, true));
}

/// [b68 m1-67] The on-foot weapon meter (centred, wide, from the top) is no centred message: beside boxes that reach the deep rows,
/// with a help box hanging from it below the normal try's rows (the normal try says Nothing), the strict deep try refuses as in build
/// 66 (PS2 width; build 67 cut and squeezed it); so does the pause slide-in (the meter a little lower). A centred box below the normal
/// rows is a message only from those rows on, and only beside TALL boxes. The Giant Clank's message is still taken.
#[test]
fn an_on_foot_centred_element_makes_no_deep_cut() {
	let tall = |i: usize| rect(10, 150, 0, 55)(i) || rect(370, 500, 0, 55)(i);
	let foot = |i: usize| tall(i) || rect(170, 342, 2, 20)(i) || rect(200, 312, 20, 70)(i);
	assert!(band_try(&foot, SCAN, MAX_H, false).is_none(), "the normal try: the boxes go on below its rows");
	assert_eq!(segs_of(W, H, &foot, true), None);
	let slide = |i: usize| tall(i) || rect(170, 342, 30, 60)(i);
	assert_eq!(segs_of(W, H, &slide, true), None);
	// The same boxes with a centred box that starts below the normal rows: a message (cut and squeezed with the middle).
	let msg = |i: usize| tall(i) || rect(170, 342, 50, 70)(i);
	assert!(segs_of(W, H, &msg, true).is_some());
	let gap = gap_of(W);
	let runs: Vec<Vec<(usize, usize)>> = (0..rows_of(DEEP_SCAN, H)).map(|y| runs_of(W, y, gap, &msg)).collect();
	assert!(cut::box_flags(W, &runs, gap, rows_of(MAX_H, H))[60].iter().any(|f| f & MSG != 0));
	assert!(cut::box_flags(W, &runs, gap, rows_of(MAX_H, H) + 3)[60].iter().all(|f| f & MSG == 0), "it starts above msg_from");
	assert!(cut::box_flags(W, &runs, gap, usize::MAX)[60].iter().all(|f| f & MSG == 0));
	// Beside short boxes (they end in the normal rows) the strict try refuses it.
	let short = |i: usize| rect(10, 150, 0, 40)(i) || rect(370, 500, 0, 40)(i) || rect(170, 342, 50, 70)(i);
	assert!(band_try(&short, DEEP_SCAN, DEEP_MAX_H, true).is_none());
	assert!(band_try(&msg, DEEP_SCAN, DEEP_MAX_H, true).is_some());
	// The Giant Clank: still cut.
	assert!(segs_of(W, H, &|i| clank(i) || rect(170, 342, 66, 90)(i), true).is_some());
}

/// [b68 m2-67] Per picture the widest left piece + the widest right piece fit the width, else no cut (hud_steps.rs would shrink the whole
/// HUD): a left box to 0.55 of the width and a right box from 0.45 in other rows of one band are refused; the flights' drones box (to
/// 0.51) with the radar is not hit; two bands that each fit but not together = no cut in either.
#[test]
fn the_widest_pieces_fit_the_width() {
	let wide = |i: usize| rect(10, 280, 262, 272)(i) || rect(232, 500, 274, 284)(i);
	assert!(wide(275 * W + 240) && wide(265 * W + 270));
	assert_eq!(segs_bot(W, H, &wide, true), None);
	let radar = rect(400, 500, 200, 280);
	let drones = rect(10, 262, 262, 280);
	assert!(segs_bot(W, H, &|i| drones(i) || radar(i), true).is_some());
	assert!(pieces_fit([(0.5, 0.5)].into_iter()) && !pieces_fit([(0.6, 0.0), (0.0, 0.41)].into_iter()));
	let band = |l: f32, r: f32| Band { segs: Some(vec![Seg { v0: 0.0, v1: 0.1, l, r }]), ..Band::default() };
	let (t, b) = fit_bands(band(0.5, 0.2), band(0.1, 0.45));
	assert!(t.segs.is_some() && b.segs.is_some());
	let (t, b) = fit_bands(band(0.55, 0.2), band(0.1, 0.5));
	assert!(t.segs.is_none() && b.segs.is_none());
	let (t, b) = fit_bands(band(0.55, 0.2), Band::default());
	assert!(t.segs.is_some() && b.segs.is_none());
}

/// [b68 n2-67] A held cut takes the soft flag of the try that found it (`Band.deep`): a held bottom cut of the NORMAL (strict) bottom
/// try takes the normal try's flag, not the deep one's.
#[test]
fn a_held_normal_bottom_cut_takes_the_normal_soft_flag() {
	let round = rect(400, 500, 260, 280);
	let f = bot_band(W, H, &round, true, true, true);
	assert!(f.segs.is_some() && f.strict && !f.deep);
	let held = Band { segs: f.segs.clone(), soft: false, found: 10, held: false, ext: true, strict: true, deep: false };
	assert!(!soft_of(&Found::default(), &held, false, true), "held normal cut: the normal flag");
	assert!(soft_of(&Found::default(), &Band { deep: true, ..held.clone() }, false, true), "held deep cut: the deep flag");
	assert!(soft_of(&Found { deep: true, ..f }, &held, false, true), "found: the finding try's flag");
}

/// [b68 n5-67] The masks into the caller's buffer match the per-texel test, also for pictures wider than the stack buffer, and a clear row
/// has no added mask.
#[test]
fn the_row_masks_need_no_added_mask_on_a_clear_row() {
	for w in [512usize, 4100] {
		let mut px = vec![[0u8, 0, 0, 255]; w * 2];
		px[w + 3] = [200, 200, 200, 255];
		px[w - 2] = [10, 10, 10, 0];
		let t = hd_test(w, 2, &px).unwrap();
		assert_eq!(t.add_row(w, 0), None);
		assert!(t.add_row(w, 1).is_some_and(|m| m.len() == w.div_ceil(64) && m[0] == 1 << 3));
		assert_eq!(t.runs(w, 0, 1), vec![(w - 2, w - 2)]);
		assert!(t.runs(w, 1, 1).is_empty());
	}
}
