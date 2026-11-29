//! [PC] HUD position (4:3 / Corners), HUD scale (75..150 %) and HUD shape (Square / PS2) of R&C2 (parity row 27; pc_options keys
//! `hudpos=corners`, `hudscale=N`, `hudshape=ps2`, rows in rac2/modern_rows_hud.rs). The HUD is cut by ELEMENT: the nanotech box (top left)
//! and the bolt / weapon box (top right) are the corner boxes, the weapon-level meter in the middle is not; the boxes are drawn anchored to
//! the window's corners at the chosen scale and the meter stays centred where the game draws it (hud_steps.rs does the drawing; the
//! weapon-level meter's frame has a pointed tip under the boxes' tails, so the boxes are stepped pieces, not rectangles). R&C2's picture is
//! the game's own shape (16:9 with its widescreen row, 4:3 without). There is no HUD guard as R&C1's (retail::HudGuard): the frame's own
//! pixels are measured instead (`note_frame`, `segs_of`): per row of the HUD's top part the occupied column runs are found; runs in the
//! outer parts of the picture are the boxes, the rest is the middle. A picture whose boxes touch the middle element, go on far below the
//! top, whose middle element goes on far below the top, or whose outer columns are covered in the top part (a space-flight HUD, a
//! letterbox, a menu box that reaches into a corner) keeps the picture where the game puts it, so nothing is cut in two. Only over the
//! native world (host/frame.rs).
//! [b61] Square HUD (default, `square`): with the game's widescreen row the boxes are drawn 3/4 as wide (hud_steps.rs `sx`), the boxes
//! about their corners and the middle of the box rows about the picture's centre, so they keep their 4:3 shape. Everything below the box
//! rows stays where and as wide as the game draws it; something else the game draws inside the box rows (a marker it places on the world
//! that passes through the top part of the picture) is squeezed with them while it is there (review m1 of build 61).
//! [b62] The square HUD acts only on the sharp HUD (`acts`): the Original HUD's overlay also holds the world's effects (fire, glows),
//! which must not be squeezed (review M2 of build 61); a picture too small for the sharp HUD gets it at the least height that has it
//! (`hd_height`: the 1280 x 720 picture, the Steam Deck's 1280 x 800 window). Over a uniform layer (a fade, the pause dimming: the
//! sharp HUD's first pixel) the boxes are found against that layer (`hd_segs`), and at 100 % the cut covers the picture exactly once, so
//! a fade no longer flips the boxes' width (review M3). `note_frame` runs only while the layout acts (host/ov_hold.rs `note_due`, M4).
//! [b63] Runs that touch the middle element in the row below are the middle element too (`classify`: the meter's split top rows in the
//! slide-in after the pause were drawn at the corners); a picture without a cut of its own keeps the last one while it still fits it
//! (`hold`, `fits`: no single-frame width flips, review M3); the middle is cut whole only when it is squeezed (`cut_end`, N3 / M5); the
//! sharp HUD is forced by the window's height, not the render size (`hd_height`, N1); the HUD shape row greys with the sharp HUD the
//! player really gets (`shape_live`, N5).
//! [b65] A cut never moves anything that is not a HUD box (F1 of build 64's tour: in the space flights the bottom cut squeezed the ship
//! and the nebula beside "Enemy Ships / Wave"). The flights draw world art into the sharp HUD picture ADDITIVELY (alpha 255 = all of the
//! picture below shows, colour added), which the texel test took for clear picture (`HdTest::hit` now counts a coloured texel). The
//! bottom band and the top band's deep try are STRICT (`row_info`): a box is a row's first run from the outer 12 % (left) or its last run
//! into it (right), and any other run in the scanned rows (a subtitle's words, a lock-on mark, a world effect, a star) drops the band:
//! when unsure, the PS2 width. Each band's runs are found once and shared by its tries; the bottom band and the deep try first look for
//! anything in the outer zones (`Opaque::any`), so normal play reads about the top 0.20 of the picture only (review M1 of build 64).
use crate::hud_steps::{quads_tb, Seg};
use rac_engine::gsfull::ovl_pipe::Frame;
use rac_engine::overlay::Quad;
use rac_engine::pcopts::PcOptions;
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

pub const KEY_POS: &str = "hudpos";
pub const KEY_SCALE: &str = "hudscale";
/// [b61] HUD shape (row "HUD shape", modern_rows_hud.rs `HUDSHAPE`, since b62): the square HUD is the default; `hudshape=ps2` keeps the
/// boxes as wide as a PS2 on a 16:9 TV shows them.
pub const KEY_SHAPE: &str = "hudshape";

/// [b61] Square HUD (the default; `hudshape=ps2` = off). The user, 2026-11-27, on a player's "the HUD look stretched horizontally" at 16:9:
/// "Make it square".
pub fn square(o: &PcOptions) -> bool {
	!o.extra_get(KEY_SHAPE).is_some_and(|v| v.trim().eq_ignore_ascii_case("ps2"))
}

/// [b61] The width factor of the square HUD for a picture of shape `aspect`: the game draws its 2D at 4:3 sizes, so a wider picture (the
/// game's widescreen row, 16:9) shows it `aspect / (4/3)` too wide. 1 for the 4:3 picture or with `hudshape=ps2`.
pub fn square_x(o: &PcOptions, aspect: f32) -> f32 {
	if square(o) && aspect > 4.0 / 3.0 * 1.01 {
		(4.0 / 3.0 / aspect).clamp(0.25, 1.0)
	} else {
		1.0
	}
}

/// HUD position Corners (`hudpos=corners`; 4:3 = no key).
pub fn corners(o: &PcOptions) -> bool {
	o.extra_get(KEY_POS).is_some_and(|v| v.trim().eq_ignore_ascii_case("corners"))
}

/// The scale in percent: 75 .. 150 in steps of 5, 100 without a key.
pub fn scale_pct(o: &PcOptions) -> u32 {
	let v: u32 = o.extra_get(KEY_SCALE).and_then(|v| v.trim().parse().ok()).unwrap_or(100);
	(v.clamp(75, 150) + 2) / 5 * 5
}

/// [b62] The picture is wider than 4:3 (`hd_height` notes it every redraw): the HUD shape row has an effect only then.
static WIDE: AtomicBool = AtomicBool::new(true);
/// [b63 N5] The sharp HUD really arrives: false after `HD_MISS_MAX` live overlay pictures in a row that should have had it and did not
/// (no GPU capture); true again with the first one that has it (`note_capture`).
static HD_LIVE: AtomicBool = AtomicBool::new(true);
static HD_MISS: AtomicU32 = AtomicU32::new(0);
const HD_MISS_MAX: u32 = 30;
/// [b63 N5] The last redraw asked the engine for the sharp HUD at a height that has it (`hd_height`).
static HD_EXPECT: AtomicBool = AtomicBool::new(false);
/// [b64 B1] The HUD pass (`hd_height`) reaches the least height that has the sharp HUD, forced or not, for the square HUD: false = the
/// sharp HUD is off there (an upscaler-less render scale on a large window), so the HUD shape row has no effect and is greyed.
static HD_FITS: AtomicBool = AtomicBool::new(true);
/// [b63 N1] Rows of the game's frame (the sharp HUD's GS rows; 448 in R&C2's play, engine gsfull/ovl_pipe.rs), from the newest picture
/// with the sharp HUD (`note_capture`).
static ROWS: AtomicU32 = AtomicU32::new(448);

/// [b63 N5] `RAC_HUD=original` (rac2/options.rs `hud_sharp`): the Original HUD whatever the row says.
fn env_original() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var("RAC_HUD").is_ok_and(|v| v.eq_ignore_ascii_case("original")))
}

/// [b63 N5] Whether the HUD shape row has an effect with options `o` (`wide`: the picture is wider than 4:3, `live`: the sharp HUD
/// arrives): only on the sharp HUD the player really gets (the HUD row Sharp, no `RAC_HUD=original`, a GPU capture that draws it).
fn shape_live(o: &PcOptions, wide: bool, live: bool) -> bool {
	o.hud_sharp() && !env_original() && live && wide
}

/// The row value `id` has in `o` (None = not one of these rows).
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	match id {
		KEY_POS => Some(corners(o) as i32),
		KEY_SCALE => Some(scale_pct(o) as i32),
		KEY_SHAPE => {
			// [b62] Greyed out (keeps its value) while it has no effect: the Original HUD or the 4:3 picture. [b63 N5] The effective sharp HUD.
			// [b64 B1] Also while the HUD pass is below the least height that has the sharp HUD (`HD_FITS`).
			let live = HD_LIVE.load(Ordering::Relaxed) && HD_FITS.load(Ordering::Relaxed);
			rac_engine::ui::live::set_dim(KEY_SHAPE, !shape_live(o, WIDE.load(Ordering::Relaxed), live));
			Some(!square(o) as i32)
		}
		_ => None,
	}
}

