//! [b79 P2] The script mods' keyboard and mouse in R&C2 (`omni.key` / `pressed` / `mouse` / `capture_mouse`), as R&C1's host feeds them
//! (`rac1/host/handler.rs`, `retail/worker/field_run.rs`). The engine's `omni::input` does the work; this file is the pack side:
//!
//! - `field()` (game thread, once per field, from `mods_omni::pad`): the snapshot of the window events since the previous field is
//!   taken (cursor mapped to the 4:3 picture) and published for the mods' host calls.
//! - `note_view()` (main thread, every redraw): the window size and the picture's aspect, which the mapping needs.
//! - `swallow()` (window_event): while a mod owns the mouse the game does not see presses / the wheel / the cursor; while a mod
//!   owns the keyboard (`take_input("keyboard")`, or `capture_mouse(true)` with the window focused: its screen is open) it sees no key press.
//! - `gate()` (poll_input_at): the keys and buttons the game's pad is built from. A key or button already held when the gate closed stays
//!   blocked until it is released, so closing the mod's screen with Esc does not press Start in the game (no stuck key, no stray press).
//! - `cursor_wanted()` (update_cursor): a mod that captured the mouse gets the cursor held and hidden while the window has the focus.
//!
//! With no mod loaded the engine's feeds are off (`ACTIVE`), `gate` returns the held set untouched and nothing here costs more than
//! a few atomic loads per field / redraw.

use rac_engine::omni::input as oi;
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

static VIEW_W: AtomicU32 = AtomicU32::new(1);
static VIEW_H: AtomicU32 = AtomicU32::new(1);
static VIEW_ASPECT: AtomicU32 = AtomicU32::new(0x3faa_aaab); // 4/3

/// The window's client size and the picture's aspect (every redraw, main thread).
pub fn note_view(w: u32, h: u32, aspect: f32) {
	VIEW_W.store(w.max(1), Relaxed);
	VIEW_H.store(h.max(1), Relaxed);
	VIEW_ASPECT.store(aspect.max(0.1).to_bits(), Relaxed);
}

/// Window pixels (fractions `fx`, `fy` of the client area) -> fractions of the picture (centred, black bars around it); the same maths
/// as `host/frame.rs picture_rect`.
pub fn to_picture(fx: f32, fy: f32, w: f32, h: f32, aspect: f32) -> [f32; 2] {
	let (pw, ph) = if w >= h * aspect { (h * aspect, h) } else { (w, w / aspect) };
	let (x0, y0) = ((w - pw) * 0.5, (h - ph) * 0.5);
	[(fx * w - x0) / pw.max(1.0), (fy * h - y0) / ph.max(1.0)]
}

/// Every window event, first thing in `window_event` (the mods see keys the modern pages take too).
pub fn note_window_event(e: &WindowEvent) {
	oi::note_window_event(e, (VIEW_W.load(Relaxed), VIEW_H.load(Relaxed)));
	if let WindowEvent::KeyboardInput { event, .. } = e {
		if let PhysicalKey::Code(k) = event.physical_key {
			let (pressed, repeat) = (event.state == ElementState::Pressed, event.repeat);
			if escape_step(&MODKEYS, k, pressed, repeat) && oi::capture_wanted() {
				// [b80 R m5] The player's way out of a mod screen that never lets go of the mouse.
				oi::capture_mouse(false);
				eprintln!("omni: Ctrl+Shift+Backspace: the mouse capture of a mod was released by the player");
			}
		}
	}
}

/// [b80 R m5] The escape: Ctrl + Shift + Backspace frees a mod's `capture_mouse(true)` (its screen then closes for the host: keys, mouse,
/// PC pages and the cursor work again). Handled before the swallow rule, so it works while the keyboard is closed to the game.
/// Bits of `MODKEYS`: 1 = Ctrl down, 2 = Shift down.
static MODKEYS: AtomicU32 = AtomicU32::new(0);

/// One key event: tracks Ctrl / Shift; true = the combo was just pressed (not an auto-repeat).
fn escape_step(mods: &AtomicU32, k: KeyCode, pressed: bool, repeat: bool) -> bool {
	let bit = match k {
		KeyCode::ControlLeft | KeyCode::ControlRight => 1,
		KeyCode::ShiftLeft | KeyCode::ShiftRight => 2,
		_ => 0,
	};
	if bit != 0 {
		if pressed {
			mods.fetch_or(bit, Relaxed);
		} else {
			mods.fetch_and(!bit, Relaxed);
		}
		return false;
	}
	k == KeyCode::Backspace && pressed && !repeat && mods.load(Relaxed) == 3
}

