//! [PC] The modern pause and title pages stay up through the retail menu's short gaps (lane flk, build 44, user report: "the classic
//! pages sometimes flicker over the modern ones"). A modern page is drawn only while its reader read this field's RAM (game thread,
//! before the field). At a page change, at the close and on retail's transient cursor fields the reader has no facts for a field,
//! while the window still shows a GS picture with the old retail page in it (live play: the picture lags the game by a field or two)
//! -> one frame of the classic page [C live capture of build 43, Dobbo fg1 0357, 2026-11-12: the classic root at every root ->
//! Weapons / Quick Select / Items change and at the close]. Here the window keeps the last modern scene and draws it again, the
//! retail overlay left out and the page's preview hole filled (fx1, screens_preview.rs: at a back the picture already holds the next
//! page, so a crop showed the world for one field [C: fx1 p1s on b44 f1, backs 141, 221, 381, 461, 792, 2026-11-12]), while
//! (a) the retail menu is on a page a modern reader handles (a short None; at most `MAX_HOLD` fields after the last modern draw), or
//! (b) the page changed to one without a modern twin or the menu closed, until the picture shows the RAM
//!     of the change field + 1 (`since` + 2 fields done). A classic-by-design page shows as soon as it settled.
//! (c) [b45 P3, sweep B13] the vendor / Ship Shack (game mode 5) and the Galactic Map (game mode 3) are mode-word pages, not pause
//!     sub pages: while the game mode is one of them they count as handled (a short None of their readers is held), and the mode's
//!     change (open / close) starts a new record like a page change, so the close shows the world only once the picture is past it.
//! (d) [b125 R62] user: "in the modern menu when u click options for a split second u see the classic menu". Two gaps [C live
//!     captures of build 123, b125\menuflash\runs\t3_title_key / t4_title_mouse]: the title has no world, and the hold ran only
//!     with the world, so at the title every field without a reader's facts showed retail's picture (title -> Options: the classic
//!     title menu for 1..2 fields, then black for 1; Options -> back: the classic Options list); and the pages a modern reader draws
//!     besides the roots and the pause sub pages (Options list, its Sound page, the slot pages, the in-level Map / Missions, the
//!     planet panel: `twin_page`) were held only for 2 pictures. Now the hold also runs without the world while the newest record
//!     is a live title page or a page change (`may_keep`), and `handled` names every page with a modern twin.
//! Game side: `note` (modern_screen.rs `read`, every field) publishes the menu's page and the game mode word. Classic menu style: no modern page is ever
//! drawn, so nothing is kept and the picture is the one of before, bit for bit.
use super::screens_preview::Preview;
use rac_engine::ui::page_hold::LastScene;
use rac_engine::ui::prim::Prim;
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use rac_engine::viewer::Gpu;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

/// The longest gap (fields after the last modern draw) a page is kept over a handled page whose reader has no facts.
pub use rac_engine::ui::page_hold::{Rec, MAX_HOLD}; // [b139 MF] the rules live in the engine (ui/page_hold.rs), shared with R&C1

/// The pages under the pause root a modern reader draws: Weapons, Gadgets, Quick Select, Items, Help.
const SUB_PAGES: [u32; 5] = [crate::modern_grid::PAGE_WEAPONS, crate::modern_grid::PAGE_GADGETS, crate::modern_qs::PAGE_QS, crate::modern_items::PAGE_ITEMS, crate::modern_help::PAGE_HELP];

/// The retail menu as the game thread read it before a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Menu {
	/// The current page record's id (0 = no menu page up).
	pub page: u32,
	/// The parent record's page id (0 for a root).
	pub parent: u32,
	/// The pause menu's manager word is set (a game runs under it).
	pub up: bool,
	/// The game mode word (0x1a8f80; level 1: 0x1a8fc0): 5 vendor / Ship Shack, 3 Galactic Map.
	pub mode: u32,
	/// [b125 R62] The title menu is live: no manager word and the title state 4 (modern_screen.rs `gate`'s Title).
	pub title: bool,
	/// The fields done when this page, parent and manager state began (the GS picture of that many fields shows the same RAM).
	pub since: u64,
}