/// [b63 N2] What of the options and the picture shape changes `note_frame`'s result (host/ov_hold.rs `note_due` keys on it, so an
/// option changed while the picture stands still, e.g. Corners off in the pause, reads the picture again).
pub fn note_key() -> u32 {
	let o = crate::options::get();
	corners(&o) as u32 | scale_pct(&o) << 1 | (square(&o) as u32) << 9 | (WIDE.load(Ordering::Relaxed) as u32) << 10
}

/// [b63 N1 / N5] Window thread, every new GS picture (host/frame.rs `take_picture`): its rows, and whether the sharp HUD asked for
/// arrived (`HD_LIVE`).
pub fn note_capture(f: &Frame) {
	// [b64 m3] The rows of every overlay picture (the engine decides with every frame's rows, gscap/hd.rs `HD_SEEN`), not only of those
	// with the sharp HUD: a 512-row frame on a small window then asks for 1024, not 896.
	if f.overlay && f.w == 512 && (64..=512).contains(&f.h) {
		ROWS.store(f.h, Ordering::Relaxed);
	}
	if f.hd.is_some() {
		if (64..=512).contains(&f.h) {
			ROWS.store(f.h, Ordering::Relaxed);
		}
		HD_MISS.store(0, Ordering::Relaxed);
		HD_LIVE.store(true, Ordering::Relaxed);
	} else if f.overlay && !f.frozen && HD_EXPECT.load(Ordering::Relaxed) {
		let n = HD_MISS.load(Ordering::Relaxed) + 1;
		HD_MISS.store(n, Ordering::Relaxed);
		if n >= HD_MISS_MAX {
			HD_LIVE.store(false, Ordering::Relaxed);
		}
	}
}

/// Writes row `id` = `v` into `o` (the defaults write no key); false = not one of these rows.
pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	match id {
		KEY_POS => o.extra_set(KEY_POS, (v != 0).then(|| "corners".to_string())),
		KEY_SCALE => {
			let p = (v.clamp(75, 150) + 2) / 5 * 5;
			o.extra_set(KEY_SCALE, (p != 100).then(|| p.to_string()));
		}
		KEY_SHAPE => o.extra_set(KEY_SHAPE, (v != 0).then(|| "ps2".to_string())),
		_ => return false,
	}
	true
}

/// What the newest picture says: its box segments (None = keep the picture in place) and the sizes of the two textures.
/// [b64] The top band (`top`) and the bottom band (`bot`, its segments counted from the picture's bottom edge).
#[derive(Clone, Default)]
struct Info {
	top: Band,
	bot: Band,
	ov: (u32, u32),
	hd: Option<(u32, u32)>,
}

/// [b64] One band's cut.
#[derive(Clone, Default)]
struct Band {
	segs: Option<Vec<Seg>>,
	/// [b62] The segments were found against a uniform layer (a fade, the pause dimming): they serve the square HUD at 100 % only (a moved
	/// or scaled box would carry the layer with it).
	soft: bool,
	/// [b64 M2] The field the cut was found in, whether it is a kept one (`hold`), whether it was extended (`cut_end`, m2).
	found: u64,
	held: bool,
	ext: bool,
	/// [b66 m1] A strict try found it (the bottom band, the top band's deep try).
	strict: bool,
	/// [b68 n2-67] The deep try found it (a held cut takes that try's soft flag: the bottom band's normal try is strict too).
	deep: bool,
}

const NO_BAND: Band = Band { segs: None, soft: false, found: 0, held: false, ext: false, strict: false, deep: false };
static INFO: Mutex<Info> = Mutex::new(Info { top: NO_BAND, bot: NO_BAND, ov: (0, 0), hd: None });

/// Pixels of padding between a box and its cell's inner edge, and the width of the picture's outer columns that must be clear.
const BAND: usize = 2;
/// Columns closer than this (fraction of the picture's width) belong to one HUD element.
const RUN_GAP: f32 = 0.008;
/// The boxes' rows are looked for in this much of the picture's height; a box that goes on to the lower part of it is no corner box.
const SCAN: f32 = 0.20;
/// The lowest the boxes may end (fraction of the picture's height).
const MAX_H: f32 = 0.17;
/// A segment is at most this tall (fraction of the picture's height): the steps stay fine.
const SEG_H: f32 = 0.03;
/// [b62] A sharp HUD texel over a covered background (a fade) is HUD when a channel differs from the background by more than this.
const SOFT_DIFF: u8 = 3;
/// [b65 F1] A sharp HUD texel over a clear background is HUD when it covers the picture (alpha below 247) or ADDS colour above this
/// (premultiplied: a covering texel's colour is at most its coverage, so a texel that shows all of the picture below and is coloured is
/// added light: the space flights' ship, nebula and stars are drawn so).
const ADD_MIN: u8 = 12;
/// [b65 M2] The outer zone (fraction of the width) a box of a strict try starts in (left) or ends in (right).
const ZONE: f32 = 0.12;

/// One row of the picture: the left box piece's inner edge `l` and the right one's `r` (columns, from the outer edge; 0 = none) and the
/// room beside them: `lcap` = first column of the next run to the right of the left box, `rcap` = columns the right box's piece may take
/// before the run to its left.
struct RowInfo {
	l: usize,
	r: usize,
	lcap: usize,
	rcap: usize,
	/// The middle element's runs in this row (the next row's `row_info` keeps what touches them in the middle).
	mid: Vec<(usize, usize)>,
	/// [b67 item 2] A middle run of this row is no centred message (`cut::MSG`): a strict try refuses it.
	odd: bool,
}

/// [b64] A picture's texel test: is texel (`y`, `x`) of a `w`-wide picture HUD. A closure over the texel index is one (the Original HUD's
/// overlay, the tests); the sharp HUD's test is row-based (`HdTest`, review M1 of build 63: no division per texel) and finds a row's runs
/// from a bit mask; `Flip` reads a picture upside down (the bottom band).
/// [b66 N1] `at` / `runs` / `any` are the COVERING texels (the boxes and elements); `add_row` the ADDED ones (world art that may only veto a
/// cut, hud_cut.rs `add_clean`; None = the picture has none).
pub(crate) trait Opaque {
	fn at(&self, w: usize, y: usize, x: usize) -> bool;
	/// [b66] Row `y`'s added texels as a bit mask (64 columns per word).
	fn add_row(&self, _w: usize, _y: usize) -> Option<Vec<u64>> {
		None
	}
	/// [b66 M1] `runs` and `add_row` of row `y` (the sharp HUD finds both in one pass).
	fn runs_add(&self, w: usize, y: usize, gap: usize) -> (Vec<(usize, usize)>, Option<Vec<u64>>) {
		(self.runs(w, y, gap), self.add_row(w, y))
	}
	/// The column runs (start, end) of row `y`: columns closer than `gap` are one run.
	fn runs(&self, w: usize, y: usize, gap: usize) -> Vec<(usize, usize)> {
		let mut runs: Vec<(usize, usize)> = Vec::new();
		for x in 0..w {
			if self.at(w, y, x) {
				push_run(&mut runs, x, x, gap);
			}
		}
		runs
	}
	/// [b65 M1] Whether a texel of row `y` in columns `x0 .. x1` is HUD (the strict tries' quick look at the outer zones).
	fn any(&self, w: usize, y: usize, x0: usize, x1: usize) -> bool {
		(x0..x1).any(|x| self.at(w, y, x))
	}
}

impl<F: Fn(usize) -> bool> Opaque for F {
	fn at(&self, w: usize, y: usize, x: usize) -> bool {
		self(y * w + x)
	}
}

#[path = "hud_cut.rs"]
mod cut;
use cut::{add_clean, box_flags, Cell, LBOX, LZ, MSG, RBOX, RZ};

/// [b64] Columns `s ..= e` are HUD: joined to the last run when within `gap`.
fn push_run(runs: &mut Vec<(usize, usize)>, s: usize, e: usize, gap: usize) {
	match runs.last_mut() {
		Some(r) if s - r.1 <= gap => r.1 = e,
		_ => runs.push((s, e)),
	}
}

/// [b64] The picture `o` (`h` rows) upside down: the bottom band is cut as a top band.
struct Flip<'a, O: Opaque + ?Sized> {
	o: &'a O,
	h: usize,
}