/// Raw mouse motion (`device_event`); true = a mod owns the mouse: the game's mouse look / Quick Select wheel stays out.
pub fn motion(dx: f64, dy: f64) -> bool {
	oi::note_mouse_motion(dx, dy);
	oi::mouse_owned()
}

/// The snapshot for the field about to run (game thread, before `omni::pad`).
pub fn field() {
	let (w, h) = (VIEW_W.load(Relaxed) as f32, VIEW_H.load(Relaxed) as f32);
	let a = f32::from_bits(VIEW_ASPECT.load(Relaxed));
	let mut snap = oi::take(|fx, fy| to_picture(fx, fy, w, h, a));
	apply_feed(&mut snap); // [b80 R] scripted runs: RAC2_INPUT_FEED `key:` entries reach the mods too
	oi::set_field(&snap);
}

/// [b80 R] The keys / mouse buttons the scripted feed (`RAC2_INPUT_FEED`, `pc_devfeed.rs`: `FROM-TO:key:NAME`, `fkey` = field-locked;
/// names like `KeyU`, `Escape`, `KeyQ`, `MouseLeft`) holds in the field being polled: `host.rs poll_input_at` stores them with
/// `note_feed`, `field()` ORs them into the mods' snapshot: held while the entry's range lasts, `pressed` on its first field. A real
/// keyboard is untouched; without a feed nothing is stored. The game's own pad reads the feed as before (host.rs `raw`), so a key
/// that the game binds (Escape = Start) still acts there.
static FEED_KEYS: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
static FEED_MOUSE: AtomicU32 = AtomicU32::new(0);
static FEED_PREV: Mutex<([u64; 4], u8)> = Mutex::new(([0; 4], 0));
static FEED_ANY: AtomicBool = AtomicBool::new(false);

/// The feed's inputs of the poll that is about to run a field (window thread, `poll_input_at`).
pub fn note_feed(fed: &[rac_engine::input::kbm::Input]) {
	use rac_engine::input::kbm::{Input, Mouse};
	if fed.is_empty() && !FEED_ANY.load(Relaxed) {
		return;
	}
	let (mut keys, mut mouse) = ([0u64; 4], 0u8);
	for i in fed {
		match i {
			Input::Key(k) => {
				if let Some(u) = oi::usage(*k) {
					keys[(u / 64) as usize] |= 1 << (u % 64);
				}
			}
			Input::Mouse(m) => {
				mouse |= match m {
					Mouse::Left => oi::MOUSE_LEFT,
					Mouse::Middle => oi::MOUSE_MIDDLE,
					Mouse::Right => oi::MOUSE_RIGHT,
					Mouse::Back => oi::MOUSE_BACK,
					Mouse::Forward => oi::MOUSE_FORWARD,
				}
			}
			Input::Wheel(_) => {}
		}
	}
	for (a, k) in FEED_KEYS.iter().zip(keys) {
		a.store(k, Relaxed);
	}
	FEED_MOUSE.store(mouse as u32, Relaxed);
	FEED_ANY.store(!fed.is_empty(), Relaxed);
}

fn apply_feed(s: &mut oi::InputSnap) {
	let mut p = FEED_PREV.lock().unwrap_or_else(|e| e.into_inner());
	if !FEED_ANY.load(Relaxed) && *p == ([0; 4], 0) {
		return;
	}
	let keys = [0, 1, 2, 3].map(|i| FEED_KEYS[i].load(Relaxed));
	feed_into(s, keys, FEED_MOUSE.load(Relaxed) as u8, &mut p);
}

/// The merge itself: `prev` = the feed's state at the previous field.
fn feed_into(s: &mut oi::InputSnap, keys: [u64; 4], mouse: u8, prev: &mut ([u64; 4], u8)) {
	for i in 0..4 {
		s.held[i] |= keys[i];
		s.pressed[i] |= keys[i] & !prev.0[i];
	}
	s.mouse_held |= mouse;
	s.mouse_pressed |= mouse & !prev.1;
	*prev = (keys, mouse);
}

