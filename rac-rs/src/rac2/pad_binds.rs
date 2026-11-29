//! [PC] Controller remap on the Controls tab (b45 P6, sweep C16; R&C1 `modern_menu/pause_keys.rs` `view_pad`, engine `kbm` pad slots,
//! design `V051_PAD_DESIGN.md`). A "Show" row at the top of the tab switches the bind rows between the keyboard + mouse view
//! (`pc_controls.rs`) and the controller view: each row then names the (up to two) controller buttons of its action, Enter / a click
//! waits for the next controller button (`kbm::Cap::Pad`, polled in host.rs `poll_input`), Shift+Backspace clears one. Only actions with a
//! controller slot (`ActionDef::pad_ok`: the 16 buttons) can be bound; the sticks and the PC rows say "Keyboard only". The default is
//! the PS2-identical layout, and menus ALWAYS read the default layout (`menu_binds`), so a remap cannot lock the player out of a menu.
//! Saved by `pc_controls::tick` as the options file's `gamepad=` line (engine `kbm::take_changes`).
use crate::modern_rows::row;
use rac_engine::input::binds::{pad_buttons, DEFAULT_PAD, PHYS};
use rac_engine::input::pad::PadState;
use rac_engine::input::kbm::{self, Binds, Cap};
use rac_engine::ui::{Cost, RowKind, UiRow, T5};
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 keyboard + mouse, 1 controller (the Controls tab's Show row).
static VIEW: AtomicU8 = AtomicU8::new(0);

pub fn view_pad() -> bool {
	VIEW.load(Ordering::Relaxed) == 1
}

pub fn set_view(v: i32) {
	VIEW.store(v.clamp(0, 1) as u8, Ordering::Relaxed);
}

const OPTIONS: &[T5] = &[
	["Keyboard and mouse", "Clavier et souris", "Tastatur und Maus", "Teclado y rat\u{f3}n", "Tastiera e mouse"],
	["Controller", "Manette", "Controller", "Mando", "Controller"],
];
const VIEW_DESC: T5 = [
	"Which device the rows below show and change. The controller keeps the PS2 layout unless you change it; menus always use the standard layout.",
	"Quel p\u{e9}riph\u{e9}rique les lignes ci-dessous montrent et modifient. La manette garde la disposition PS2 sauf changement ; les menus utilisent toujours la disposition standard.",
	"Welches Ger\u{e4}t die Zeilen unten zeigen und \u{e4}ndern. Der Controller beh\u{e4}lt das PS2-Layout, bis du es \u{e4}nderst; Men\u{fc}s nutzen immer das Standardlayout.",
	"Qu\u{e9} dispositivo muestran y cambian las filas de abajo. El mando conserva la distribuci\u{f3}n de PS2 salvo cambio; los men\u{fa}s usan siempre la est\u{e1}ndar.",
	"Quale dispositivo mostrano e cambiano le righe sotto. Il controller mantiene il layout PS2 salvo modifiche; i menu usano sempre quello standard.",
];
pub static VIEW_ROWS: [UiRow; 1] = [row("bind_view", RowKind::Choice, ["Show", "Afficher", "Anzeigen", "Mostrar", "Mostra"], VIEW_DESC, OPTIONS, 0, Cost::None, None)];
pub const S_VIEW: T5 = ["View", "Vue", "Ansicht", "Vista", "Vista"];

const RESET_PAD_LABEL: T5 = ["Reset controller", "R\u{e9}initialiser la manette", "Controller zur\u{fc}cksetzen", "Restaurar mando", "Ripristina controller"];
const RESET_PAD_DESC: T5 = [
	"Puts every controller button back to the PS2 layout.",
	"Remet tous les boutons de la manette sur la disposition PS2.",
	"Setzt alle Controllerkn\u{f6}pfe auf das PS2-Layout zur\u{fc}ck.",
	"Devuelve todos los botones del mando a la distribuci\u{f3}n de PS2.",
	"Riporta tutti i pulsanti del controller al layout PS2.",
];
pub const RESET_PAD: UiRow = row("bind_reset_pad", RowKind::Bind, RESET_PAD_LABEL, RESET_PAD_DESC, &[], 0, Cost::None, None);

const PRESS_PAD: T5 = ["Press a button", "Appuyez sur un bouton", "Knopf dr\u{fc}cken", "Pulsa un bot\u{f3}n", "Premi un pulsante"];
pub(super) const KEYBOARD_ONLY: T5 = ["Keyboard only", "Clavier seul", "Nur Tastatur", "Solo teclado", "Solo tastiera"];
const REFUSED: T5 = [
	"Pause must keep one button",
	"Pause doit garder un bouton",
	"Pause muss einen Knopf behalten",
	"Pausa debe conservar un bot\u{f3}n",
	"Pausa deve mantenere un pulsante",
];

/// A controller button as the row shows it: the Xbox name and the PS2 name ("A (Cross)").
pub fn button_name(p: u8) -> String {
	let (_, _, x, ps) = PHYS[p as usize % PHYS.len()];
	if x == ps { x.to_string() } else { format!("{x} ({ps})") }
}

fn n(p: Option<u8>) -> String {
	p.map_or("-".to_string(), button_name)
}

/// The text of action `a`'s row in the controller view; `waiting`/`refused`: the capture prompt / refusal is up.
pub fn text(a: usize, lang: usize, refused: bool) -> String {
	let l = lang.min(4);
	let t = kbm::table();
	if a >= t.actions.len() || !t.actions[a].pad_ok {
		return KEYBOARD_ONLY[l].to_string();
	}
	if matches!(kbm::capture_state(), Cap::Pad(x, _) if x == a) {
		return PRESS_PAD[l].to_string();
	}
	if refused {
		return REFUSED[l].to_string();
	}
	slots(kbm::binds().1[a])
}

pub fn slots(pair: [Option<u8>; 2]) -> String {
	format!("{} / {}", n(pair[0]), n(pair[1]))
}

/// `Pack::ui` `set` of a Bind row in the controller view: 1 / 2 wait for a button for slot 1 / 2, 3 clears. Returns Some(refused)
/// when handled (a refusal = the clear was not allowed).
pub fn act(a: usize, v: i32) -> Option<bool> {
	let t = kbm::table();
	if a >= t.actions.len() || !t.actions[a].pad_ok {
		return Some(false);
	}
	match v {
		1 | 2 => {
			kbm::capture_begin(Cap::Pad(a, v as usize - 1));
			Some(false)
		}
		3 => {
			let b = kbm::binds();
			let slot = if b.1[a][1].is_some() { 1 } else { 0 };
			Some(!kbm::clear_pad(a, slot))
		}
		_ => Some(false),
	}
}

/// The layout the controller gets this field: the player's remap in play, the standard one in menus (R&C1 `prompts.rs`).
pub fn game_binds(menu: bool) -> Binds {
	if menu { Binds::defaults(kbm::table()) } else { kbm::binds() }
}

/// Owned by the window's input poll. Only the filtered sample is published to the UI and the game,
/// so either can sample it repeatedly without replaying a press that completed capture.
#[derive(Default)]
pub struct CapturePad {
	previous: u32,
	consumed: u32,
	sticks: [bool; 2],
	previous_sticks: [bool; 2],
	page_buttons: u32,
}

impl CapturePad {
	/// In live play the page reads a separate pad. Never publish its held buttons to the game thread:
	/// it may first sample the Back press after the window has already closed the page.
	pub fn game_buttons(&mut self, phys: u32, page_owns_pad: bool) -> u32 {
		self.page_buttons = if page_owns_pad { phys } else { self.page_buttons & phys };
		phys & !self.page_buttons
	}

	pub fn filter(&mut self, sample: Option<(PadState, u32)>) -> Option<(PadState, u32)> {
		let (mut pad, phys) = sample.unwrap_or((PadState::IDLE, 0));
		// Escape can end capture between the opener's frame and our first capture poll.
		// Keep anything already held then; a genuinely new input after cancellation still works.
		if kbm::capture_ended() {
			self.consumed |= self.previous;
			for (held, previous) in self.sticks.iter_mut().zip(self.previous_sticks) {
				*held |= previous;
			}
		}
		let fresh = phys & !self.previous;
		self.previous = phys;
		let capture = kbm::capture_state();
		let waiting = capture != Cap::Idle;
		if waiting {
			self.consumed = phys;
			if fresh != 0 && matches!(capture, Cap::Pad(..)) {
				kbm::capture_pad_edges(fresh);
			}
		} else {
			self.consumed &= phys;
		}
		for (i, stick) in pad.sticks.chunks_exact_mut(2).enumerate() {
			self.previous_sticks[i] = stick != [0x80, 0x80];
			let held = &mut self.sticks[i];
			*held = (waiting || *held) && self.previous_sticks[i];
			if *held { stick.fill(0x80); }
		}
		pad.buttons &= !pad_buttons(self.consumed, &DEFAULT_PAD);
		sample.map(|_| (pad, phys & !self.consumed))
	}
}

#[cfg(test)]
pub(super) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
	use super::*;

	use rac_engine::ui::{font::FontMeasure, menu_host, Outcome, Ui, UiKey};

	fn report(pad: &mut CapturePad, phys: u32) -> rac_engine::ui::PadSample {
		let buttons = pad_buttons(phys, &DEFAULT_PAD);
		let (p, _) = pad.filter(Some((PadState { buttons, ..PadState::IDLE }, phys))).unwrap();
		menu_host::pad_sample(p.buttons, p.sticks)
	}

	#[test]
	fn captured_buttons_never_reach_the_page_even_when_display_frames_are_skipped() {
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		let a = kbm::table().index("wrench").unwrap();
		let mut ui = Ui::new(crate::modern_menu::menu(), 0, Box::new(FontMeasure));
		let cross = PHYS[0].1;
		set_view(1);
		for (index, &(_, physical, _, _)) in PHYS.iter().enumerate() {
			let mut pad = CapturePad::default();
			ui.begin(false, Some("controls"));
			ui.model.focus_to(ui.model.row_index("bind_wrench").unwrap());
			ui.pad(report(&mut pad, cross), 0);
			let changes = ui.take_changes();
			assert_eq!(changes.len(), 1);
			assert_eq!((changes[0].id, changes[0].value), ("bind_wrench", 1));
			assert!(crate::pc_controls::act(changes[0].id, changes[0].value));
			kbm::take_changes();
			ui.pad(report(&mut pad, cross), 1);
			assert!(kbm::capturing(), "the opener is still down");
			assert!(kbm::take_changes().is_none());
			report(&mut pad, 0); // release between display frames
			let captured = report(&mut pad, physical);
			assert!(!kbm::capturing());
			assert_eq!(kbm::binds().1[a][0], Some(index as u8));
			let (_, saved) = kbm::take_changes().expect("captured binding queued for the options file");
			assert_eq!(kbm::padfile::from_text(kbm::table(), saved.as_deref().unwrap_or(""))[a][0], Some(index as u8));
			for t in [20, 500] {
				assert_eq!(ui.pad(captured, t), Outcome::Stay);
				assert_eq!(ui.pad(report(&mut pad, physical), t), Outcome::Stay);
				ui.tick(t);
				assert!(ui.take_changes().is_empty());
				assert_eq!(ui.model.rows[ui.model.focus].row.id, "bind_wrench");
				assert!(!ui.model.peek);
			}
			ui.pad(report(&mut pad, 0), 501);
			// Y peeks and returns; B exits from the same action row on the first fresh press.
			for (t, expected) in [(502, true), (504, false)] {
				assert_eq!(ui.pad(report(&mut pad, PHYS[3].1), t), Outcome::Stay);
				assert_eq!(ui.model.peek, expected);
				ui.pad(report(&mut pad, 0), t + 1);
			}
			assert_eq!(ui.pad(report(&mut pad, PHYS[1].1), 506), Outcome::Close);
		}
		set_view(0);
		kbm::reset_pad();
	}

	#[test]
	fn held_chord_and_stick_stay_consumed_after_capture_cancel_and_timeout() {
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		let a = kbm::table().index("jump").unwrap();
		let mut pad = CapturePad::default();
		let cross = PHYS[0].1;
		let square = PHYS[2].1;
		report(&mut pad, cross);
		act(a, 1);
		let held = PadState { buttons: pad_buttons(cross | square, &DEFAULT_PAD), sticks: [128, 128, 255, 128] };
		for _ in 0..2 {
			assert_eq!(pad.filter(Some((held, cross | square))), Some((PadState::IDLE, 0)));
		}
		assert_eq!(kbm::binds().1[a][0], Some(2), "first poll after open accepts a different fresh button");
		assert_eq!(report(&mut pad, square | PHYS[1].1).buttons, pad_buttons(PHYS[1].1, &DEFAULT_PAD));
		for timeout in [false, true] {
			set_view(1);
			crate::pc_controls::act("bind_jump", 1);
			report(&mut pad, square);
			if timeout {
				for _ in 0..=kbm::CAP_FIELDS { report(&mut pad, square); }
				assert!(kbm::capturing(), "display polls are not a timeout clock");
				crate::pc_controls::expire_capture(std::time::Instant::now() + std::time::Duration::from_secs(9));
			} else {
				kbm::capture_poll(&[kbm::Input::Key(winit::keyboard::KeyCode::Escape)], 0);
			}
			assert!(!kbm::capturing());
			assert_eq!(report(&mut pad, square).buttons, 0);
			assert_eq!(kbm::binds().1[a][0], Some(2));
		}
		set_view(0);
		assert!(pad.filter(None).is_none());
		assert_ne!(report(&mut pad, square).buttons, 0);
	}

	#[test]
	fn cancelling_before_the_next_poll_keeps_only_the_opener_and_held_stick() {
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		let mut pad = CapturePad::default();
		let held = PadState { buttons: pad_buttons(PHYS[0].1, &DEFAULT_PAD), sticks: [128, 128, 128, 0] };
		pad.filter(Some((held, PHYS[0].1)));
		act(kbm::table().index("wrench").unwrap(), 1);
		kbm::capture_cancel(); // Escape before another physical poll
		let b = PHYS[1].1;
		let chord = PHYS[0].1 | b;
		let (visible, allowed) = pad.filter(Some((PadState { buttons: pad_buttons(chord, &DEFAULT_PAD), ..held }, chord))).unwrap();
		assert_eq!(allowed, b);
		assert_eq!(visible, PadState { buttons: pad_buttons(b, &DEFAULT_PAD), ..PadState::IDLE });
		report(&mut pad, 0);
		assert_ne!(report(&mut pad, PHYS[0].1).buttons, 0);
	}

	#[test]
	fn a_pending_slot_capture_stops_menu_repeats_and_chord_shortcuts() {
		let mut ui = Ui::new(crate::modern_menu::menu(), 0, Box::new(FontMeasure));
		ui.begin(false, Some("controls"));
		let row = ui.model.row_index("bind_wrench").unwrap();
		ui.model.focus_to(row);
		let sample = |buttons| menu_host::pad_sample(buttons, [128; 4]);
		use rac_engine::ui::input::{P_CROSS, P_DOWN, P_SQUARE};
		ui.pad(sample(P_DOWN), 0); // a repeating direction
		ui.model.focus_to(row);
		ui.model.confirm(); // slot capture queued before the next frame, as from a widget
		ui.tick(500);
		assert_eq!(ui.model.focus, row);
		ui.pad(sample(P_SQUARE), 501);
		assert_eq!(ui.take_changes(), vec![rac_engine::ui::Change { id: "bind_wrench", value: 1 }]);
		ui.pad(sample(0), 502);
		ui.pad(sample(P_CROSS | P_SQUARE), 503);
		assert_eq!(ui.take_changes(), vec![rac_engine::ui::Change { id: "bind_wrench", value: 1 }]);
	}

	#[test]
	fn back_used_to_close_the_page_never_reaches_a_late_game_field() {
		let back = PHYS[1].1;
		let mut pad = CapturePad::default();
		assert_eq!(pad.game_buttons(back, true), 0);
		assert_eq!(pad.game_buttons(back, false), 0);
		assert_eq!(pad.game_buttons(back | PHYS[0].1, false), PHYS[0].1);
		pad.game_buttons(0, false);
		assert_eq!(pad.game_buttons(back, false), back);
	}

	#[test]
	fn row_reset_default_and_clear_are_distinct_and_preserve_other_bindings() {
		use crate::pc_controls;
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		let jump = kbm::table().index("jump").unwrap();
		let fire = kbm::table().index("fire").unwrap();
		kbm::assign_pad(fire, 0, 15);
		kbm::assign_pad(jump, 0, 3);
		kbm::assign_pad(jump, 1, 1);
		set_view(1);
		let mut ui = Ui::new(crate::modern_menu::menu(), 0, Box::new(FontMeasure));
		ui.begin(false, Some("controls"));
		let row = ui.model.row_index("bind_jump").unwrap();
		ui.model.focus_to(row);
		pc_controls::value("bind_jump");
		assert_eq!(ui.model.value_text(row), "Y (Triangle) / B (Circle)");
		assert_eq!(ui.model.default_text(row), "A (Cross) / -");
		ui.pad(report(&mut CapturePad::default(), PHYS[2].1), 0);
		let reset = ui.take_changes();
		assert_eq!(reset.len(), 1);
		pc_controls::act(reset[0].id, reset[0].value);
		assert_eq!(kbm::binds().1[jump], [Some(0), None]);
		assert_eq!(kbm::binds().1[fire], [Some(15), None]);
		ui.key(UiKey::Shift, true, 1);
		ui.key(UiKey::Backspace, true, 2);
		let clear = ui.take_changes();
		assert_eq!(clear.len(), 1);
		pc_controls::act(clear[0].id, clear[0].value);
		assert_eq!(kbm::binds().1[jump], [None, None]);
		set_view(0);
		kbm::assign(jump, 0, kbm::Input::Key(winit::keyboard::KeyCode::KeyN));
		pc_controls::value("bind_jump");
		assert_eq!(ui.model.value_text(row), "N / -");
		assert_eq!(ui.model.default_text(row), "Space / -");
		ui.model.reset();
		let reset = ui.take_changes()[0];
		pc_controls::act(reset.id, reset.value);
		assert_eq!(kbm::binds().0[jump], kbm::Binds::defaults(kbm::table()).0[jump]);
		assert_eq!(kbm::binds().1[jump], [None, None]);
		kbm::reset_pad();
	}

	#[test]
	fn menus_read_the_standard_layout_whatever_the_remap() {
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		kbm::reset_pad();
		let a = kbm::table().index("jump").unwrap();
		kbm::assign_pad(a, 0, 3); // Jump on Y
		assert_eq!(kbm::binds().1[a][0], Some(3));
		assert_eq!(game_binds(true).1[a][0], Some(0), "menus: the default (A = Cross)");
		assert_eq!(game_binds(false).1[a][0], Some(3));
		let phys_a = PHYS[0].1;
		assert_eq!(kbm::eval_pad(kbm::table(), &game_binds(true), phys_a, None).buttons, 0x40);
		assert_eq!(kbm::eval_pad(kbm::table(), &game_binds(false), phys_a, None).buttons, 0);
		kbm::reset_pad();
	}

	#[test]
	fn a_pad_capture_binds_the_first_new_button_and_only_pad_actions_can_be_bound() {
		let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
		let _ = crate::options::get();
		kbm::ensure_table(&crate::kbm_table::TABLE);
		kbm::reset_pad();
		let a = kbm::table().index("wrench").unwrap();
		assert_eq!(act(a, 1), Some(false));
		let mut pad = CapturePad { previous: PHYS[0].1, ..Default::default() };
		assert_eq!(pad.filter(Some((PadState::IDLE, PHYS[0].1))).unwrap().1, 0);
		assert_eq!(pad.filter(Some((PadState::IDLE, PHYS[0].1 | PHYS[3].1))).unwrap().1, 0);
		assert!(!kbm::capturing());
		assert_eq!(kbm::binds().1[a][0], Some(3));
		assert_eq!(text(a, 0, false), "Y (Triangle) / -");
		let f = kbm::table().index("forward").unwrap();
		assert_eq!(text(f, 0, false), KEYBOARD_ONLY[0]);
		kbm::reset_pad();
	}
}