impl<O: Opaque + ?Sized> Opaque for Flip<'_, O> {
	fn at(&self, w: usize, y: usize, x: usize) -> bool {
		self.o.at(w, self.h - 1 - y, x)
	}
	fn runs(&self, w: usize, y: usize, gap: usize) -> Vec<(usize, usize)> {
		self.o.runs(w, self.h - 1 - y, gap)
	}
	fn any(&self, w: usize, y: usize, x0: usize, x1: usize) -> bool {
		self.o.any(w, self.h - 1 - y, x0, x1)
	}
	fn add_row(&self, w: usize, y: usize) -> Option<Vec<u64>> {
		self.o.add_row(w, self.h - 1 - y)
	}
	fn runs_add(&self, w: usize, y: usize, gap: usize) -> (Vec<(usize, usize)>, Option<Vec<u64>>) {
		self.o.runs_add(w, self.h - 1 - y, gap)
	}
}

/// The column runs (start, end) of row `y`: columns closer than `gap` are one run.
fn runs_of<O: Opaque + ?Sized>(w: usize, y: usize, gap: usize, opaque: &O) -> Vec<(usize, usize)> {
	opaque.runs(w, y, gap)
}

/// [b62] Whether a run of `a` and a run of `b` share columns (within `gap`).
fn touches(a: &[(usize, usize)], b: &[(usize, usize)], gap: usize) -> bool {
	a.iter().any(|&(s, e)| b.iter().any(|&(ps, pe)| s <= pe + gap && e + gap >= ps))
}

/// Classifies the runs of one row; None = a box runs into the middle element in this row. `prev_mid`: the middle element's runs of the
/// row above: a run that touches one of them (columns within `gap`) is the middle element too, even off the centre (the weapon-level meter's
/// bottom frame ends in short pieces under its tips, which a side-only test took for box pieces and moved to the corners).
/// [b63] `forced`: runs of this row that are the middle element because they touch it in the row BELOW (`classify`).
/// [b65 M2] `strict` (the bottom band, the deep try): a box is only the row's FIRST run when it starts in the outer zone and stays in the
/// left half, or its LAST run when it ends in the outer zone and stays in the right half; every other run is the middle (which those
/// tries refuse). A world mark, a subtitle word or an effect off the picture's edge is no box there.
/// [b66 m4 / m7] `flags`: the runs' `box_flags`. Strict: a box is a run of an element that starts in the left outer zone and stays in the
/// left half (or ends in the right one and stays in the right half), so a box may be several runs per row (the race's "1st" tag beside
/// its map box); lenient: a box run must belong to an element that reaches its outer zone (a world mark alone in the top rows is the
/// middle).
#[allow(clippy::too_many_arguments)]
fn row_info(w: usize, runs: &[(usize, usize)], flags: &[u8], prev_mid: &[(usize, usize)], forced: &[(usize, usize)], gap: usize, strict: bool) -> Option<RowInfo> {
	let wf = w as f32;
	let (mut l, mut lcap, mut r, mut rcap) = (0usize, w, 0usize, 0usize);
	let mut left_open = true;
	let mut mid = Vec::new();
	let mut odd = false;
	for (i, &(s, e)) in runs.iter().enumerate() {
		let (sf, ef) = (s as f32, e as f32);
		let f = flags.get(i).copied().unwrap_or(0);
		let under_mid = touches(&[(s, e)], prev_mid, gap) || forced.contains(&(s, e));
		// [b64] A run from the outer part that stays in its half is a box too (the race's boxes reach 0.45 / 0.52 of the width).
		let (lbox, rbox) = if strict {
			(f & LBOX != 0, f & RBOX != 0)
		} else {
			(
				f & LZ != 0 && (ef <= 0.45 * wf || (sf < ZONE * wf && ef < 0.5 * wf)),
				f & RZ != 0 && (sf >= 0.55 * wf || (ef > (1.0 - ZONE) * wf && sf > 0.5 * wf)),
			)
		};
		if strict && rbox && lcap == w {
			lcap = s;
		}
		if lbox && left_open && !under_mid {
			l = e + 1 + BAND;
			if strict {
				rcap = rcap.max(e + 1);
			}
		} else if rbox && !under_mid {
			if r == 0 {
				r = w - s.saturating_sub(BAND);
			}
		} else {
			if sf < 0.12 * wf || ef > 0.88 * wf {
				return None; // a box runs into the middle element
			}
			left_open = false;
			if lcap == w {
				lcap = s;
			}
			rcap = rcap.max(e + 1);
			mid.push((s, e));
			odd |= f & MSG == 0;
		}
	}
	// The next run to the right of the left box (a middle element, or the right box if there is no middle one) bounds the left piece.
	if lcap == w {
		if let Some(&(s, _)) = runs.iter().find(|&&(s, _)| s as f32 >= 0.55 * wf) {
			lcap = s;
		}
	}
	let rcap = if r > 0 && rcap == 0 { runs.iter().rev().find(|&&(_, e)| e as f32 <= 0.45 * wf).map_or(0, |&(_, e)| e + 1) } else { rcap };
	Some(RowInfo { l, r, lcap, rcap, mid, odd })
}

/// [b63] Classifies the scanned rows' runs (`row_info`, top down). Then upwards: a run that `row_info` took for a box piece but that
/// lies wholly between the outer parts (where no box starts) and touches the middle element in the row below is the middle element
/// too. The weapon-level meter slides in from above after the pause with its top rows split at the centre: those halves were cut as a
/// left and a right box piece and drawn at the corners (B62 FOUND: the fragments above the bar in the first frame after the pause).
/// A box's own run reaches its outer part, so a box tail over the meter's tip stays a box.
/// [b67 item 2] A centred message (`cut::MSG`) is a middle element the strict try may keep (the top band's deep try only). [b68 m1-67]
/// `msg_from`: only one whose first row is that row or lower (usize::MAX = none; `box_flags`).
fn classify(w: usize, runs: &[Vec<(usize, usize)>], gap: usize, strict: bool, msg_from: usize) -> Option<Vec<RowInfo>> {
	let wf = w as f32;
	let mut forced: Vec<Vec<(usize, usize)>> = vec![Vec::new(); runs.len()];
	let mut rows: Vec<RowInfo> = Vec::with_capacity(runs.len());
	let flags = box_flags(w, runs, gap, msg_from);
	for _pass in 0..4 {
		rows.clear();
		for (y, r) in runs.iter().enumerate() {
			let prev = rows.last().map_or(&[][..], |r: &RowInfo| &r.mid[..]);
			let ri = row_info(w, r, &flags[y], prev, &forced[y], gap, strict)?;
			rows.push(ri);
		}
		let mut more = false;
		let mut below: Vec<(usize, usize)> = rows.last().map_or(Vec::new(), |r| r.mid.clone());
		for y in (0..runs.len().saturating_sub(1)).rev() {
			let mut mid = rows[y].mid.clone();
			// [b64 m5] A run that also touches a box run below (one reaching an outer part) stays what row_info says: forcing it would
			// put that box "under the middle" and drop the whole cut.
			let boxes: Vec<(usize, usize)> = runs[y + 1].iter().copied().filter(|&(s, e)| (s as f32) < 0.12 * wf || e as f32 > 0.88 * wf).collect();
			for &(s, e) in &runs[y] {
				let inner = s as f32 >= 0.12 * wf && e as f32 <= 0.88 * wf;
				if inner && !mid.contains(&(s, e)) && touches(&[(s, e)], &below, gap) && !touches(&[(s, e)], &boxes, gap) {
					mid.push((s, e));
					if !forced[y].contains(&(s, e)) {
						forced[y].push((s, e));
						more = true;
					}
				}
			}
			below = mid;
		}
		if !more {
			break;
		}
	}
	Some(rows)
}

/// [b63 M5] Rows of clear picture (fraction of the picture's height) a middle piece may sit below the middle element and still be cut
/// with it (a digit line under the meter).
const SEP_H: f32 = 0.012;

fn sep_rows(h: usize) -> usize {
	((SEP_H * h as f32) as usize).max(2)
}

/// The rows the cut takes (`last` = the boxes' last row): [b62] with `extend` (the square HUD squeezes the middle: review N3 of build 62)
/// the rows below that the middle element goes on into, so it is not torn at the boxes' last row (review M5 of build 61); [b63 M5] also
/// a middle piece after up to `sep_rows` clear rows that lies under the middle element's columns.
fn cut_end(rows: &[RowInfo], last: usize, gap: usize, sep: usize, extend: bool) -> usize {
	let mut end = last;
	while extend {
		if end + 1 < rows.len() && touches(&rows[end + 1].mid, &rows[end].mid, gap) {
			end += 1;
			continue;
		}
		let span = match (rows[end].mid.iter().map(|r| r.0).min(), rows[end].mid.iter().map(|r| r.1).max()) {
			(Some(s), Some(e)) => [(s, e)],
			_ => break,
		};
		let mut j = end + 1;
		while j < rows.len() && j <= end + sep && rows[j].mid.is_empty() && rows[j].l == 0 && rows[j].r == 0 {
			j += 1;
		}
		if j > end + 1 && j < rows.len() && j <= end + sep && touches(&rows[j].mid, &span, gap) {
			end = j;
			continue;
		}
		break;
	}
	end
}