/// This field's record from the previous one and the menu `now` read at `at` fields done (`now.since` is not used): `since` stays
/// while page, parent, manager, game mode and title stay. Pure.
pub fn next_rec(prev: Option<Menu>, now: Menu, at: u64) -> Menu {
	rac_engine::ui::page_hold::next_rec(prev, now, at)
}

impl Rec for Menu {
	fn since(&self) -> u64 {
		self.since
	}
	fn set_since(&mut self, at: u64) {
		self.since = at;
	}
	fn handled(&self) -> bool {
		handled(self)
	}
	fn live(&self) -> bool {
		self.title
	}
}

#[cfg(test)]
pub fn next(prev: Option<Menu>, page: u32, parent: u32, up: bool, at: u64) -> Menu {
	next_mode(prev, page, parent, up, 0, at)
}

/// `next` with the game mode word (a mode change starts a new record too). Pure.
#[cfg(test)]
pub fn next_mode(prev: Option<Menu>, page: u32, parent: u32, up: bool, mode: u32, at: u64) -> Menu {
	next_rec(prev, Menu { page, parent, up, mode, ..Menu::default() }, at)
}

/// A mode-word page with a modern twin: the vendor / Ship Shack (mode 5) or the Galactic Map (mode 3 = any page menu, so only its
/// page 0xf without a parent; the Quick Select grid shares id 0xf under a parent). Pure.
fn mode_page(m: &Menu) -> bool {
	m.mode == crate::modern_vendor::VENDOR_MODE || (m.mode == crate::modern_map::MAP_MODE && m.page == crate::modern_map::MAP_PAGE && m.parent == 0)
}

/// A page a modern reader draws: a root (pause or title), a pause sub page with a modern twin or another twin page. Pure.
pub fn handled(m: &Menu) -> bool {
	mode_page(m) || (m.page == 2 && m.parent == 0) || (SUB_PAGES.contains(&m.page) && m.parent == 2 && m.up) || twin_page(m)
}

/// [b125 R62] The other pages with a modern twin, by each reader's own page test: the Options list under the pause or title root
/// (modern_optlist.rs `read`), its Sound page (pause only, `read_sound`), the slot pages (modern_load.rs `slot_mode`: Load under the
/// title root, Load / Save under the pause Options list), the in-level Map and its Missions (modern_area.rs `kind_of`) and the
/// planet panel under the Galactic Map (modern_planet.rs `gate`). Pure.
fn twin_page(m: &Menu) -> bool {
	use crate::{modern_area as area, modern_load as load, modern_optlist as ol, modern_optlist_sound as sound, modern_planet as planet};
	if m.up && crate::modern_help::nested_page(m.page, m.parent) { return true }
	match (m.page, m.parent) {
		(ol::OPTIONS_PAGE, 2) => m.up || m.title,
		(sound::PAGE, ol::OPTIONS_PAGE) => m.up,
		(load::PAGE_ID, load::TITLE_ROOT_ID) => m.title,
		(load::PAGE_ID | load::PAUSE_SAVE_ID, ol::OPTIONS_PAGE) => m.up,
		(area::MAP_ID, 0) | (area::MISSIONS_ID, area::MAP_ID) | (planet::PANEL_ID, planet::MAP_ID) => true,
		_ => false,
	}
}

/// [b125 R62] Whether the kept page may be drawn on a frame with or without the `world`: always with it (a level's pages); without it
/// while the newest record is a live title page (the title has no world) or a page change / close, which `keep` lets go once the
/// picture is past it (`since` + 2); never for a handled page outside the title without the world (a level's load). Pure.
pub fn may_keep(world: bool, menu: Option<Menu>) -> bool {
	rac_engine::ui::page_hold::may_keep(world, menu)
}

/// Whether the kept scene is drawn this display frame (engine page_hold::keep): drawn_at = fields done at the last modern draw.
pub fn keep(drawn_at: u64, menu: Option<Menu>, done: u64) -> bool {
	rac_engine::ui::page_hold::keep(drawn_at, menu, done)
}