/// [b79] A mod's own screen is up: it asked for the cursor (`capture_mouse(true)`, e.g. Arsenal Mastery 2016's grid). The PC pages step
/// aside meanwhile: `host/screens.rs step` draws none (their tab bar, site box and prompts lay over the mod's menu layer) and
/// `host/game.rs field_pad` hands the controller over without the PC menu filters (the pause root ate Circle and turned Left / Right
/// into Up / Down before the mod saw the report). The mod neutralises the report for the game itself. Always false without mods.
pub fn screen_held() -> bool {
	oi::capture_wanted()
}

/// The keyboard is closed to the game: a mod took it, or its screen holds the cursor (`capture_mouse(true)`) in the focused window.
pub fn keys_gated(focused: bool) -> bool {
	oi::keyboard_taken() || (oi::capture_wanted() && focused)
}

/// What a window event is, for the swallow rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
	KeyPress,
	/// Mouse press / wheel / cursor move (the engine's `swallows` set).
	MouseIn,
	Other,
}

pub fn kind(e: &WindowEvent) -> Kind {
	match e {
		WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => Kind::KeyPress,
		WindowEvent::MouseInput { state: ElementState::Pressed, .. } | WindowEvent::MouseWheel { .. } | WindowEvent::CursorMoved { .. } => Kind::MouseIn,
		_ => Kind::Other,
	}
}

/// The rule: releases and everything else always pass (so nothing sticks); a key press waits while the keyboard is closed to the game,
/// a mouse press / wheel / cursor move while a mod owns the mouse.
pub fn rule(k: Kind, keys_gated: bool, mouse_owned: bool) -> bool {
	match k {
		Kind::KeyPress => keys_gated,
		Kind::MouseIn => mouse_owned,
		Kind::Other => false,
	}
}

/// true = the game does not see this window event (called after `note_window_event`).
pub fn swallow(e: &WindowEvent, focused: bool) -> bool {
	let swallowed = rule(kind(e), keys_gated(focused), oi::mouse_owned());
	if let WindowEvent::KeyboardInput { event, .. } = e {
		if let PhysicalKey::Code(k) = event.physical_key {
			let mut s = SWALLOWED.lock().unwrap_or_else(|e| e.into_inner());
			return swallow_key(s.get_or_insert_with(HashSet::new), k, event.state == ElementState::Pressed, swallowed);
		}
	}
	swallowed
}

/// [b80 R m4] Keys whose press was swallowed and that are still down. Their OS auto-repeat presses stay swallowed after the gate opens
/// (the key that closes a mod's screen, Esc, would otherwise reach the game as a fresh press and pause it); the release clears them.
static SWALLOWED: Mutex<Option<HashSet<KeyCode>>> = Mutex::new(None);

fn swallow_key(set: &mut HashSet<KeyCode>, k: KeyCode, pressed: bool, rule_says: bool) -> bool {
	if !pressed {
		set.remove(&k);
		return false;
	}
	if rule_says {
		set.insert(k);
		return true;
	}
	set.contains(&k) // a repeat of a swallowed press
}

/// [b80 R m6] The controller twin of `Latch`: buttons held when a mod's screen closes stay out of the PC menu filters until let go
/// (`host/game.rs field_pad`). `screen`: a mod screen is up (the pad then passes as it is and is remembered); returns the pad for the
/// filters.
pub fn pad_latch(latch: &mut u16, screen: bool, b: u16) -> u16 {
	if screen {
		*latch = b;
		return b;
	}
	*latch &= b;
	b & !*latch
}

/// The cursor hold a mod's `capture_mouse(true)` asks for (hidden runs and window-shot runs never take it).
pub fn cursor_wanted(focused: bool, shots: bool, test_window: bool) -> bool {
	oi::capture_wanted() && focused && !shots && !test_window
}

/// After `update_cursor`: tells the engine whether the cursor is held (`omni.captured()`).
pub fn note_captured(grabbed: bool) {
	oi::note_captured(grabbed);
}

/// Held keys / buttons blocked since a gate closed on them.
#[derive(Default)]
pub struct Latch {
	keys: HashSet<KeyCode>,
	mouse: [bool; 5],
}