/// Cuts the picture's HUD into the corner boxes' segments (see the module doc): None when the picture is no plain gameplay HUD.
/// `extend`: the middle is squeezed (the square HUD), so the middle element is cut whole (`cut_end`).
/// [b64] The deep cut (`segs_top`'s second try): boxes that reach this far down (fraction of the height; the race's boxes end at 0.28)
/// are cut when the scanned rows hold nothing but them (no middle element at all). [b65] Top band only.
const DEEP_SCAN: f32 = 0.36;
const DEEP_MAX_H: f32 = 0.33;

/// [b65] Rows `f` of the height `h` (the scanned rows of a try).
fn rows_of(f: f32, h: usize) -> usize {
	((f * h as f32) as usize).min(h)
}

/// [b65 M1] Whether a strict try can find a box: a covering texel in the outer zone of one of rows `y0 .. y1` (a box of a strict try
/// starts or ends there). Normal play has nothing there in the bottom band: the band costs this quick look only. [b66] Covering texels
/// only: the flights' stars no longer start the deep runs (review m5). Nit of build 65: the zone is `ceil`, as `row_info`'s `s < ZONE * w`.
fn zone_hit<O: Opaque + ?Sized>(w: usize, y0: usize, y1: usize, o: &O) -> bool {
	let zone = ((ZONE * w as f32).ceil() as usize).clamp(BAND, w);
	// [b67 m3-66] Every second row: a box is taller than one row, and a miss only means no cut (the PS2 width).
	(y0..y1).step_by(2).any(|y| o.any(w, y, 0, zone) || o.any(w, y, w - zone, w))
}

/// [b66] A band's scanned rows: the covering runs and the added-texel masks of each row (found once, shared by the band's tries).
#[derive(Default)]
struct Scan {
	runs: Vec<Vec<(usize, usize)>>,
	add: Vec<Option<Vec<u64>>>,
	/// [b67 item 2] The strict try keeps a centred message as the middle element (the top band).
	msg: bool,
}

/// [b65 M1] Pushes rows `runs.len() .. to` (a band's runs are found once and shared by its tries).
fn more_runs<O: Opaque + ?Sized>(w: usize, to: usize, gap: usize, o: &O, sc: &mut Scan) {
	for y in sc.runs.len()..to {
		let (r, a) = o.runs_add(w, y, gap);
		sc.runs.push(r);
		sc.add.push(a);
	}
}

fn gap_of(w: usize) -> usize {
	((RUN_GAP * w as f32) as usize).max(2)
}

/// [b66] What one try says: nothing to cut (the boxes go on deeper, no boxes), REFUSED (something that is no box is in the strict try's
/// rows, or the added texels veto: no `hold` either, review m1), or the cut.
#[derive(Debug, PartialEq)]
enum Try {
	Nothing,
	Refused,
	Cut(Vec<Seg>),
}

/// [b66] A band's result: the cut, whether a strict try found it, and whether the lenient [0] / strict [1] try refused.
#[derive(Default)]
struct Found {
	segs: Option<Vec<Seg>>,
	strict: bool,
	/// The deep try found it (its soft flag).
	deep: bool,
	refused: [bool; 2],
}

impl Found {
	fn take(&mut self, t: Try, strict: bool, deep: bool) -> bool {
		match t {
			Try::Cut(s) => {
				(self.segs, self.strict, self.deep) = (Some(s), strict, deep);
				true
			}
			Try::Refused => {
				self.refused[strict as usize] = true;
				false
			}
			Try::Nothing => false,
		}
	}
	/// [b66 m1] Whether a kept cut found by a try of kind `strict` may be held over this picture: not when this picture's try of that kind
	/// refused.
	fn holds(&self, strict: bool) -> bool {
		!self.refused[strict as usize]
	}
}

/// [b64] The bottom band: the picture read upside down, the segments counted from the bottom edge (hud_steps.rs `quads_tb` `bot`). The
/// arena's round counter, a race's bottom box. Both tries strict (nothing but the boxes in their rows). [b66] Again with a deep try (the
/// flights' radar reaches 0.31 of the height): the world art the flights draw into the sharp HUD picture is added texels, which may only
/// veto (`add_clean`). `normal` / `deep`: the try may run (its soft flag).
fn bot_band<O: Opaque + ?Sized>(w: usize, h: usize, opaque: &O, extend: bool, normal: bool, deep: bool) -> Found {
	let mut f = Found::default();
	if w < 64 || h < 64 || !(normal || deep) {
		return f;
	}
	let flip = Flip { o: opaque, h };
	let gap = gap_of(w);
	if !zone_hit(w, 0, rows_of(DEEP_MAX_H, h), &flip) {
		// [b67 m2-66] No box can start in the outer zone: a kept strict cut is not held either (a subtitle word inside a piece's columns
		// after the boxes hid kept it for up to `HOLD_FIELDS`).
		f.refused[1] = true;
		return f;
	}
	let mut sc = Scan::default();
	more_runs(w, rows_of(SCAN, h), gap, &flip, &mut sc);
	if normal && f.take(segs_band(w, h, &sc, extend, MAX_H, true), true, false) {
		return f;
	}
	if !deep || f.refused[1] {
		return f;
	}
	if !zone_hit(w, rows_of(MAX_H, h), rows_of(DEEP_MAX_H, h), &flip) {
		f.refused[1] = true; // [b67 m2-66] as above
		return f;
	}
	more_runs(w, rows_of(DEEP_SCAN, h), gap, &flip, &mut sc);
	f.take(segs_band(w, h, &sc, extend, DEEP_MAX_H, true), true, true);
	f
}

/// The bottom band (both tries; the tests).
#[cfg(test)]
fn segs_bot<O: Opaque + ?Sized>(w: usize, h: usize, opaque: &O, extend: bool) -> Option<Vec<Seg>> {
	bot_band(w, h, opaque, extend, true, true).segs
}

/// The top band (both tries, `top_band`; the tests).
#[cfg(test)]
fn segs_of<O: Opaque + ?Sized>(w: usize, h: usize, opaque: &O, extend: bool) -> Option<Vec<Seg>> {
	top_band(w, h, opaque, extend, true, true).segs
}

/// [b65] The top band's cut; `strict` = the deep try found it. `normal` / `deep`: the try may run (review m1 of build 64: each try has its
/// own soft flag). The runs of the normal try's rows are found once and reused by the deep try (review M1).
fn top_band<O: Opaque + ?Sized>(w: usize, h: usize, opaque: &O, extend: bool, normal: bool, deep: bool) -> Found {
	let mut f = Found::default();
	if w < 64 || h < 64 || !(normal || deep) {
		return f;
	}
	let gap = gap_of(w);
	let mut sc = Scan { msg: true, ..Scan::default() };
	more_runs(w, rows_of(SCAN, h), gap, opaque, &mut sc);
	if normal && f.take(segs_band(w, h, &sc, extend, MAX_H, false), false, false) {
		return f;
	}
	// The deep try finds only boxes that reach below the normal try's lowest end: something in the outer zone there.
	if !deep {
		return f;
	}
	if !zone_hit(w, rows_of(MAX_H, h), rows_of(DEEP_MAX_H, h), opaque) {
		// [b67 m2-66] No deep box can be there: a kept deep (strict) cut is not held either.
		f.refused[1] = true;
		return f;
	}
	more_runs(w, rows_of(DEEP_SCAN, h), gap, opaque, &mut sc);
	f.take(segs_band(w, h, &sc, extend, DEEP_MAX_H, true), true, true);
	f
}

