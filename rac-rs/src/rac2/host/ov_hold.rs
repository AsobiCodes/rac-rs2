//! The effects under a frozen-screen menu (round 3 batch 4, issues 3 / 14 / 15: "in the pause menu the glass is not visible at all").
//! Everything the native world does not draw itself (ship glass, glows, pickups' sprites, fire) reaches the picture through the GS
//! overlay's effects plane. A pause or title menu is drawn by the game over the picture it froze (engine `gsfull/grab.rs`): the world
//! is held by `freeze.rs`, but the field's effects plane is empty (the game runs no 3D then; with the sharp HUD the menu is in
//! `Frame::hd`, not in `rgba`), so the glass and the glows vanished while the world stayed. Here the last live effects plane (texels and
//! depth) is kept and shown again under the menu until the run ends: the retail frozen picture has them too.
//! Not used when the sharp HUD is off (`hd` None): the menu is then in the plane itself.

mod screen;

use super::frame;
use rac_engine::gsfull::ovl_pipe::Frame;
use rac_engine::viewer::Gpu;

/// The last live overlay plane: size, texels (the engine's transmission alpha) and the effects' view depth.
struct Plane {
	w: u32,
	h: u32,
	px: Vec<[u8; 4]>,
	depth: Vec<f32>,
}

/// [b63 N2] What `note_due` keys a read picture on: plane size, sharp HUD size, content number, `hud_layout::note_key`.
type Noted = (u32, u32, u32, u32, u64, u32);

#[derive(Default)]
pub(super) struct Held {
	plane: Option<Plane>,
	/// [b55 N2] The sharp HUD picture the engine's texture holds now (size and texels): a picture equal to it is not written again.
	/// [b56 P2] With a content number (`Hd::seq`, stamped on the capture thread) only the size and the number are kept (no texels).
	hd_sent: Option<(u32, u32, Vec<[u8; 4]>)>,
	hd_sent_gen: u64,
	/// [b56 P2] (w, h, sharp HUD size and content number) of the last picture `hud_layout::note_frame` read (`note_due`);
	/// [b63 N2] + `hud_layout::note_key` (the options its result depends on).
	noted: Option<Noted>,
}

/// [b88 X] `RAC2_BOOSTTEST=1` (find-out switch, read once): every overlay frame with a depth gets a boost plane of 3 x on the left half
/// of the picture, to see the window's boost draws apart from the GS side.
fn boost_test(f: &Frame) -> Option<Vec<u8>> {
	static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	if !*ON.get_or_init(|| std::env::var_os("RAC2_BOOSTTEST").is_some()) || !f.overlay || f.depth.is_empty() {
		return None;
	}
	Some((0..f.w * f.h).map(|i| if i % f.w.max(1) < f.w / 2 { 255 } else { 0 }).collect())
}

/// [b88 X] `RAC2_BOOSTLOG=1`: per shown frame the boost plane sent and what the window kept (`Gpu::retail_overlay_boost_state`).
#[cold]
fn boost_log(g: &Gpu, f: &Frame, b: &[u8], depth: &[f32]) {
	let (nz, hi, mx) = b.iter().fold((0usize, 0usize, 0u8), |(n, h, m), &x| (n + (x != 0) as usize, h + (x > 127) as usize, m.max(x)));
	let pinned = depth.iter().zip(&f.depth).filter(|(a, b)| a != b).count();
	eprintln!("boostlog show: field {} {}x{} overlay {} frozen {} depth {} pinned {pinned} boost {} nz {nz} >127 {hi} max {mx} -> {:?}", f.field, f.w, f.h, f.overlay, f.frozen, f.depth.len(), b.len(), g.retail_overlay_boost_state());
}