impl Latch {
	/// One poll. `kg` / `mg`: the keyboard / the mouse buttons are closed to the game. Gated: nothing is held, and what is held now is
	/// remembered. Open: what was remembered stays out until it is let go. Returns (keys, buttons, tapped input suppressed).
	pub fn step<'a>(&mut self, kg: bool, mg: bool, held: &'a HashSet<KeyCode>, mouse: [bool; 5]) -> (Cow<'a, HashSet<KeyCode>>, [bool; 5], bool) {
		let keys = if kg {
			self.keys.extend(held.iter().copied());
			Cow::Owned(HashSet::new())
		} else if self.keys.is_empty() {
			Cow::Borrowed(held)
		} else {
			self.keys.retain(|k| held.contains(k));
			if self.keys.is_empty() { Cow::Borrowed(held) } else { Cow::Owned(held.difference(&self.keys).copied().collect()) }
		};
		let mut m = mouse;
		for (i, b) in m.iter_mut().enumerate() {
			if mg {
				self.mouse[i] |= *b;
				*b = false;
			} else if self.mouse[i] {
				if *b { *b = false } else { self.mouse[i] = false }
			}
		}
		(keys, m, kg || mg)
	}
}

static LATCH: Mutex<Option<Latch>> = Mutex::new(None);