/// One try: the scanned rows `sc`, the boxes end by `max_f` of the height; `strict`: strict boxes (`row_info`) and nothing but them (no
/// middle element, nothing touching the boxes' last row from below); what is no box refuses a strict try. [b66] Then the added texels'
/// veto and the pieces' inner edges moved to clear columns (`add_clean`).
fn segs_band(w: usize, h: usize, sc: &Scan, extend: bool, max_f: f32, strict: bool) -> Try {
	let no = if strict { Try::Refused } else { Try::Nothing };
	if w < 64 || h < 64 {
		return Try::Nothing;
	}
	let gap = gap_of(w);
	let runs = &sc.runs;
	let scan = runs.len();
	// The picture's outer columns in the scanned rows (a letterbox, a menu box in a corner). [b62] Only there: an effect or a text box
	// lower down at the picture's edge no longer drops the cut (review M3 of build 61: the boxes' width flipped). [b65] From the runs:
	// a run starts and ends on a HUD texel.
	if runs.iter().any(|r| r.first().is_some_and(|f| f.0 < BAND) || r.last().is_some_and(|l| l.1 + BAND >= w)) {
		return no;
	}
	// [b68 m1-67] A centred message only below the normal try's rows (the Giant Clank's "Health Acquired").
	let msg_from = if sc.msg { rows_of(MAX_H, h) } else { usize::MAX };
	let Some(rows) = classify(w, runs, gap, strict, msg_from) else { return no };
	if strict && rows.iter().any(|r| r.odd) {
		return Try::Refused;
	}
	let Some(last) = rows.iter().rposition(|r| r.l > 0 || r.r > 0) else { return Try::Nothing };
	// [b68 m1-67] ... and only beside TALL boxes (they go on below the normal try's rows, as the Giant Clank's): with short boxes a
	// middle element of a strict try is refused, as in build 66.
	if strict && last < msg_from && rows.iter().any(|r| !r.mid.is_empty()) {
		return Try::Refused;
	}
	let end = cut_end(&rows, last, gap, sep_rows(h), extend);
	if end + 1 >= scan || (end + 1) as f32 > max_f * h as f32 {
		return Try::Nothing; // the boxes or the middle element go on below the top
	}
	// [b64] The deep cut: nothing may touch the boxes' last row from below (a box that goes on further would be torn).
	// [b67 item 2] The boxes' runs of that row only: a centred message there is the middle element (`cut_end` took what goes on below it).
	let boxes: Vec<(usize, usize)> = runs[end].iter().copied().filter(|r| !rows[end].mid.contains(r)).collect();
	if strict && (end + 1..(end + 1 + sep_rows(h)).min(scan)).any(|y| touches(&runs[y], &boxes, gap)) {
		return Try::Refused;
	}
	let Some(mut cells) = cells_of(w, h, &rows, end) else { return no };
	if !add_clean(w, &mut cells, &sc.add, extend, 2 * gap) {
		return Try::Refused;
	}
	// [b68 m2-67] The widest left piece and the widest right piece fit the picture side by side (they may sit in different rows), else
	// hud_steps.rs `quads_tb` would shrink every piece of the picture by 1 / (lmax + rmax).
	if !pieces_fit(cells.iter().map(|c| (c.l as f32 / w as f32, c.r as f32 / w as f32))) {
		return no;
	}
	let (wf, hf) = (w as f32, h as f32);
	Try::Cut(cells.iter().map(|c| Seg { v0: c.y0 as f32 / hf, v1: c.y1 as f32 / hf, l: c.l as f32 / wf, r: c.r as f32 / wf }).collect())
}

/// [b68 m2-67] Whether the widest left piece + the widest right piece (fractions of the width) are at most the picture's width.
fn pieces_fit(lr: impl Iterator<Item = (f32, f32)>) -> bool {
	let (l, r) = lr.fold((0.0f32, 0.0f32), |a, (l, r)| (a.0.max(l), a.1.max(r)));
	l + r <= 1.0
}

/// [b68 m2-67] Both bands of one picture (`quads_tb` takes one scale for both): when the widest left + widest right piece over both do not
/// fit the width, no cut (the PS2 width), never a whole HUD shrunken.
fn fit_bands(top: Band, bot: Band) -> (Band, Band) {
	let lr = |b: &Band| b.segs.clone().unwrap_or_default().into_iter().map(|s| (s.l, s.r));
	if pieces_fit(lr(&top).chain(lr(&bot))) {
		(top, bot)
	} else {
		(Band::default(), Band::default())
	}
}

/// Greedy segments of rows `0 ..= end`: as many rows as keep every piece clear of the middle element's run in every row of the segment.
/// None = one row alone has the box touching the middle.
fn cells_of(w: usize, h: usize, rows: &[RowInfo], end: usize) -> Option<Vec<Cell>> {
	let maxh = ((SEG_H * h as f32) as usize).max(1);
	let (mut cells, mut y0) = (Vec::new(), 0usize);
	while y0 <= end {
		let (mut l, mut r, mut lcap, mut rcap) = (0usize, 0usize, w, 0usize);
		let mut y1 = y0;
		while y1 <= end && y1 - y0 < maxh {
			let ri = &rows[y1];
			let (nl, nr, nlcap, nrcap) = (l.max(ri.l), r.max(ri.r), lcap.min(ri.lcap), rcap.max(ri.rcap));
			if nl > nlcap || (nr > 0 && w - nr < nrcap) {
				break;
			}
			(l, r, lcap, rcap) = (nl, nr, nlcap, nrcap);
			y1 += 1;
		}
		if y1 == y0 {
			return None;
		}
		cells.push(Cell { y0, y1, l, r, lcap, rcap });
		y0 = y1;
	}
	Some(cells)
}

/// [b62] The segments of a sharp HUD picture `w` x `rows` (`px`: alpha = how much of the picture below shows) and whether they were found
/// against a covered background. The background is the first texel: clear (alpha 247 or more) = a texel is HUD when it covers anything;
/// covered (a fade, the pause dimming) = a texel is HUD when it differs from the background, only with `soft_ok` (the square HUD at 100 %:
/// it covers the picture exactly once, so the layer keeps its level; a moved or scaled box would carry it along).
/// [b63 M3] The background is each row's first texel: a layer that changes from top to bottom (a fade with a vertical gradient) is cut
/// as a uniform one (the cut at 100 % moves texels only along their own row, so such a layer keeps its level). A covered row whose first
/// texel differs from its last one or from the row above's (a vignette, a box at the edge) is HUD all over, so the cut is dropped.
/// (`note_frame` calls `hd_test` and `segs_of` itself, to keep the test for `hold`.)
#[cfg(test)]
fn hd_segs(w: usize, rows: usize, px: &[[u8; 4]], soft_ok: bool, extend: bool) -> (Option<Vec<Seg>>, bool) {
	match hd_test(w, rows, px) {
		Some(t) => match top_band(w, rows, &t, extend, !t.soft_top || soft_ok, !t.soft_deep || soft_ok) {
			Found { segs: Some(segs), strict, .. } => (Some(segs), if strict { t.soft_deep } else { t.soft_top }),
			_ => (None, false),
		},
		_ => (None, false),
	}
}

/// [b64] The sharp HUD's texel test (`hd_test`): per row its background (None = a covered row with no uniform background: all HUD), and
/// whether a row of the top / bottom scanned band is covered (a fade, the pause dimming). [b65 m1] The top band per try: `soft_top` over
/// the normal try's rows, `soft_deep` over the deep try's; [b66] the bottom band the same (`soft_bot`, `soft_bdeep`).
struct HdTest<'a> {
	px: &'a [[u8; 4]],
	bgs: Vec<Option<[u8; 4]>>,
	soft_top: bool,
	soft_deep: bool,
	soft_bot: bool,
	soft_bdeep: bool,
}

/// [b66] The clear background of a sharp HUD row (all of the picture below shows, nothing added).
const CLEAR_BG: [u8; 4] = [0, 0, 0, 255];

/// [b66] A background against which texels are tested by their own coverage / colour (`cut::masks64`), not by a difference.
fn clear_bg(b: [u8; 4]) -> bool {
	b[3] >= 247 && b[0].max(b[1]).max(b[2]) <= ADD_MIN
}

