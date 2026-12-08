//! [b80 U] R25 / R26: the "Upgrade" button beside Equip on R&C2's modern pause Weapons page, shown ONLY while a script mod asks for
//! it, and the two host-computed binding words behind it (served by `omni_bind/computed.rs`):
//! - `rac2.pc.upgrade_request` (u32): a press counter << 8 | the item slot the press was for; 0 = never pressed. READING it is the
//!   mod's request for the button: the page shows it while the word was read within the last `WANT_FIELDS` fields (no engine change:
//!   the computed-word reader stamps the field). A press = a click on the button or its prompt, or the U key while the page is up;
//!   R3 is the mod's own (it reads `weapon_cursor` on its R3 edge).
//! - `rac2.pc.weapon_cursor` (i32): the item slot under the Weapons page cursor when that cell is owned, -1 off the page (also in the
//!   Classic menu style: the cursor words are read before the modern-style test, `modern_grid::read`).
//! Nothing is written to the game's RAM. Without a mod nothing reads the words: no button, the page is build 79's.
//! Game thread: `begin_field` / `set_cursor` (modern_grid::filter), `read_request` (the mod's read); window thread: `press`, drawing.
use crate::modern_grid_page::{fill, text, BUTTON};
use crate::modern_pages::Look;
use rac_engine::ui::input::Device;
use rac_engine::ui::kit::text::run_width;
use rac_engine::ui::kit::TextMeasure;
use rac_engine::ui::prim::{Align, FontRole, Prim, Rect};
use rac_engine::ui::theme::*;
use rac_engine::ui::T5;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};

/// Fields a read of `upgrade_request` keeps the button up (a mod polls it every tick; ~0.6 s of grace).
pub const WANT_FIELDS: u32 = 30;
/// Beside Equip, the same size; ends at the detail viewport's right edge (1208).
pub const RECT: Rect = Rect::new(BUTTON.x + BUTTON.w + 12.0, BUTTON.y, BUTTON.w, BUTTON.h);
/// [b100 R2a] Modern 2.0: right of the 2.0 Equip button (`modern_grid_page::grid2::EQUIP2`).
pub const UP2: Rect = Rect::new(crate::modern_grid_page::grid2::EQUIP2.x + crate::modern_grid_page::grid2::EQUIP2.w + 12.0, crate::modern_grid_page::grid2::EQUIP2.y, crate::modern_grid_page::grid2::EQUIP2.w, crate::modern_grid_page::grid2::EQUIP2.h);
pub const UPGRADE: T5 = ["Upgrade", "Am\u{e9}liorer", "Verbessern", "Mejorar", "Potenzia"];
/// The hint bar's centre line and keycap (engine kit/page.rs `HINT_Y`, kit/layout.rs `KEY_PX`).
const HINT_Y: f32 = rac_engine::ui::kit::page::HINT_Y;
const KEY_PX: f32 = 12.0;

static FIELD: AtomicU32 = AtomicU32::new(1);
static LAST_READ: AtomicU32 = AtomicU32::new(0);
static REQUEST: AtomicU32 = AtomicU32::new(0);
static CURSOR: AtomicI32 = AtomicI32::new(-1);

/// Game thread, once per field (`modern_grid::filter`).
pub fn begin_field() {
	FIELD.fetch_add(1, Relaxed);
}

pub fn set_cursor(slot: i32) {
	CURSOR.store(slot, Relaxed);
}

pub fn cursor() -> i32 {
	CURSOR.load(Relaxed)
}

/// The mod's read of `rac2.pc.upgrade_request`: stamps the field (the button's "wanted" rule) and answers the word.
pub fn read_request() -> u32 {
	LAST_READ.store(FIELD.load(Relaxed).max(1), Relaxed);
	REQUEST.load(Relaxed)
}

/// The rule: read at field `last` (0 = never), now `now`.
pub fn wanted_at(now: u32, last: u32) -> bool {
	last != 0 && now.wrapping_sub(last) <= WANT_FIELDS
}

pub fn wanted() -> bool {
	wanted_at(FIELD.load(Relaxed), LAST_READ.load(Relaxed))
}