/// [b88 X] `RAC2_BOOSTDUMP=a-b` (find-out switch, read once): for the fields a..=b the overlay planes as the window gets them, once per
/// field, into `RAC_PLAYER_DIR` (else the working folder): `bd<field>_boost.pgm` (the boost byte), `bd<field>_t.pgm` (255 - the plane's
/// alpha = the see-through share T up to 255), `bd<field>_rgb.ppm` (the premultiplied colour), `bd<field>_depth.f32` (raw view depths).
#[cold]
fn boost_dump(f: &Frame, px: &[[u8; 4]], boost: &[u8], depth: &[f32]) {
	static CFG: std::sync::OnceLock<Option<(u32, u32, std::path::PathBuf)>> = std::sync::OnceLock::new();
	static LAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
	let Some((a, b, dir)) = CFG.get_or_init(|| {
		let v = std::env::var("RAC2_BOOSTDUMP").ok()?;
		let (a, b) = v.split_once('-').unwrap_or((&v, &v));
		let dir = std::env::var_os("RAC_PLAYER_DIR").map_or_else(|| std::path::PathBuf::from("."), std::path::PathBuf::from);
		Some((a.trim().parse().ok()?, b.trim().parse().ok()?, dir))
	}) else {
		return;
	};
	let field = f.field as u32;
	if field < *a || field > *b || LAST.swap(field, std::sync::atomic::Ordering::Relaxed) == field {
		return;
	}
	let n = (f.w * f.h) as usize;
	let pgm = |name: &str, magic: &str, data: &[u8]| {
		let mut o = format!("{magic}\n{} {}\n255\n", f.w, f.h).into_bytes();
		o.extend_from_slice(data);
		let _ = std::fs::write(dir.join(format!("bd{field}_{name}")), o);
	};
	let zeros = vec![0u8; n];
	pgm("boost.pgm", "P5", if boost.len() == n { boost } else { &zeros });
	pgm("t.pgm", "P5", &px.iter().take(n).map(|p| 255 - p[3]).collect::<Vec<_>>());
	pgm("rgb.ppm", "P6", &px.iter().take(n).flat_map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>());
	let _ = std::fs::write(dir.join(format!("bd{field}_depth.f32")), depth.iter().flat_map(|d| d.to_le_bytes()).collect::<Vec<_>>());
}

/// [b108 F2] `RAC2_HD_OWN=0` (A/B switch, read once): the sharp HUD is copied into the deferred list as before build 108.
fn hd_own() -> bool {
	static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*ON.get_or_init(|| std::env::var("RAC2_HD_OWN").map_or(true, |v| v != "0"))
}

/// Is this frame a menu over a frozen picture whose effects plane the host can replace by the held one?
pub(super) fn holds(f: &Frame, have: bool) -> bool {
	have && f.frozen && f.overlay && f.hd.is_some()
}

/// [b55 N2] Is `h` what the engine's sharp HUD texture already holds (`sent`; `up` = the engine has such a texture)?
/// [b56 P2] `sent_gen`: the content number of the sent picture (0 = none): equal non-zero numbers decide without the texels.
fn same_hd(sent: Option<&(u32, u32, Vec<[u8; 4]>)>, sent_gen: u64, up: bool, h: &rac_engine::gscap::Hd) -> bool {
	if h.seq != 0 {
		return up && sent_gen == h.seq && sent.is_some_and(|(w, r, _)| (*w, *r) == (h.w, h.rows));
	}
	up && sent.is_some_and(|(w, r, px)| (*w, *r) == (h.w, h.rows) && px[..] == h.rgba[..])
}

/// [b56 P2] Does `hud_layout::note_frame` have to read `f` (`noted` = what the last read picture was)? Not when the sharp HUD it reads
/// is the same content (non-zero number) at the same sizes: its result would be the same. Without a sharp HUD it reads `rgba`: always.
/// [b63 N2] `lkey` (`hud_layout::note_key`: Corners, scale, shape, picture shape) is part of the key: an option changed over a still
/// picture (Corners off in the pause) reads it again (review N2 of build 62: the soft cut stayed refused until the HUD changed).
fn note_due(noted: Option<Noted>, f: &Frame, lkey: u32) -> (bool, Option<Noted>) {
	let key = f.hd.as_ref().filter(|h| h.seq != 0).map(|h| (f.w, f.h, h.w, h.rows, h.seq, lkey));
	(key.is_none() || key != noted, key)
}