impl HdTest<'_> {
	/// [b65 F1] HUD over a clear background: covering (alpha below 247) or adding colour (`ADD_MIN`). [b66] The occupancy log only.
	fn clear_hit(p: [u8; 4]) -> bool {
		p[3] < 247 || p[0].max(p[1]).max(p[2]) > ADD_MIN
	}

	/// [b66 N1] A COVERING texel: over a clear background its alpha is below 247; over a covered layer (a fade) it differs from it.
	/// [b67 m1-66] Over a uniform ADDED layer (alpha 247 or more, coloured) by its own alpha too, as over a clear background: world art
	/// drawn over the layer (stars, the ship) stays added art that may only veto, never a box.
	fn hit(p: [u8; 4], bg: Option<[u8; 4]>) -> bool {
		match bg {
			Some(b) if b[3] >= 247 => p[3] < 247,
			Some(b) => (0..4).any(|c| p[c].abs_diff(b[c]) > SOFT_DIFF),
			None => true,
		}
	}

	/// [b66] Row `y`'s covering mask (into `c`, `w.div_ceil(64)` words, all zero) and (over a clear background) its added mask, one
	/// pass; None = no such row. [b68 n5-67] The added mask is made only when the row has an added texel (None = clear), the covering
	/// mask is the caller's buffer (`with_masks`): no allocation per clear row.
	fn masks_into(&self, w: usize, y: usize, c: &mut [u64]) -> Option<Option<Vec<u64>>> {
		let row = self.px.get(y * w..y * w + w)?;
		let words = c.len();
		match self.bgs.get(y).copied().flatten() {
			Some(b) if clear_bg(b) => {
				let mut a: Option<Vec<u64>> = None;
				for (k, chunk) in row.chunks(64).enumerate() {
					let (mc, ma) = cut::masks64(chunk);
					c[k] = mc;
					if ma != 0 {
						a.get_or_insert_with(|| vec![0u64; words])[k] = ma;
					}
				}
				Some(a)
			}
			// [b67 m1-66] An added layer: covering by alpha, added = colour above the layer's by more than `ADD_MIN` (the veto stays on).
			Some(b) if b[3] >= 247 => {
				let mut a = vec![0u64; words];
				for (x, p) in row.iter().enumerate() {
					let cov = p[3] < 247;
					let add = !cov && (0..3).any(|k| p[k] > b[k].saturating_add(ADD_MIN));
					c[x / 64] |= (cov as u64) << (x % 64);
					a[x / 64] |= (add as u64) << (x % 64);
				}
				Some(Some(a))
			}
			bg => {
				for (k, ch) in row.chunks(64).enumerate() {
					c[k] = ch.iter().enumerate().fold(0, |m, (i, &p)| m | (Self::hit(p, bg) as u64) << i);
				}
				Some(None)
			}
		}
	}

	/// [b68 n5-67] `masks_into` with a covering buffer on the stack (pictures up to 4096 texels wide), `f` on the covering mask and the
	/// added one.
	fn with_masks<R>(&self, w: usize, y: usize, f: impl FnOnce(&[u64], Option<Vec<u64>>) -> R) -> Option<R> {
		let words = w.div_ceil(64);
		let (mut stack, mut heap) = ([0u64; 64], Vec::new());
		let c: &mut [u64] = if words <= 64 {
			&mut stack[..words]
		} else {
			heap.resize(words, 0);
			&mut heap
		};
		let a = self.masks_into(w, y, c)?;
		Some(f(c, a))
	}
}

impl Opaque for HdTest<'_> {
	fn at(&self, w: usize, y: usize, x: usize) -> bool {
		match self.px.get(y * w + x) {
			Some(&p) => Self::hit(p, self.bgs.get(y).copied().flatten()),
			None => false,
		}
	}
	fn any(&self, w: usize, y: usize, x0: usize, x1: usize) -> bool {
		let Some(row) = self.px.get(y * w + x0..y * w + x1) else { return false };
		match self.bgs.get(y).copied().flatten() {
			// [b66 M1] Branch-free over the slice (it vectorises).
			Some(b) if clear_bg(b) => row.iter().fold(false, |m, p| m | (p[3] < 247)),
			bg => row.iter().any(|&p| Self::hit(p, bg)),
		}
	}
	/// [b64 M1] Row-based: the row's slice and background once, a 64-texel bit mask per word, the runs from its bit groups.
	fn runs(&self, w: usize, y: usize, gap: usize) -> Vec<(usize, usize)> {
		self.runs_add(w, y, gap).0
	}
	fn add_row(&self, w: usize, y: usize) -> Option<Vec<u64>> {
		self.with_masks(w, y, |_, a| a).flatten()
	}
	fn runs_add(&self, w: usize, y: usize, gap: usize) -> (Vec<(usize, usize)>, Option<Vec<u64>>) {
		self.with_masks(w, y, |c, a| (cut::runs_of_mask(c, gap), a)).unwrap_or_default()
	}
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
	(0..4).all(|c| a[c].abs_diff(b[c]) <= SOFT_DIFF)
}

/// [b67 n3] Whether the uncovered texels inside `row` show the layer `first` too: of 16 texels spread over the row, those not covered by
/// the HUD (alpha 247 or more) are mostly like it. Two specks of one colour at both row ends (a star field) are no layer.
fn layer_inside(row: &[[u8; 4]], first: [u8; 4]) -> bool {
	let w = row.len();
	let (mut n, mut m) = (0usize, 0usize);
	for k in 0..16 {
		let p = row[((2 * k + 1) * w / 32).min(w - 1)];
		if p[3] >= 247 {
			n += 1;
			m += near(p, first) as usize;
		}
	}
	n == 0 || 2 * m > n
}

/// [b63] The texel test of a sharp HUD picture (`hd_segs`; also the one `fits` checks a kept cut with) and whether it is soft (a scanned
/// row is covered). None = no picture. [b64] The soft flag per band: the caller drops a soft band without `soft_ok`; the bottom band's
/// covered rows are compared with the row BELOW (towards its edge). [b65 m1] The flag per try (`SCAN` / `DEEP_SCAN` rows; nit of build
/// 65: exactly the rows the tries read). [b66 m3] A row under a uniform ADDED layer (a flash drawn additively: its first and last
/// texels and their neighbours alike) is cut against that layer as against a fade (soft); a row whose first texel is added art alone (a star at the edge) is
/// clear.
fn hd_test(w: usize, rows: usize, px: &[[u8; 4]]) -> Option<HdTest<'_>> {
	if w == 0 || rows == 0 || px.len() < w * rows {
		return None;
	}
	let scan = rows_of(DEEP_SCAN, rows);
	let normal = rows_of(SCAN, rows);
	// Per row: Some(background) or None = a covered row with no uniform background (everything in it is HUD).
	let mut bgs: Vec<Option<[u8; 4]>> = (0..rows).map(|y| Some(px[y * w])).collect();
	let (mut soft_top, mut soft_deep, mut soft_bot, mut soft_bdeep) = (false, false, false, false);
	let covered = |y: usize, edge: usize, next: Option<usize>, bgs: &mut Vec<Option<[u8; 4]>>| -> bool {
		let (first, last) = (px[y * w], px[y * w + w - 1]);
		if clear_bg(first) {
			return false;
		}
		// [b66 H2] The layer is told from a lone star by the texels beside both edges (not by the middle one: the meter is there).
		let (second, before) = (px[y * w + 1.min(w - 1)], px[y * w + w.saturating_sub(2)]);
		if first[3] >= 247 && !(near(first, last) && near(first, second) && near(last, before) && layer_inside(&px[y * w..y * w + w], first)) {
			bgs[y] = Some(CLEAR_BG);
			return false;
		}
		let toward = if y == edge { Some(first) } else { next.and_then(|n| bgs[n]) };
		bgs[y] = (near(first, last) && toward.is_some_and(|a| a[3] >= 247 || near(a, first))).then_some(first);
		true
	};
	for y in 0..scan {
		let c = covered(y, 0, y.checked_sub(1), &mut bgs);
		soft_deep |= c;
		soft_top |= c && y < normal;
	}
	for y in (rows.saturating_sub(scan).max(scan)..rows).rev() {
		let c = covered(y, rows - 1, (y + 1 < rows).then_some(y + 1), &mut bgs);
		soft_bdeep |= c;
		soft_bot |= c && y >= rows - normal;
	}
	// Rows both bands scan (a short picture): the bottom band's soft flags also from the top pass.
	if rows < 2 * scan {
		soft_bot |= soft_deep;
		soft_bdeep |= soft_deep;
	}
	Some(HdTest { px, bgs, soft_top, soft_deep, soft_bot, soft_bdeep })
}

/// [b64 M2] A kept cut is held at most this many fields (game frames) after the field its cut was found in (`hold`, `note_still`; was
/// 60 note calls, which a still picture never makes, review M2 of build 63).
const HOLD_FIELDS: u64 = 60;

/// [b63 M3] Whether the cut `segs` still cuts the picture `w` x `h` (`opaque`) cleanly: every box piece keeps its padding columns at its
/// inner edge clear (the fill stretches that column; nothing crosses the cut line), a side without a piece keeps its outer columns clear
/// (the fill stretches the outer column), and nothing goes on below the cut's last row in its columns (within `sep_rows`: it would be torn
/// from the squeezed part). A box that moved across a cut line or below the cut fails: a stale cut is worse than one picture at full width.
/// [b64 m1] A side without a piece keeps its whole box zone (the outer 12 %) clear: a box part that moved into those rows would be drawn
/// squeezed about the centre, torn from the rest. [b64 m2] `ext`: the cut was extended (the square HUD); a cut that was not checks
/// only the boxes' runs of its last row (the middle element is not cut there and may go on below).
fn fits<O: Opaque + ?Sized>(segs: &[Seg], w: usize, h: usize, opaque: &O, ext: bool) -> bool {
	let row = |v: f32| (v * h as f32).round() as usize;
	let Some(end) = segs.last().map(|s| row(s.v1)) else { return false };
	if w < 64 || end == 0 || end >= h {
		return false;
	}
	let zone = ((0.12 * w as f32) as usize).max(BAND);
	let col = |f: f32| (f * w as f32).round() as usize;
	for s in segs {
		let (l, r) = (col(s.l), col(s.r));
		if l > w || r > w || (l > 0 && l < BAND) {
			return false;
		}
		let left = if l > 0 { l - BAND..l } else { 0..zone };
		let right = if r > 0 { w - r..(w - r + BAND).min(w) } else { w - zone..w };
		for y in row(s.v0)..row(s.v1).min(h) {
			if left.clone().chain(right.clone()).any(|x| opaque.at(w, y, x)) {
				return false;
			}
		}
	}
	// [b66 H2] The added texels' veto for a held cut too (`add_clean`; reach 0: its pieces stay as found).
	let mut cells: Vec<Cell> = segs.iter().map(|s| Cell { y0: row(s.v0), y1: row(s.v1).min(h), l: col(s.l), r: col(s.r), lcap: w, rcap: 0 }).collect();
	let add: Vec<Option<Vec<u64>>> = (0..(end + 1).min(h)).map(|y| opaque.add_row(w, y)).collect();
	if !add_clean(w, &mut cells, &add, ext, 0) {
		return false;
	}
	let gap = gap_of(w);
	let mut above = runs_of(w, end - 1, gap, opaque);
	if !ext {
		let last = segs[segs.len() - 1];
		let (l, r) = (col(last.l), col(last.r));
		above.retain(|&(s, e)| (l > 0 && e < l) || (r > 0 && s >= w - r));
	}
	!(end..(end + sep_rows(h)).min(h)).any(|y| touches(&runs_of(w, y, gap, opaque), &above, gap))
}