/// [PC] fx1: the picture of done fields does not hold the newest record page yet (engine page_hold::behind).
pub fn behind(cur: Option<Menu>, done: u64) -> bool {
	rac_engine::ui::page_hold::behind(cur, done)
}

struct Drawn {
	at: u64,
	/// [PC] fx1: the page's preview hole as drawn (screens_preview.rs).
	preview: Option<Preview>,
}

static KEPT: Mutex<LastScene<Drawn>> = Mutex::new(LastScene::new());
/// The newest record.
static MENU: Mutex<Option<Menu>> = Mutex::new(None);
/// The previous display frame drew the world (`world_latch`).
static WORLD: AtomicBool = AtomicBool::new(false);
/// [PC] fx1: the GS fields done of the picture this display frame shows (`begin`).
static DONE: AtomicU64 = AtomicU64::new(0);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
	m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Game thread, every field (modern_screen.rs `read`, before its gates): the page the retail menu is on (0 = none), its parent's
/// page id, the manager word set. `cold::FIELD` holds the previous field's number then: the RAM read is that of FIELD + 1 fields.
/// `title`: the title menu is live ([b125 R62] `Menu::title`).
pub(crate) fn note(page: u32, parent: u32, up: bool, mode: u32, title: bool) {
	let at = ee_oracle::cold::FIELD.load(Ordering::Relaxed) + 1;
	let mut m = lock(&MENU);
	*m = Some(next_rec(*m, Menu { page, parent, up, mode, title, since: 0 }, at));
}

/// Window thread, first in the display-frame step: the GS fields done of the picture this frame shows.
pub(super) fn begin(done: u64) {
	DONE.store(done, Ordering::Relaxed);
}

/// [b126 m1] The title menu is live: no manager word, title state 4 and no card box up (a title card dialog without a modern box shows
/// retail's picture, so the held title root must not hide it). Pure.
pub(crate) fn title_live(mgr: u32, title_state: u32, card_box: bool) -> bool {
	mgr == 0 && title_state == 4 && !card_box
}

/// Window thread: the picture of this display frame does not hold the retail menu's newest page yet (`behind`).
pub(super) fn picture_behind() -> bool {
	behind(*lock(&MENU), DONE.load(Ordering::Relaxed))
}

/// Window thread: the readers' world test (READY), kept on across ONE display frame without the world, so a single refused world
/// frame does not take a whole field of facts away (the classic page would show for that field).
pub(super) fn world_latch(world: bool) -> bool {
	WORLD.swap(world, Ordering::Relaxed) || world
}

/// Window thread, after the pages' draws: `drew` = a modern page set its scene this frame, `can` = the pages may draw (UI pipes, no
/// Options page), `world` = the engine draws the world (`may_keep`), `done` = the GS fields done of the picture this frame shows.
pub(super) fn frame(g: &mut Gpu, drew: bool, can: bool, world: bool, done: u64) {
	let mut k = lock(&KEPT);
	let preview = super::screens_preview::take();
	let cur = *lock(&MENU);
	if drew {
		k.record(g.ui_gpu.scene(), Drawn { at: done, preview });
		return;
	}
	let Some(prims) = replay(&mut k, can, world, cur, done) else { return };
	g.hud.retain(|q| q.tex != RETAIL_OV_TEX && q.tex != RETAIL_HD_TEX);
	g.ui_gpu.set_scene(prims);
}

