//! Pause data and icon IDs for the engine's achievement browser.
use crate::modern_pages::{self, Look};
use crate::modern_screen::{Facts, Kind};
use rac_engine::achievements::ListView;
use rac_engine::ui::kit::{ach_page, page::{MenuButton, PageLayout, PageScreen}, pause_tabs::{self, Extra}};
use rac_engine::ui::prim::Prim;
pub use ach_page::{AchBuilt, CARDS, click, hover, wheel};

pub fn screen(f: &Facts, look: Look, view: &ListView, focus: usize, first: usize) -> (PageScreen, AchBuilt) {
	ach_page::screen(modern_pages::pause(f, look), look.lang, view, focus, first)
}

pub fn with_ach(prims: Vec<Prim>, layout: &PageLayout, a: &AchBuilt) -> Vec<Prim> {
	ach_page::with_ach(prims, layout, a, Some(crate::modern_ach_icons::id))
}
/// The page when the list is open over a pause root, else None (the host then draws the plain root).
pub fn page_for(f: &Facts, look: Look) -> Option<(PageScreen, AchBuilt)> {
	if f.kind != Kind::Pause || !rac_engine::achievements::is_open() {
		return None;
	}
	let view = rac_engine::achievements::list_view()?;
	let (focus, first) = rac_engine::achievements::cursor();
	Some(screen(f, look, &view, focus, first))
}


pub fn is_extra(i: usize) -> bool {
	Extra::at(i, crate::modern_screen::PAUSE_IDS.len()).is_some()
}

pub fn push_extra(menu: &mut Vec<MenuButton>, kind: Kind, lang: usize, live: bool) {
	if kind == Kind::Pause && menu.len() == crate::modern_screen::PAUSE_IDS.len() {
		pause_tabs::append(menu, lang, None, live);
	}
}

pub fn page(f: &Facts, look: Look, root: PageScreen) -> (PageScreen, Option<AchBuilt>) {
	if let Some((s, b)) = page_for(f, look) {
		ach_page::note_built(&b);
		return (s, Some(b));
	}
	ach_page::note_built_none();
	(root, None)
}

#[cfg(test)]
mod tests {
	use super::ach_page::{banner_for, row_of, status, BANNER};
	use rac_engine::achievements::{Grade, RowView};
	use rac_engine::ui::kit::page::{PageRow, Panel};
	use super::*;
	use rac_engine::ui::font::FontMeasure;
	use rac_engine::ui::kit::page_draw;

	fn facts() -> Facts {
		Facts { kind: Kind::Pause, cur: 2, rows: (0..7).map(|i| format!("Row{i}")).collect(), site: "Site".into(), bolts: 12 }
	}

	fn list(cheated: bool) -> ListView {
		let rows = (0..12)
			.map(|i| RowView {
				name: "Name",
				desc: "Desc",
				grade: if i == 0 { Grade::Gold } else { Grade::Bronze },
				masked: i == 3,
				unlocked: i < 2,
				at: if i == 0 { 1_762_128_000 } else { 0 },
				progress: if i == 2 { 3 } else { 0 },
				max: if i == 2 { 10 } else { 0 },
			})
			.collect();
		ListView { rows, got: 2, all: 12, cheated }
	}

	/// [b60 S] R7: each cause has its own banner, in all five languages (none empty, all different).
	#[test]
	fn each_cheat_cause_has_its_own_banner_in_five_languages() {
		use rac_engine::achievements::CheatCause as C;
		for lang in 0..5 {
			let d = modern_pages::word(banner_for(C::Debug), lang);
			let o = modern_pages::word(banner_for(C::OldSave), lang);
			let s = modern_pages::word(banner_for(C::Other), lang);
			assert!(!d.is_empty() && !o.is_empty() && !s.is_empty());
			assert!(d != o && o != s && d != s, "language {lang}");
		}
		assert_eq!(banner_for(C::None), &BANNER); // by value: a const's `as_ptr` is a fresh temporary each use
	}

	fn cards(s: &PageScreen) -> &Vec<PageRow> {
		match &s.panel {
			Panel::Cards { cards, .. } => cards,
			_ => panic!("not a cards panel"),
		}
	}