/// The word after a press for `slot`: counter + 1 (24 bits, never 0) << 8 | slot.
pub fn next_request(prev: u32, slot: u32) -> u32 {
	let n = (prev >> 8).wrapping_add(1) & 0xff_ffff;
	(n.max(1) << 8) | (slot & 0xff)
}

/// Window thread: the player pressed Upgrade for `slot`.
pub fn press(slot: u32) {
	// One writer (the window thread), so a load and a store are enough.
	REQUEST.store(next_request(REQUEST.load(Relaxed), slot), Relaxed);
}

/// The cursor cell's item slot from the Weapons page's cursor words {1, column, row} and the cell table (owned cells only).
pub fn cursor_slot(words: [u32; 3], items: &[u32], cols: usize, owned: impl Fn(u32) -> bool) -> i32 {
	let [c, col, row] = words;
	let (col, row) = (col as usize, row as usize);
	if c != 1 || col >= cols || row >= items.len() / cols.max(1) {
		return -1;
	}
	match items.get(row * cols + col) {
		Some(&it) if it != 0 && owned(it) => it as i32,
		_ => -1,
	}
}

fn cap_w(m: &dyn TextMeasure, px: f32, cap: &str) -> f32 {
	(run_width(m, FontRole::SemiBold, px, cap, 0.0) + 14.0).max(24.0)
}

/// A keycap (the Equip button's Enter cap look) with `cap` at (x, cy); its width.
fn keycap(out: &mut Vec<Prim>, m: &dyn TextMeasure, x: f32, cy: f32, h: f32, px: f32, cap: &str) -> f32 {
	let w = cap_w(m, px, cap);
	fill(out, Rect::new(x, cy - h * 0.5, w, h), 6.0, CAP_BG, Some((1.0, CAP_BORDER)));
	text(out, x + w * 0.5, cy, FontRole::SemiBold, px, TEXT, Align::Center, 0.0, cap);
	w
}

/// The key the page names: U on the keyboard, R3 on a pad.
pub fn cap(look: &Look) -> &'static str {
	if look.device == Device::Keyboard { "U" } else { "R3" }
}

/// The accent button beside Equip (`modern_grid_page::draw_button_at`'s look, the U / R3 cap as its lead); its rect.
pub fn draw_button(out: &mut Vec<Prim>, m: &dyn TextMeasure, look: &Look) -> Rect {
	let label = UPGRADE[look.lang.min(4)];
	if rac_engine::ui::skin::v2() {
		rac_engine::ui::kit::skin2::button(out, UP2, false, cap(look), label);
		return UP2;
	}
	let b = RECT;
	fill(out, b, 12.0, ACCENT, None);
	let c = cap(look);
	let lw = cap_w(m, 13.0, c);
	let tw = run_width(m, FontRole::SemiBold, 17.0, label, 0.0).min(b.w - 24.0 - 10.0 - lw);
	let x0 = b.cx() - (lw + 10.0 + tw) * 0.5;
	keycap(out, m, x0, b.cy(), 24.0, 13.0, c);
	text(out, x0 + lw + 10.0, b.cy(), FontRole::SemiBold, 17.0, INK_ON_ACCENT, Align::Left, b.w - 24.0 - 10.0 - lw, label);
	b
}

/// The prompt-row entry "U Upgrade" / "R3 Upgrade", left of the shell's first hint (whose clickable rect starts at `first_x`; the
/// shell's hints are 26 apart, their rects 8 wider each side); its clickable rect.
pub fn draw_hint(out: &mut Vec<Prim>, m: &dyn TextMeasure, look: &Look, first_x: f32) -> Rect {
	let label = UPGRADE[look.lang.min(4)];
	let c = cap(look);
	let cw = cap_w(m, KEY_PX, c);
	let w = cw + 8.0 + run_width(m, FontRole::Medium, 15.0, label, 0.0);
	let x = first_x + 8.0 - 26.0 - w;
	keycap(out, m, x, HINT_Y, 22.0, KEY_PX, c);
	text(out, x + cw + 8.0, HINT_Y, FontRole::Medium, 15.0, TEXT_BODY, Align::Left, 0.0, label);
	Rect::new(x - 8.0, HINT_Y - 17.0, w + 16.0, 34.0)
}

#[cfg(test)]
#[path = "modern_grid_upgrade_tests.rs"]
mod tests;