/// [b64 M2] Whether the picture still has the boxes the cut `segs` was made for: a texel inside some box piece (a picture whose boxes
/// slid out or hid keeps no cut: a still element in the top middle would be squeezed for nothing).
fn has_boxes<O: Opaque + ?Sized>(segs: &[Seg], w: usize, h: usize, opaque: &O) -> bool {
	let row = |v: f32| ((v * h as f32).round() as usize).min(h);
	let col = |f: f32| ((f * w as f32).round() as usize).min(w);
	segs.iter().any(|s| {
		let (l, r) = (col(s.l).saturating_sub(BAND), col(s.r).saturating_sub(BAND));
		(row(s.v0)..row(s.v1)).any(|y| (0..l).chain(w - r..w).any(|x| opaque.at(w, y, x)))
	})
}

/// [b63 M3] The cut to draw a picture with: the one found (`new`), else the last one (`old`, found on a picture of the same sizes) while it
/// still `fits` this picture. A gradient fade, a sprite at the edge, a world marker under the boxes or one frame of the slide-in no longer
/// flip the boxes' width for a frame. [b64 M2] Only while the picture has those boxes (`has_boxes`) and for at most `HOLD_FIELDS` fields
/// after the field the cut was found in (`age`).
#[allow(clippy::too_many_arguments)]
fn hold<O: Opaque + ?Sized>(new: Option<Vec<Seg>>, old: Option<&[Seg]>, age: u64, ext: bool, w: usize, h: usize, opaque: &O) -> Option<Vec<Seg>> {
	if new.is_some() {
		return new;
	}
	old.filter(|o| age <= HOLD_FIELDS && has_boxes(o, w, h, opaque) && fits(o, w, h, opaque, ext)).map(<[Seg]>::to_vec)
}

/// A column-occupancy string of the top rows, for RAC2_HUDLOG=1 (calibrates the guard).
fn occupancy<F: Fn(usize) -> bool>(w: usize, h: usize, opaque: &F) -> String {
	let rows = ((0.20 * h as f32) as usize).min(h);
	(0..64).map(|b| if (0..rows).any(|y| (b * w / 64..(b + 1) * w / 64).any(|x| opaque(y * w + x))) { '#' } else { '.' }).collect()
}

/// [b62] RAC2_HUDLOG=1, read once (review m7 of build 61: it was read per picture).
fn hudlog() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var_os("RAC2_HUDLOG").is_some())
}

/// [b64] One band's step (`note_frame`): the cut found in this picture (`found`; nothing also for a soft band without `soft_ok`), else the
/// previous picture's (`prev`, `same` sizes) while `hold` allows it. [b66 m1] Not held when this picture's try of the kind that found the
/// kept cut refused (a strict band with a subtitle or a mark in its rows, added art over the cut): the PS2 width at once.
#[allow(clippy::too_many_arguments)]
fn band_step<O: Opaque + ?Sized>(prev: &Band, same: bool, found: Found, soft: bool, field: u64, ext: bool, w: usize, h: usize, o: &O) -> Band {
	if found.segs.is_some() {
		return Band { segs: found.segs, soft, found: field, held: false, ext, strict: found.strict, deep: found.deep };
	}
	if !found.holds(prev.strict) {
		return Band::default();
	}
	let old = prev.segs.as_deref().filter(|_| same);
	// [b65 m2] A field number before the cut's own (a restarted count: a quick load, a state start) = the hold is over.
	let age = field.checked_sub(prev.found).unwrap_or(u64::MAX);
	// [b65 m3] A held cut keeps the soft flag of the picture it was found in (or this one's).
	match hold(None, old, age, prev.ext, w, h, o) {
		Some(segs) => Band { segs: Some(segs), soft: prev.soft || soft, found: prev.found, held: true, ext: prev.ext, strict: prev.strict, deep: prev.deep },
		None => Band::default(),
	}
}

/// [b68 n2-67] The soft flag of a band: of the try that found this picture's cut, else (a held cut) of the try that found the kept one.
fn soft_of(f: &Found, prev: &Band, normal: bool, deep: bool) -> bool {
	if f.segs.is_some() && f.deep || f.segs.is_none() && prev.deep {
		deep
	} else {
		normal
	}
}

/// [b66] One sharp HUD picture's two bands (`note_frame`): each try with its own soft flag (review m1 of build 64); a soft try runs only
/// with `soft_ok`.
#[allow(clippy::too_many_arguments)]
fn hd_bands(prev: &Info, same: bool, t: &HdTest, w: usize, h: usize, soft_ok: bool, extend: bool, field: u64) -> (Band, Band) {
	let (normal, deep) = (!t.soft_top || soft_ok, !t.soft_deep || soft_ok);
	let f = top_band(w, h, t, extend, normal, deep);
	// [b67 n1] A held cut takes the soft flag of the try that found it: the deep try's for a deep top cut.
	let soft = soft_of(&f, &prev.top, t.soft_top, t.soft_deep);
	let top = if !normal && !deep { Band::default() } else { band_step(&prev.top, same, f, soft, field, extend, w, h, t) };
	let (normal, deep) = (!t.soft_bot || soft_ok, !t.soft_bdeep || soft_ok);
	let f = bot_band(w, h, t, extend, normal, deep);
	// [b68 n2-67] A held bottom cut too (both bottom tries are strict, so `Band.deep`, not `strict`).
	let soft = soft_of(&f, &prev.bot, t.soft_bot, t.soft_bdeep);
	let bot = if !normal && !deep { Band::default() } else { band_step(&prev.bot, same, f, soft, field, extend, w, h, &Flip { o: t, h }) };
	fit_bands(top, bot)
}

/// Window thread, for a new GS picture while the layout acts (host/frame.rs `take_picture` through host/ov_hold.rs `note_due`): the
/// segments of this picture's HUD. With the sharp HUD the HUD is in `f.hd` (alpha = how much of the picture below shows), else in
/// `f.rgba` (premultiplied coverage alpha; [b66 m2] its added light, fire, may only veto: `cut::OvTest`). [b64] The top and the bottom band.
pub fn note_frame(f: &Frame) {
	let o = crate::options::get();
	let soft_ok = !corners(&o) && scale_pct(&o) == 100;
	// [b63 N3] Only the square HUD squeezes the middle (`quads`: the sharp HUD of a picture wider than 4:3).
	let extend = f.hd.is_some() && square(&o) && WIDE.load(Ordering::Relaxed);
	let (w, h) = (f.w as usize, f.h as usize);
	let ov = cut::OvTest { rgba: &f.rgba };
	let prev = INFO.lock().unwrap_or_else(|e| e.into_inner()).clone();
	let field = f.field;
	let info = match &f.hd {
		Some(hd) => {
			let (hw, hr) = (hd.w as usize, hd.rows as usize);
			let same = prev.hd == Some((hd.w, hd.rows)) && prev.ov == (f.w, f.h);
			let (top, bot) = match hd_test(hw, hr, &hd.rgba) {
				Some(t) => hd_bands(&prev, same, &t, hw, hr, soft_ok, extend, field),
				None => (Band::default(), Band::default()),
			};
			Info { top, bot, ov: (f.w, f.h), hd: Some((hd.w, hd.rows)) }
		}
		None => {
			let same = prev.hd.is_none() && prev.ov == (f.w, f.h);
			let top = band_step(&prev.top, same, top_band(w, h, &ov, false, true, true), false, field, false, w, h, &ov);
			let bot = band_step(&prev.bot, same, bot_band(w, h, &ov, false, true, true), false, field, false, w, h, &Flip { o: &ov, h });
			let (top, bot) = fit_bands(top, bot);
			Info { top, bot, ov: (f.w, f.h), hd: None }
		}
	};
	if hudlog() {
		let occ = match &f.hd {
			Some(hd) => occupancy(hd.w as usize, hd.rows as usize, &|i: usize| hd.rgba.get(i).is_some_and(|&p| HdTest::clear_hit(p))),
			None => occupancy(w, h, &|i: usize| ov.cover(i) || ov.add(i)),
		};
		let (t, b) = (&info.top, &info.bot);
		eprintln!("hud_layout: field {field} segs {:?} soft {} held {} bot {:?} soft {} held {} cols {occ}", t.segs, t.soft, t.held, b.segs, b.soft, b.held);
	}
	*INFO.lock().unwrap_or_else(|e| e.into_inner()) = info;
}