	#[test]
	fn the_window_follows_the_focus_and_the_banner_takes_a_card() {
		let (s, b) = screen(&facts(), Look::default(), &list(false), 0, 0);
		assert_eq!((b.n, b.first, b.page, b.cards.len(), cards(&s).len()), (12, 0, 5, 5, 5));
		assert!(s.menu.iter().all(|m| !m.live), "the tab bar is inert");
		assert!(s.menu.iter().enumerate().all(|(i, m)| m.selected == (Extra::at(i, crate::modern_screen::PAUSE_IDS.len()) == Some(Extra::Achievements))), "[b126 Q2b] only the Achievements tab is highlighted");
		let (_, b) = screen(&facts(), Look::default(), &list(false), 9, 0);
		assert!(b.first + b.page > 9 && b.first <= 9, "focus 9 in the window {}..", b.first);
		let (s, b) = screen(&facts(), Look::default(), &list(true), 0, 0);
		assert_eq!((b.page, b.cards.len(), cards(&s).len()), (4, 4, 5));
		assert!(b.banner.is_some() && b.item_of(0) == Some(1));
		let (_, b) = screen(&facts(), Look::default(), &list(false), 99, 0);
		assert_eq!(b.focus, 11, "focus clamped to the list");
	}

	#[test]
	fn status_and_secrets() {
		let v = list(false);
		assert_eq!(status(&v.rows[0], 0), "2025-11-03");
		assert_eq!(status(&v.rows[1], 0), "Unlocked");
		assert_eq!(status(&v.rows[2], 0), "3 / 10");
		assert_eq!(status(&v.rows[4], 1), "Verrouill\u{e9}");
		let (_, b) = screen(&facts(), Look::default(), &v, 0, 0);
		assert_eq!(b.cards[3].name, "Hidden achievement", "a locked hidden entry keeps its secret");
		let (_, b) = screen(&facts(), Look { lang: 2, ..Look::default() }, &v, 0, 0);
		assert_eq!(b.cards[3].name, "Verborgener Erfolg");
	}

	#[test]
	fn every_card_of_the_2_0_page_answers_a_pointer_with_its_item() {
		// [b102 S2] the hover focus needs `PageLayout::hit` to name each card: probe the centre of every card in both skins.
		for v2 in [false, true] {
			let skin = if v2 { rac_engine::ui::skin::Skin::V2 } else { rac_engine::ui::skin::Skin::V1 };
			rac_engine::ui::skin::scoped(skin, || {
				let (s, _) = screen(&facts(), Look::default(), &list(false), 0, 0);
				let (layout, _) = page_draw::frame(&s, &FontMeasure);
				let panel = layout.panel.as_ref().unwrap();
				for (i, it) in panel.items.iter().enumerate() {
					let (x, y) = (it.rect.cx(), it.rect.cy());
					assert_eq!(layout.hit(&s, x, y), rac_engine::ui::kit::page::PageHit::Item(i), "skin v2={v2} card {i} at {x},{y}");
				}
			});
		}
	}

	#[test]
	fn the_page_lays_out_and_draws_its_card_texts() {
		let (s, b) = screen(&facts(), Look::default(), &list(false), 0, 0);
		let (layout, prims) = page_draw::frame(&s, &FontMeasure);
		let n0 = prims.len();
		let prims = with_ach(prims, &layout, &b);
		assert!(prims.len() > n0 + 5 * 3, "grade strip, name and description per card, plus the scroll bar");
	}

	#[test]
	fn card_items_map_to_rows_behind_the_banner() {
		assert_eq!(row_of(0, 4, 41, false), Some(4));
		assert_eq!(row_of(0, 4, 41, true), None, "the banner card is no row");
		assert_eq!(row_of(2, 4, 41, true), Some(5));
		assert_eq!(row_of(5, 38, 41, false), None, "past the last row");
	}

	#[test]
	fn the_list_is_a_page_only_over_the_pause_root_and_while_open() {
		rac_engine::achievements::close();
		assert!(page_for(&facts(), Look::default()).is_none());
		let mut t = facts();
		t.kind = Kind::Title;
		assert!(page_for(&t, Look::default()).is_none());
	}
}