impl Held {
	/// Hands the frame's picture to the engine: a frozen menu field shows the held effects plane (and its own sharp HUD), any other
	/// field its own plane, which becomes the held one when it is a live overlay field with a sharp HUD.
	/// [b55 N2] `Gpu::set_retail_hd` only when the picture differs from the one the texture holds (6.5 MB at 1440p: its staging copy was
	/// the `pick` spans of 5-35 ms in the user's record of build 52; a still HUD costs one memcmp instead). The texture is rewritten
	/// whenever the engine dropped it (`has_retail_hd`) or the size changed.
	/// [b108 F2] A stamped picture (`seq` != 0) hands its buffer over (`Gpu::set_retail_hd_owned`: no 14.7 MB copy into the deferred
	/// list at 1440p); `h.rgba` is then empty (nothing reads it after `show`: the frame goes to `ov_drop`). Unstamped: copied as before.
	fn send_hd(&mut self, g: &mut Gpu, h: &mut rac_engine::gscap::Hd) {
		let _s = rac_engine::viewer::profile::span("pk_hd");
		if same_hd(self.hd_sent.as_ref(), self.hd_sent_gen, g.has_retail_hd(), h) {
			return;
		}
		let sw = rac_engine::viewer::profile::span("pk_hdw"); // [b56 P2] only a changed picture is written
		if h.seq != 0 && hd_own() {
			g.set_retail_hd_owned(h.w, h.rows, std::mem::take(&mut h.rgba));
		} else {
			g.set_retail_hd(h.w, h.rows, &h.rgba);
		}
		drop(sw);
		self.hd_sent_gen = h.seq;
		if h.seq != 0 {
			// [b56 P2] The number stands for the texels: no 11 MB copy per changed picture.
			self.hd_sent = Some((h.w, h.rows, Vec::new()));
			return;
		}
		match &mut self.hd_sent {
			Some((w, r, px)) => {
				(*w, *r) = (h.w, h.rows);
				px.clone_from(&h.rgba);
			}
			none => *none = Some((h.w, h.rows, h.rgba.clone())),
		}
	}

	/// [b56 P2] Whether `hud_layout::note_frame` must read this picture (see `note_due`); remembers it as read. `acts`: the layout acts on
	/// this picture ([b62] `hud_layout::acts_now`).
	pub(super) fn note_due(&mut self, f: &Frame, acts: bool, lkey: u32) -> bool {
		// [b57 G m4] While the layout is inactive `note_frame` reads nothing: the picture is not marked read, so switching HUD Corners / scale on reads the next one.
		if !acts {
			self.noted = None;
			return false;
		}
		let (due, key) = note_due(self.noted, f, lkey);
		self.noted = key;
		due
	}