fn replay(last: &mut LastScene<Drawn>, can: bool, world: bool, cur: Option<Menu>, done: u64) -> Option<Vec<Prim>> {
	let (prims, draw) = last.retain_if(|d| can && may_keep(world, cur) && keep(d.at, cur, done))?;
	// At a back or close the picture already holds the next page. Keep the
	// preview filled, with no crop or stale game picture behind the hole.
	Some(super::screens_switch::held(prims, draw.preview.map(|p| p.hole)))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn menu(page: u32, parent: u32, up: bool, since: u64) -> Option<Menu> {
		Some(Menu { page, parent, up, mode: 0, title: false, since })
	}

	#[test]
	fn replay_keeps_the_preview_covered_and_never_renews_a_hold() {
		use rac_engine::ui::prim::Rect;
		let mut last = LastScene::new();
		let hole = Rect::new(10.0, 20.0, 30.0, 40.0);
		let cur = menu(3, 2, true, 10);
		last.record(Some(&[Prim::ClipPop]), Drawn { at: 10, preview: Some(Preview { hole }) });
		for done in [11, 10 + MAX_HOLD] {
			let page = replay(&mut last, true, true, cur, done).unwrap();
			assert!(matches!(&page[..], [Prim::ClipPop, Prim::RRect { rect, .. }] if *rect == hole));
		}
		assert!(replay(&mut last, true, true, cur, 11 + MAX_HOLD).is_none());
		assert!(last.is_empty());
	}

	#[test]
	fn replay_drops_the_scene_on_load_refusal_or_a_settled_classic_page() {
		let mut last = LastScene::new();
		let modern = menu(2, 0, true, 20);
		let classic = menu(11, 2, true, 20);
		for (can, world, state) in [(false, true, modern), (true, false, modern), (true, true, classic)] {
			last.record(Some(&[Prim::ClipPop]), Drawn { at: 20, preview: None });
			assert!(replay(&mut last, can, world, state, 22).is_none());
			assert!(replay(&mut last, true, true, modern, 23).is_none());
		}
	}

	#[test]
	fn vendor_and_map_modes_are_held_and_their_close_waits_for_the_picture() {
		let shop = Some(next_mode(None, 0, 0, false, 5, 200));
		assert!(keep(210, shop, 212), "a short None of the vendor reader is held");
		assert!(!keep(210, shop, 211 + MAX_HOLD), "bounded");
		let map = next_mode(None, 0xf, 0, false, 3, 300);
		assert!(keep(305, Some(map), 307));
		let closed = next_mode(Some(map), 0, 0, false, 0, 320);
		assert_eq!(closed.since, 320, "the close is a new record");
		assert!(keep(319, Some(closed), 321) && !keep(319, Some(closed), 322), "kept until the picture is past the close");
		assert!(!handled(&next_mode(None, 0, 0, false, 0, 0)), "plain play");
		assert!(!handled(&next_mode(None, 11, 2, true, 3, 0)), "mode 3 is every page menu: a classic page is not held");
	}

	#[test]
	fn next_keeps_since_while_the_page_stays() {
		let a = next(None, 2, 0, true, 40);
		assert_eq!(a.since, 40);
		assert_eq!(next(Some(a), 2, 0, true, 41).since, 40);
		assert_eq!(next(Some(a), 3, 2, true, 61).since, 61, "a page change starts a new record");
		assert_eq!(next(Some(a), 2, 0, false, 70).since, 70, "the manager word too");
	}

	#[test]
	fn handled_pages_are_the_roots_and_the_modern_sub_pages() {
		for p in [3, 4, 5, 6, 7] {
			assert!(handled(&menu(p, 2, true, 0).unwrap()), "page {p}");
			assert!(!handled(&menu(p, 2, false, 0).unwrap()), "page {p} without a game");
			assert!(!handled(&menu(p, 7, true, 0).unwrap()), "page {p} under another parent");
		}
		assert!(handled(&menu(2, 0, true, 0).unwrap()) && handled(&menu(2, 0, false, 0).unwrap()), "pause and title roots");
		for p in [0, 11, 15, 29, 52] {
			assert!(!handled(&menu(p, 2, true, 0).unwrap()), "classic page {p}");
		}
	}

	#[test]
	fn help_children_and_special_handle_widget_gaps_but_leave_dialogs_alone() {
		for (p, parent) in [(9, 2), (9, 9), (52, 7), (21, 7), (22, 7), (23, 7), (24, 7), (25, 7), (51, 7)] {
			assert!(handled(&menu(p, parent, true, 0).unwrap()));
			assert!(!handled(&menu(p, parent, false, 0).unwrap()));
		}
		for (p, parent) in [(22, 8), (26, 9), (26, 7), (9, 7), (52, 2)] {
			assert!(!handled(&menu(p, parent, true, 0).unwrap()));
		}
	}

	#[test]
	fn a_short_none_on_a_handled_page_is_held_and_bounded() {
		// root -> Weapons: the grid reader has no facts for the first field.
		assert!(keep(60, menu(3, 2, true, 61), 61));
		assert!(keep(60, menu(3, 2, true, 61), 60 + MAX_HOLD));
		assert!(!keep(60, menu(3, 2, true, 61), 61 + MAX_HOLD), "a reader that never reads lets the classic page show");
	}

	#[test]
	fn a_classic_page_or_the_close_shows_once_the_picture_is_past_the_change() {
		// root -> unsupported page at 451 (page 11): kept for the pictures of 451 and 452 fields, the classic page from 453 on.
		assert!(keep(450, menu(11, 2, true, 451), 451));
		assert!(keep(450, menu(11, 2, true, 451), 452));
		assert!(!keep(450, menu(11, 2, true, 451), 453));
		// the close (no page) at 521
		assert!(keep(521, menu(0, 0, false, 521), 522));
		assert!(!keep(521, menu(0, 0, false, 521), 523));
		// a settled classic page long after the last modern draw: never kept
		assert!(!keep(100, menu(11, 2, true, 90), 101));
	}

	#[test]
	fn r62_title_options_and_twin_pages_are_held() {
		let title = |page, parent, since| Some(Menu { page, parent, title: true, since, ..Menu::default() });
		// title root -> Options list at 781 (build 123: classic title menu 781..782, black 783): held until the list draws.
		assert!(handled(&title(8, 2, 781).unwrap()) && may_keep(false, title(8, 2, 781)) && keep(780, title(8, 2, 781), 783));
		assert!(!keep(780, title(8, 2, 781), 781 + MAX_HOLD), "bounded");
		assert!(may_keep(false, title(2, 0, 882)) && keep(881, title(2, 0, 882), 883), "the back to the title root");
		let lvl = |page, parent, up| Menu { page, parent, up, ..Menu::default() };
		assert!(handled(&lvl(8, 2, true)) && handled(&lvl(0x20, 8, true)) && handled(&lvl(31, 8, true)) && handled(&lvl(30, 8, true)));
		assert!(handled(&lvl(0xb, 0, true)) && handled(&lvl(0xc, 0xb, true)) && handled(&lvl(0x10, 0xf, false)));
		assert!(!handled(&lvl(8, 2, false)) && !handled(&lvl(0x20, 8, false)) && !handled(&lvl(31, 2, false)), "no game, no title");
		assert!(!may_keep(false, Some(lvl(8, 2, true))), "a level's page without the world (a load) is not held");
		assert!(may_keep(false, Some(lvl(0, 0, false))) && may_keep(true, Some(lvl(8, 2, true))), "a close: the 2-picture rule");
		assert!(!may_keep(false, None));
		let a = next_rec(None, Menu { page: 2, title: true, ..Menu::default() }, 10);
		assert_eq!(next_rec(Some(a), Menu { page: 2, ..Menu::default() }, 20).since, 20, "the title flag starts a new record");
	}

	#[test]
	fn b126_title_flag_needs_no_card_box() {
		assert!(title_live(0, 4, false));
		assert!(!title_live(0, 4, true), "a card dialog is never hidden under the held title root");
		assert!(!title_live(1, 4, false) && !title_live(0, 3, false));
	}

	#[test]
	fn no_menu_record_never_holds() {
		assert!(!keep(10, None, 11));
	}

	#[test]
	fn the_picture_is_behind_a_new_page_for_two_fields() {
		// root -> Weapons at 101: the pictures of 101 and 102 fields still show the root (no preview in the hole).
		assert!(behind(menu(3, 2, true, 101), 101));
		assert!(behind(menu(3, 2, true, 101), 102));
		assert!(!behind(menu(3, 2, true, 101), 103));
		assert!(!behind(None, 5), "no record: never behind");
	}
}
