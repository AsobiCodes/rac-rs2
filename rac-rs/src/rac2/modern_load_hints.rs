//! [PC] The hint bar of R&C2's modern save-slot pages (title Save / Load, pause Save / Load; JP slot fix 2026-12-07). Module of
//! `modern_load_page` (`#[path]`).
//!
//! Facts [C] (retail pad handlers, PAL boot ELF and their JP SCPS-15056 twins, found by the page descriptors that point at them):
//! - Title Save (New Game's "Save Game", descriptor PAL 0x260db8 / JP 0x264f18): PAL 0x2de110, JP 0x2e15c8. Cross (0x40, JP
//!   `andi 0x40` 0x2e1ac8) picks a slot; Circle (0x20, JP `andi 0x20` 0x2e1a48 -> jal 0x29d228 + [0x1a7424] |= 0x20) = text 0xe55
//!   "Continue without saving" (JP "セーブしないで つづける", retail JP legend "✕ えらぶ / ○ ... / △ おわる"); Triangle (0x10) backs out.
//!   JP did NOT widen this pick to 0x60: Circle there never picks a slot.
//! - Load (title descriptor PAL 0x25dae0 / JP 0x261c40, record 0x260b58 +0xe8): PAL 0x2ddce8 picks with Cross only (`andi 0x40`
//!   0x2de020); JP 0x2e11c8 picks with Cross OR Circle (`andi 0x60` 0x2e14d8); Triangle (0x10) backs out on both.
//! - The other Save page (descriptor PAL 0x25da90 / JP 0x261bf0, its pick writes 0x25e780 = the overwrite box's own record next to
//!   box handler 0x2dc870 at 0x25e790: the pause Save [I]): PAL 0x2dd850 Cross only (`andi 0x40` 0x2ddc2c); JP 0x2e0d58 Cross OR
//!   Circle (`andi 0x60` 0x2e110c); Triangle backs out.
//! So Cross picks on every slot page of every disc: the Select lead is a fixed Cross (`HintKind::Button`), never the kit's Change
//! lead that `input::circle_confirms` moves to Circle on JP (players pressed Circle on the title Save page and lost the save:
//! tour_new\handoff_NGSAVE.md Q1). On JP the title Save page also shows retail's own Circle hint with the disc's text 0xe55.
use crate::modern_load::{Facts, Mode};
use crate::modern_pages::{self, Look, BACK, SELECT};
use rac_engine::ui::input::Device;
use rac_engine::ui::kit::data::{Hint, HintKind};
use rac_engine::ui::prim::Symbol;

/// The Select hint's kind: the kit's Change where it already draws Cross (PAL / USA: unchanged), a fixed Cross on a disc that
/// confirms with Circle.
pub fn select_kind(circle_confirms: bool) -> HintKind {
	if circle_confirms {
		HintKind::Button(Symbol::Cross)
	} else {
		HintKind::Change
	}
}

/// The slot page's hints: Select (Cross), on JP's title Save page with a pad retail's Circle = "continue without saving" (the
/// disc's text, `Facts::no_save`), then Back (Triangle). The keyboard has no Circle key in menus: there the extra card row
/// ("Continue without saving", a click on it is Circle) stands for it.
pub fn hints(f: &Facts, look: Look, circle_confirms: bool) -> Vec<Hint> {
	let mut out = vec![Hint { kind: select_kind(circle_confirms), text: modern_pages::word(&SELECT, look.lang).to_string() }];
	if (f.standalone() || (circle_confirms && f.title)) && f.mode == Mode::Save && matches!(look.device, Device::Pad) {
		if let Some(t) = f.no_save.as_ref() {
			out.push(Hint { kind: HintKind::Button(Symbol::Circle), text: t.clone() });
		}
	}
	if f.standalone() { return out }
	out.push(Hint { kind: modern_pages::back_kind_on(look.device, circle_confirms), text: modern_pages::word(&BACK, look.lang).to_string() }); // [b46 U6]
	out
}

#[cfg(test)]
#[path = "modern_load_hints_tests.rs"]
mod tests;