	/// [b108 F2] `f` is mutable: a stamped sharp HUD's texels are handed to the engine (`send_hd`), so `f.hd`'s `rgba` may be empty after.
	pub(super) fn show(&mut self, g: &mut Gpu, f: &mut Frame) {
		if holds(f, self.plane.is_some()) {
			let p = self.plane.as_ref().unwrap();
			g.set_retail_overlay(p.w, p.h, &p.px, Default::default(), false);
			g.set_retail_overlay_depth(p.w, p.h, Some(&p.depth[..]).filter(|d| !d.is_empty()));
			if let Some(h) = &mut f.hd {
				self.send_hd(g, h);
			}
			return;
		}
		let sp = rac_engine::viewer::profile::span("pk_ovl"); // [b56 P2] the effects plane and its depth
		let px = frame::px(f);
		g.set_retail_overlay(f.w, f.h, &px, Default::default(), false);
		// [b77 X] A flash / fade over the whole picture keeps its place under frame smoothing (screen.rs).
		let depth = screen::pin(f.w, f.h, &f.depth);
		g.set_retail_overlay_depth(f.w, f.h, Some(&depth[..]).filter(|d| f.overlay && !d.is_empty()));
		// [b86 X] The share above the whole picture of a brightening effect (explosion disc); the held-plane path above has none (the depth call clears it).
		let test = boost_test(f);
		let boost = test.as_deref().unwrap_or(&f.boost[..]);
		g.set_retail_overlay_boost(f.w, f.h, Some(boost).filter(|b| f.overlay && !b.is_empty()));
		if rac_engine::gsfull::gs_raster::boost_log() {
			boost_log(g, f, boost, &depth);
			boost_dump(f, &px, boost, &depth);
		}
		drop(sp);
		match &mut f.hd {
			Some(h) => self.send_hd(g, h),
			None => {
				g.clear_retail_hd();
				self.hd_sent = None;
				self.hd_sent_gen = 0;
			}
		}
		let _sp = rac_engine::viewer::profile::span("pk_plane"); // [b56 P2]
		if f.overlay && f.hd.is_some() && !f.frozen {
			self.plane = Some(Plane { w: f.w, h: f.h, px, depth: depth.into_owned() });
		} else if !f.overlay {
			self.plane = None;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn frame(overlay: bool, frozen: bool, hd: bool) -> Frame {
		Frame { field: 0, w: 2, h: 2, rgba: vec![0; 16], overlay, depth: Vec::new(), boost: Vec::new(), hd: hd.then(|| rac_engine::gscap::Hd { w: 1, rows: 1, rgba: vec![[0; 4]], seq: 0 }), frozen, no_world: false, layers: Vec::new() }
	}

	#[test]
	fn a_sharp_hud_equal_to_the_sent_one_is_not_written_again() {
		let h = rac_engine::gscap::Hd { w: 1, rows: 2, rgba: vec![[1, 2, 3, 4], [5, 6, 7, 8]], seq: 0 };
		let sent = (1, 2, h.rgba.clone());
		assert!(same_hd(Some(&sent), 0, true, &h));
		assert!(!same_hd(Some(&sent), 0, false, &h), "the engine dropped its texture");
		assert!(!same_hd(None, 0, true, &h));
		let mut other = rac_engine::gscap::Hd { w: 1, rows: 2, rgba: h.rgba.clone(), seq: 0 };
		other.rgba[1][3] = 9;
		assert!(!same_hd(Some(&sent), 0, true, &other));
		let wider = rac_engine::gscap::Hd { w: 2, rows: 1, rgba: h.rgba.clone(), seq: 0 };
		assert!(!same_hd(Some(&sent), 0, true, &wider));
	}

	#[test]
	fn a_content_number_decides_without_the_texels() {
		// [b56 P2] Stamped pictures: the number and the size decide; the kept texels are not looked at (none are kept).
		let h = rac_engine::gscap::Hd { w: 1, rows: 2, rgba: vec![[1, 2, 3, 4], [5, 6, 7, 8]], seq: 7 };
		let sent = (1, 2, Vec::new());
		assert!(same_hd(Some(&sent), 7, true, &h));
		assert!(!same_hd(Some(&sent), 6, true, &h), "another content");
		assert!(!same_hd(Some(&sent), 7, false, &h), "the engine dropped its texture");
		assert!(!same_hd(Some(&(2, 1, Vec::new())), 7, true, &h), "another size");
		assert!(!same_hd(None, 7, true, &h));
	}

	#[test]
	fn the_hud_layout_reads_a_picture_again_only_when_its_sharp_hud_changed() {
		let mut f = frame(true, false, true);
		f.hd.as_mut().unwrap().seq = 3;
		let (due, key) = note_due(None, &f, 0);
		assert!(due);
		assert_eq!(note_due(key, &f, 0), (false, key));
		assert!(note_due(key, &f, 1).0, "[b63 N2] an option changed over the same picture");
		f.hd.as_mut().unwrap().seq = 4;
		assert!(note_due(key, &f, 0).0, "new content");
		let mut g = frame(true, false, true);
		g.hd.as_mut().unwrap().seq = 3;
		g.w = 3;
		assert!(note_due(key, &g, 0).0, "another plane size");
		assert!(note_due(key, &frame(true, false, false), 0).0, "no sharp HUD: the plane is read");
		assert!(note_due(key, &frame(true, false, true), 0).0, "not stamped: read");
	}

	#[test]
	fn only_a_frozen_overlay_field_with_a_sharp_hud_takes_the_held_plane() {
		assert!(holds(&frame(true, true, true), true));
		assert!(!holds(&frame(true, true, true), false), "nothing held yet");
		assert!(!holds(&frame(true, false, true), true), "a live field shows its own effects");
		assert!(!holds(&frame(true, true, false), true), "without the sharp HUD the menu is in the plane");
		assert!(!holds(&frame(false, true, true), true), "a whole picture (title, load) is not an overlay");
	}
}