/// [b64 M2] Window thread, for a new GS picture `note_frame` does not read (the same sharp HUD content as the last read one): a kept cut
/// older than `HOLD_FIELDS` fields is dropped, so a still picture never keeps a borrowed cut for long.
pub fn note_still(field: u64) {
	let mut g = INFO.lock().unwrap_or_else(|e| e.into_inner());
	let i = &mut *g;
	for b in [&mut i.top, &mut i.bot] {
		// [b65 m2] A field before the found one (a restarted count) drops it too.
		if b.held && field.checked_sub(b.found).is_none_or(|age| age > HOLD_FIELDS) {
			*b = Band::default();
		}
	}
}

/// [b62] While the layout does not act the last picture's cut is dropped: `quads` never draws a stale one when it acts again.
pub fn forget() {
	let mut i = INFO.lock().unwrap_or_else(|e| e.into_inner());
	i.top = Band::default();
	i.bot = Band::default();
}

/// [b62] Whether the layout acts on a picture of shape `aspect` (`hd`: the picture has the sharp HUD): Corners or a scale other than
/// 100 % always, the square HUD only on the sharp HUD of a picture wider than 4:3 (review M2 of build 61).
fn acts(o: &PcOptions, aspect: f32, hd: bool) -> bool {
	corners(o) || scale_pct(o) != 100 || (hd && square_x(o, aspect) < 1.0)
}

/// [b62] `acts` with the options in force: host/frame.rs `take_picture` -> host/ov_hold.rs `note_due` (`note_frame` reads a picture
/// only then; review M4 of build 61: it read every picture by default, also where nothing is moved).
pub fn acts_now(aspect: f32, hd: bool) -> bool {
	acts(&crate::options::get(), aspect, hd)
}

/// [b62] The least picture height that has the sharp HUD (engine gscap `HD_MIN_PX_PER_ROW` window pixels per row of a `rows`-row frame;
/// [b63] the rows of the newest sharp picture, 448 in R&C2's play).
fn least_hd_h(rows: u32) -> u32 {
	(rows as f32 * rac_engine::gscap::HD_MIN_PX_PER_ROW).ceil() as u32
}

/// [b62] The height host/frame.rs hands `gscap::set_hd_target` for the HUD pass's picture, `pic_h` pixels high, of shape `aspect`
/// (`sharp`: the HUD row is Sharp and no `RAC_HUD=original`): the picture's own height, or the least height that has the sharp HUD while
/// the square HUD acts on a picture too small for it (the Steam Deck's 1280 x 800 window, 1280 x 720: there the square HUD needs the
/// sharp HUD, review M1 / M2 of build 61). Also notes whether the picture is wider than 4:3 (the HUD shape row's grey).
/// [b63 N1] Forced only while the picture's height in the WINDOW (`win_h`: the shown size, engine `Gpu::win_size`) is small too: a render
/// scale below 100 % on a large window keeps the engine's own rule (the sharp HUD only from `HD_MIN_PX_PER_ROW` pixels per row). This
/// RAISES the engine default described in engine gscap/hd.rs (`HD_MIN_PX_PER_ROW`: "not worth it on a slow GPU") for R&C2 on small
/// windows with the square HUD (coordinator's decision, B63_PLAN.md: the Steam Deck gets the square HUD the user asked for; measured on
/// the dev PC only, 1280 x 800: frame median 3.00 vs 2.96 ms, p99 5.21 vs 4.71 ms; the Deck itself is not measured). HUD shape PS2 or
/// the Original HUD = no forcing (the player's way out).
/// [b64 B1] `pic_h` is the HUD PASS's picture (host/frame.rs: the window's while an upscaler runs, engine `Gpu::hud_height`, the render
/// size without), so an upscaler on a large window keeps the sharp HUD and the square HUD (build 63 gave it the render size: DLSS / FSR
/// Quality at 1080p lost both). Where the pass stays below the least height (a render scale on a large window) the HUD shape row is
/// greyed (`HD_FITS`). [b64 m4] `HD_MISS` restarts whenever no sharp HUD is expected.
pub fn hd_height(pic_h: u32, win_h: u32, aspect: f32, sharp: bool) -> u32 {
	WIDE.store(aspect > 4.0 / 3.0 * 1.01, Ordering::Relaxed);
	let rows = ROWS.load(Ordering::Relaxed);
	let o = crate::options::get();
	let h = hd_height_for(&o, pic_h, win_h, rows, aspect, sharp);
	let expect = sharp && h >= least_hd_h(rows);
	if !expect {
		HD_MISS.store(0, Ordering::Relaxed);
	}
	HD_EXPECT.store(expect, Ordering::Relaxed);
	HD_FITS.store(hd_fits(pic_h, win_h, rows), Ordering::Relaxed);
	h
}

/// [b64 B1] Whether the square HUD would get the sharp HUD for this HUD pass (`hd_height_for` with the square HUD on): the pass reaches
/// the least height or would be forced to it. Independent of the HUD shape value, so `hudshape=ps2` on a small window keeps the row
/// live (the player can switch back).
fn hd_fits(pic_h: u32, win_h: u32, rows: u32) -> bool {
	let least = least_hd_h(rows);
	pic_h >= least || win_h < least
}

fn hd_height_for(o: &PcOptions, pic_h: u32, win_h: u32, rows: u32, aspect: f32, sharp: bool) -> u32 {
	let least = least_hd_h(rows);
	if sharp && square_x(o, aspect) < 1.0 && pic_h < least && win_h < least {
		least
	} else {
		pic_h
	}
}

/// The overlay's and the sharp HUD's quads for the picture `rect` (x, y, w, h in window pixels) of shape `aspect` in a window `sw` x `sh`:
/// the boxes at the chosen position, scale and shape. None = the picture as the game draws it (nothing to move, a picture whose HUD runs
/// the boxes into the middle, a picture rect outside the window). [b64] Both bands (top boxes, bottom boxes).
pub fn quads(sw: f32, sh: f32, aspect: f32, rect: [f32; 4], o: &PcOptions) -> Option<(Vec<Quad>, Vec<Quad>)> {
	let (c, s, sx) = (corners(o), scale_pct(o) as f32 / 100.0, square_x(o, aspect));
	// Nothing to move: the 4:3 picture (or `hudshape=ps2`) at the default position and scale.
	if !c && s == 1.0 && sx == 1.0 {
		return None;
	}
	let info = INFO.lock().unwrap_or_else(|e| e.into_inner()).clone();
	// A cut found against a fade serves the square HUD at 100 % only.
	let soft_off = c || s != 1.0;
	let band = |b: &Band| -> Vec<Seg> { b.segs.clone().filter(|_| info.hd.is_none() || !(b.soft && soft_off)).unwrap_or_default() };
	let (top, bot) = (band(&info.top), band(&info.bot));
	if top.is_empty() && bot.is_empty() {
		return None;
	}
	let Some((hw, hh)) = info.hd else {
		// Original HUD: the HUD is in the overlay itself, with the world's effects: only Corners and a scale move it, never the square HUD.
		if !c && s == 1.0 {
			return None;
		}
		return Some((quads_tb(RETAIL_OV_TEX, sw, sh, rect, info.ov.0, info.ov.1, c, s, 1.0, &top, &bot)?, Vec::new()));
	};
	// Sharp HUD: the HUD is the sharp picture; the overlay holds only the effects (fire, glows), which are not HUD and stay in place.
	let hd = quads_tb(RETAIL_HD_TEX, sw, sh, rect, hw, hh, c, s, sx, &top, &bot)?;
	let plain = Quad { tex: RETAIL_OV_TEX, rect, uv: [0.0, 0.0, 1.0, 1.0], colour: [1.0; 4], angle: 0.0, corners: None };
	Some((vec![plain], hd))
}

#[cfg(test)]
#[path = "hud_layout_tests.rs"]
mod tests;