/// The keys and buttons the game's pad is built from this poll (`poll_input_at`).
pub fn gate<'a>(focused: bool, held: &'a HashSet<KeyCode>, mouse: [bool; 5]) -> (Cow<'a, HashSet<KeyCode>>, [bool; 5], bool) {
	let (kg, mg) = (keys_gated(focused), oi::mouse_owned());
	let mut g = LATCH.lock().unwrap_or_else(|e| e.into_inner());
	g.get_or_insert_with(Latch::default).step(kg, mg, held, mouse)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn set(k: &[KeyCode]) -> HashSet<KeyCode> {
		k.iter().copied().collect()
	}

	#[test]
	fn picture_mapping_centres_the_4_3_picture() {
		// 1920x1080 window, 4:3 picture = 1440 wide, bars 240 each side.
		let p = to_picture(0.5, 0.5, 1920.0, 1080.0, 4.0 / 3.0);
		assert!((p[0] - 0.5).abs() < 1e-5 && (p[1] - 0.5).abs() < 1e-5);
		let l = to_picture(240.0 / 1920.0, 0.0, 1920.0, 1080.0, 4.0 / 3.0);
		assert!(l[0].abs() < 1e-5 && l[1].abs() < 1e-5);
		let r = to_picture(1680.0 / 1920.0, 1.0, 1920.0, 1080.0, 4.0 / 3.0);
		assert!((r[0] - 1.0).abs() < 1e-5 && (r[1] - 1.0).abs() < 1e-5);
		// a tall window: bars above and below
		let t = to_picture(0.0, 0.5, 800.0, 1000.0, 4.0 / 3.0);
		assert!(t[0].abs() < 1e-5 && (t[1] - 0.5).abs() < 1e-5);
	}

	#[test]
	fn swallow_rule() {
		assert!(rule(Kind::KeyPress, true, false));
		assert!(!rule(Kind::KeyPress, false, true));
		assert!(rule(Kind::MouseIn, false, true));
		assert!(!rule(Kind::MouseIn, true, false));
		// releases and other events (focus, resize) always pass
		assert!(!rule(Kind::Other, true, true));
	}

	#[test]
	fn open_gate_passes_the_held_set_untouched() {
		let mut l = Latch::default();
		let h = set(&[KeyCode::KeyW]);
		let (k, m, off) = l.step(false, false, &h, [true, false, false, false, false]);
		assert!(matches!(k, Cow::Borrowed(_)) && k.contains(&KeyCode::KeyW));
		assert_eq!(m, [true, false, false, false, false]);
		assert!(!off);
	}

	#[test]
	fn closed_gate_hides_keys_and_a_key_held_across_the_close_stays_out_until_released() {
		let mut l = Latch::default();
		let mut h = set(&[KeyCode::Escape]);
		let (k, _, off) = l.step(true, false, &h, [false; 5]);
		assert!(k.is_empty() && off);
		// gate opens while Esc is still down: not given to the game
		let (k, _, _) = l.step(false, false, &h, [false; 5]);
		assert!(k.is_empty());
		// a different key is fine meanwhile
		h.insert(KeyCode::KeyW);
		let (k, _, _) = l.step(false, false, &h, [false; 5]);
		assert!(k.contains(&KeyCode::KeyW) && !k.contains(&KeyCode::Escape));
		// released, then pressed again: counts
		h.remove(&KeyCode::Escape);
		let (k, _, _) = l.step(false, false, &h, [false; 5]);
		assert!(!k.contains(&KeyCode::Escape));
		h.insert(KeyCode::Escape);
		let (k, _, _) = l.step(false, false, &h, [false; 5]);
		assert!(k.contains(&KeyCode::Escape));
	}

	#[test]
	fn mouse_button_held_across_the_close_waits_for_the_release() {
		let mut l = Latch::default();
		let none = set(&[]);
		let (_, m, _) = l.step(false, true, &none, [true, false, false, false, false]);
		assert_eq!(m, [false; 5]);
		let (_, m, _) = l.step(false, false, &none, [true, false, false, false, false]);
		assert_eq!(m, [false; 5]);
		let (_, m, _) = l.step(false, false, &none, [false; 5]);
		assert_eq!(m, [false; 5]);
		let (_, m, _) = l.step(false, false, &none, [true, false, false, false, false]);
		assert_eq!(m, [true, false, false, false, false]);
	}

	#[test]
	fn a_swallowed_press_keeps_its_repeats_out_until_released() {
		let mut s = HashSet::new();
		assert!(swallow_key(&mut s, KeyCode::Escape, true, true), "press while gated");
		assert!(swallow_key(&mut s, KeyCode::Escape, true, false), "auto-repeat after the gate opened");
		assert!(!swallow_key(&mut s, KeyCode::KeyW, true, false), "another key passes");
		assert!(!swallow_key(&mut s, KeyCode::Escape, false, false), "the release always passes");
		assert!(!swallow_key(&mut s, KeyCode::Escape, true, false), "a new press after the release counts");
	}

	#[test]
	fn pad_latch_holds_buttons_across_the_close_until_let_go() {
		let mut l = 0u16;
		assert_eq!(pad_latch(&mut l, true, 0x20), 0x20, "screen up: as it is");
		assert_eq!(pad_latch(&mut l, false, 0x20 | 0x40), 0x40, "a button still held after the close is hidden");
		assert_eq!(pad_latch(&mut l, false, 0x40), 0x40);
		assert_eq!(pad_latch(&mut l, false, 0), 0);
		assert_eq!(pad_latch(&mut l, false, 0x20), 0x20, "pressed again after the release");
	}

	#[test]
	fn escape_combo_needs_ctrl_and_shift_and_ignores_repeats() {
		let m = AtomicU32::new(0);
		assert!(!escape_step(&m, KeyCode::Backspace, true, false));
		assert!(!escape_step(&m, KeyCode::ControlLeft, true, false));
		assert!(!escape_step(&m, KeyCode::Backspace, true, false), "Ctrl alone");
		assert!(!escape_step(&m, KeyCode::ShiftRight, true, false));
		assert!(escape_step(&m, KeyCode::Backspace, true, false));
		assert!(!escape_step(&m, KeyCode::Backspace, true, true), "auto-repeat");
		assert!(!escape_step(&m, KeyCode::ShiftRight, false, false));
		assert!(!escape_step(&m, KeyCode::Backspace, true, false), "Shift let go");
	}

	#[test]
	fn the_feed_holds_for_its_range_and_presses_on_the_first_field() {
		let mut p = ([0u64; 4], 0u8);
		let key = [1u64 << 24, 0, 0, 0]; // KeyU = HID usage 24
		let mut s = oi::InputSnap::NEUTRAL;
		feed_into(&mut s, key, 0, &mut p);
		assert_eq!((s.held[0], s.pressed[0]), (1 << 24, 1 << 24));
		let mut s = oi::InputSnap::NEUTRAL;
		feed_into(&mut s, key, 0, &mut p);
		assert_eq!((s.held[0], s.pressed[0]), (1 << 24, 0), "still held, not pressed again");
		let mut s = oi::InputSnap::NEUTRAL;
		feed_into(&mut s, [0; 4], 0, &mut p);
		assert_eq!((s.held[0], s.pressed[0]), (0, 0));
		let mut s = oi::InputSnap::NEUTRAL;
		feed_into(&mut s, [0; 4], oi::MOUSE_LEFT, &mut p);
		assert_eq!((s.mouse_held, s.mouse_pressed), (1, 1));
	}

	#[test]
	fn focus_loss_clears_what_the_latch_remembers() {
		// the host clears `held` on focus loss: the latch drops its memory at the next open poll
		let mut l = Latch::default();
		let h = set(&[KeyCode::Enter]);
		l.step(true, false, &h, [false; 5]);
		let none = set(&[]);
		let (k, _, _) = l.step(false, false, &none, [false; 5]);
		assert!(k.is_empty());
		let (k, _, _) = l.step(false, false, &h, [false; 5]);
		assert!(k.contains(&KeyCode::Enter));
	}
}
