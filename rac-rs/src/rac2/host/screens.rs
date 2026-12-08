//! [PC] The window side of R&C2's modern pause and title pages (lane scr; game side `modern_screen.rs`, builders `modern_pages.rs`):
//! the display-frame step (page drawn over the game, the retail menu picture left out behind it) and the window's mouse and keys
//! while a page is up. Hover moves the game's cursor to the row under the mouse, a click picks it, a right click goes back; Enter /
//! Esc answer the title's Quit question. Keys and the pad otherwise reach the game as always (its own menu code moves the cursor).
//! Nothing runs without a page but a flag read and a lock.
use super::App;
use crate::modern_pages::{self, Look};
use crate::modern_screen::{self as scr, Facts, Kind};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::kit::page::{PageHit, PageLayout, PageScreen};
use rac_engine::ui::kit::{page_draw, Scale};
use rac_engine::ui::{self, gpu as ui_gpu};
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use rac_engine::viewer::Gpu;
use std::sync::Mutex;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

struct Shown {
	screen: PageScreen,
	layout: PageLayout,
	win: (u32, u32),
	/// The row the mouse last hovered (a hover asks the game once per row).
	hover: Option<usize>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Shown>> {
	SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The HUD list's pixel space: the render size (`config`; the engine's prepare.rs maps it to clip space), NOT the window. With an
/// upscaler (DLSS / FSR) or a Render scale below 100 % window pixels put an overlay crop off (too far right and down, too big: user
/// screenshot 2026-11-12, Weapons page with DLSS Quality); R&C1 does the same (rac1/host/handler/frame_ui.rs). Mouse hits stay in
/// window pixels (`g.win_size()`). Uniform scale, so the design rects still fit.
pub(super) fn hud_size(g: &Gpu) -> (u32, u32) {
	(g.config.width, g.config.height)
}

pub(super) fn look() -> Look {
	let Some(p) = rac_engine::pack::get().ui else { return Look::default() };
	Look { lang: (p.lang)().min(4), device: if crate::pc_prompts::keyboard_in_use() { ui::Device::Keyboard } else { ui::Device::Pad }, glyphs: ui::GlyphSet::from_index((p.glyphs)()) }
}

/// The modern pages in `step`'s draw order. A page whose draw does not run this frame keeps its last window state unless cleared,
/// and its `event` (run before the Options page's and the game's) would swallow every click: F1, load frames, Options up.
const PAGES: [fn(); 9] = [
	super::screens_vendor::clear,
	super::screens_ship::clear,
	super::screens_map::clear,
	super::screens_grid::clear,
	super::screens_items::clear,
	super::screens_qs::clear,
	super::screens_planet::clear, // [b103 P2] R49
	super::screens_area::clear, // [b102 M3]
	super::screens_load::clear, // [PC] ld lane
];

/// The slot pages' place in `PAGES`: the only pages drawn without the world (at the title).
const LOAD: usize = 8;

fn clear_pages(from: usize) {
	PAGES[from..].iter().for_each(|c| c());
}

/// The pages `pages` clears before its draws (pure; `ok` = they may draw): all when they may not; without the world all but the slot
/// pages, which may still draw (the title) and clear themselves when they do not (screens_load.rs `draw`). [PC] fx2: a clear every
/// title frame dropped the hover's aim before each draw, so the highlight walked card by card behind retail's cursor (check A2,
/// d1f 700..705).
fn cleared(ok: bool, world: bool) -> std::ops::Range<usize> {
	match (ok, world) {
		(false, _) => 0..PAGES.len(),
		(true, false) => 0..LOAD,
		(true, true) => 0..0,
	}
}

/// Display-frame step after the Options page's (`menu::step`). `world`: the engine draws the world this frame; `done`: the GS fields
/// done of the picture shown (host/frame.rs `redraw`).
pub(super) fn step(g: &mut Gpu, world: bool, aspect: f32, done: u64) {
	let ok = !ui_gpu::refused() && !ui::is_open();
	// [PC] Debug mode's planet list is up: the modern page steps aside (pc_devtools.rs; R&C1 pause.rs Gate::list_open). fx1: only the
	// drawing does; the readers' READY and the kept scene stay, so the page is back on the first frame after the list closes (check A
	// run dl: one classic Weapons field 169 when READY dropped with the list).
	// [b79] The same while a script mod's own screen is up (omni_input.rs `screen_held`): it draws on the mods' menu layer, which the
	// page's tab bar, site box and prompts would cover.
	let show = ok && !crate::pc_devtools::list_open() && !crate::omni_input::screen_held();
	super::screens_hold::begin(done); // [PC] fx1: the picture's fields for the preview holes (screens_preview.rs)
	// The readers' READY stays on across one display frame without the world (screens_hold.rs `world_latch`).
	let ready = ok && super::screens_hold::world_latch(world);
	scr::set_ready(ready, ok);
	// The modern vendor (screens_vendor.rs) is the picture while a shop is up; no root page can be up then.
	crate::modern_vendor::set_ready(ready);
	crate::modern_shack::set_ready(ready);
	crate::modern_grid::set_ready(ready);
	super::screens_qs::set_ready(ready);
	crate::modern_map::set_ready(ready);
	crate::modern_area::set_ready(ready); // [b102 M3]
	crate::modern_planet::set_ready(ready); // [b103 P2] R49
	let before: Vec<(usize, [f32; 4])> = g.hud.iter().map(|q| (q.tex, q.rect)).collect(); // [b58 M1] the HUD before the pages
	let drew = pages(g, ok, show, world, aspect, done);
	// [PC] The last modern page kept over retail's short gaps (page changes, the close, transient cursor fields: screens_hold.rs);
	// left as it is while the planet list is up.
	if show || !ok {
		super::screens_hold::frame(g, drew, ok && world, done);
	}
	// [b55 N4] The title's backdrop: retail's title is plain black behind its menu, R&C1's modern title has its scene. R&C2 lays the
	// port's own animated galaxy painting (modern_map_art.rs, the Galactic Map's) under every modern page that is up without the
	// world (title root, Options list, slot cards, the engine's Options page; "View game" keeps it: the picture there is black). The
	// map frees it itself in the world; Classic menu style or refused UI pipes have no page, so nothing is placed.
	// [b56 Q3] Why build 55 showed plain black: without the world the retail picture is the opaque quad `frame.rs hud` pushes after
	// the black rect, so a painting spliced in FIRST lay under it. Now it goes on top of the retail quads (the modern page is drawn
	// over the HUD by the UI pipe). Review minor 10: with the world, the painting is freed here unless the map page is the picture.
	// [b57 M9] Only after the world has been away for a while (the title): a pause page's world-less fields in a level (a save loading,
	// the hold's kept page) are no title and must not flash the painting.
	let away = world_away(world);
	if !world {
		let page_up = g.ui_gpu.scene().is_some() || ui::is_open();
		let at = painting_index(&before, &g.hud.iter().map(|q| (q.tex, q.rect)).collect::<Vec<_>>());
		crate::modern_map_art::place_at(g, page_up && away, Some(at));
	} else if !super::screens_map::showing() {
		crate::modern_map_art::place(g, false, false);
	}
}

/// [b58 M1] Where the painting goes in the HUD list: just above the quads that were there before the pages ran and are still there
/// (the black rect, the debug layer), under what the pages pushed (the Load page's picture crop). A page that `retain`s retail's quads
/// away (screens_load.rs `draw`) shortens the list below its old length, so `before.len()` alone put the painting ABOVE the crop (build
/// 57 review B1: the save's planet picture stayed under the galaxy). Pure: quads as (tex, rect).
fn painting_index(before: &[(usize, [f32; 4])], after: &[(usize, [f32; 4])]) -> usize {
	if after.len() >= before.len() && after[..before.len()] == *before {
		return before.len(); // nothing of the old list was removed
	}
	// The retail picture quads were removed: the old non-retail quads are the ones that remain, in order, at the start.
	let kept = before.iter().filter(|(t, _)| *t != RETAIL_OV_TEX && *t != RETAIL_HD_TEX).count();
	kept.min(after.len())
}

/// Display frames without the world after which the picture counts as the title's (not a level's short world-less gap).
const AWAY_FRAMES: u32 = 12;
static NO_WORLD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX / 2);
static SEEN_WORLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Window thread: true when this frame has no world and the world has been away for `AWAY_FRAMES` frames, or has never been drawn
/// in this session (the title after the logos).
fn world_away(world: bool) -> bool {
	use std::sync::atomic::Ordering::Relaxed;
	if world {
		SEEN_WORLD.store(true, Relaxed);
		NO_WORLD.store(0, Relaxed);
		return false;
	}
	let n = NO_WORLD.load(Relaxed).saturating_add(1);
	NO_WORLD.store(n, Relaxed);
	!SEEN_WORLD.load(Relaxed) || n >= AWAY_FRAMES
}

/// The modern pages in draw order; true = one drew this frame. `ok`: the readers may read; `show`: the pages may draw; `done`: the
/// GS fields done of the picture shown.
fn pages(g: &mut Gpu, ok: bool, show: bool, world: bool, aspect: f32, done: u64) -> bool {
	let ok_read = ok;
	let ok = show;
	PAGES[cleared(ok, world)].iter().for_each(|c| c());
	// [PC] ld lane: the slot pages' world record, every display frame (in GS fields: screens_load.rs `world_seen`).
	let slot_world = super::screens_load::world_seen(world, done);
	if ok && world && super::screens_vendor::draw(g) {
		clear_pages(1);
		*lock() = None;
		return true;
	}
	if ok && world && super::screens_ship::draw(g) {
		clear_pages(2);
		*lock() = None;
		return true;
	}
	// The modern Galactic Map (screens_map.rs) is the picture while the map page is up.
	if ok && world && super::screens_map::draw(g) {
		clear_pages(3);
		*lock() = None;
		return true;
	}
	// The modern Weapons / Gadgets pages (screens_grid.rs; it clears the Items page itself when the grid is up).
	if ok && world && super::screens_grid::draw(g, aspect) {
		clear_pages(5);
		*lock() = None;
		return true;
	}
	// The modern Quick Select / Help pages (screens_qs.rs).
	if ok && world && super::screens_qs::draw(g, aspect) {
		*lock() = None;
		return true;
	}
	// [b103 P2] R49: the planet panel after the Galactic Map (screens_planet.rs).
	if ok && world && super::screens_planet::draw(g) {
		clear_pages(7);
		*lock() = None;
		return true;
	}
	// [b102 M3] The modern in-level Map / Missions pages (screens_area.rs), display only.
	if ok && world && super::screens_area::draw(g) {
		clear_pages(LOAD);
		*lock() = None;
		return true;
	}
	// [b57 NG] The title's memory-card message box over the title root (screens_cardbox.rs), before the pages it stands over.
	crate::modern_card_box::set_ready(ok_read);
	if !ok {
		super::screens_cardbox::clear();
	}
	if ok && !world && super::screens_cardbox::draw(g) {
		*lock() = None;
		return true;
	}
	// [PC] ld lane: the modern Load / Save Game slot pages (screens_load.rs), on the title and in the pause menu.
	crate::modern_load::set_ready(ok_read, ok_read && slot_world);
	if ok && super::screens_load::draw(g, slot_world) {
		*lock() = None;
		return true;
	}
	if super::screens_optlist::draw(g, ok_read, ok, world) { // [b45 P4B] the modern Options list (pause and title)
		*lock() = None;
		return true;
	}
	let facts = if ok && !crate::watchdog::root_tripped() { scr::facts() } else { None }; // [b60 S] a given-up page stays down (watchdog.rs)
	let Some(f) = facts.filter(|f| f.kind == Kind::Title || world) else {
		crate::watchdog::root(false, false);
		*lock() = None;
		return false;
	};
	let empty = draw(g, &f);
	crate::watchdog::root(true, empty);
	true
}

/// Draws the root page; true = its primitive list was empty (the watchdog's question, `watchdog.rs`).
fn draw(g: &mut Gpu, f: &Facts) -> bool {
	let (screen, ach) = crate::modern_ach::page(f, look(), modern_pages::build(f, scr::quit_state(), look())); // [b55 N5] the Achievements tab / page
	let mut screen = screen;
	if ach.is_none() && scr::extra_selected() {
		// [b58 M4] the arrows reached the extra Achievements tab: it is the highlighted entry, the game's last row is not
		if let Some(m) = screen.menu.get_mut(f.cur) {
			m.selected = false;
		}
		if let Some(m) = screen.menu.get_mut(scr::PAUSE_IDS.len()) {
			m.selected = true;
		}
	}
	let (layout, prims) = page_draw::frame(&screen, &FontMeasure);
	let prims = match &ach {
		Some(a) => crate::modern_ach::with_ach(prims, &layout, a), // [b55 N5]
		None => prims,
	};
	let empty = prims.is_empty();
	g.ui_gpu.set_scene(prims); // valid for the next draw only: every frame while the page is up
	g.hud.retain(|q| q.tex != RETAIL_OV_TEX && q.tex != RETAIL_HD_TEX);
	let mut s = lock();
	let hover = s.as_ref().and_then(|s| s.hover);
	*s = Some(Shown { screen, layout, win: g.win_size(), hover });
	empty
}

/// The page's widget under a window point.
fn hit(s: &Shown, x: f32, y: f32) -> PageHit {
	let (dx, dy) = Scale::fit(s.win.0, s.win.1).to_design(x, y);
	s.layout.hit(&s.screen, dx, dy)
}

impl App {
	/// Called first in `window_event` (before the Options page's). True = the page took the event (the game never sees it).
	pub(super) fn screen_event(&mut self, event: &WindowEvent) -> bool {
		// [b45 P4A] U10: while a tab switch runs no page is up; a mouse press then would reach the game as its Circle. Swallowed.
		if crate::modern_tabs::holding() && matches!(event, WindowEvent::MouseInput { state: ElementState::Pressed, .. }) {
			return true;
		}
		if super::screens_cardbox::event(self.ui_pos, event) {
			return true; // [b57 NG]
		}
		if super::screens_vendor::event(self.ui_pos, event) || super::screens_ship::event(self.ui_pos, event) || super::screens_grid::event(self.ui_pos, event) || super::screens_qs::event(self.ui_pos, event) {
			return true;
		}
		if super::screens_load::event(self.ui_pos, event) {
			return true; // [PC] ld lane
		}
		if super::screens_optlist::event(self.ui_pos, event) { // [b45 P4B]
			return true;
		}
		if super::screens_map::event(self.ui_pos, event) || super::screens_planet::event(self.ui_pos, event) {
			return true;
		}
		let mut g = lock();
		let Some(s) = g.as_mut() else { return false };
		match event {
			WindowEvent::CursorMoved { position, .. } => {
				if crate::modern_ach::hover(hit(s, position.x as f32, position.y as f32)) { // [b56 Q1] the open Achievements page: hover focuses a card
					return false;
				}
				let PageHit::Menu(i) = hit(s, position.x as f32, position.y as f32) else {
					s.hover = None;
					return false;
				};
				if s.hover != Some(i) && s.screen.menu.get(i).is_some_and(|m| m.live) && !crate::modern_ach::is_extra(i) { // [b55 N5]
					s.hover = Some(i);
					scr::request(i, false, false);
				}
				false
			}
			WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
				let Some((x, y)) = self.ui_pos else { return true };
				match (button, hit(s, x, y)) {
					(b, h) if crate::modern_ach::click(*b == MouseButton::Left, *b == MouseButton::Right, h) => {} // [b56 Q1] the open Achievements page
					(MouseButton::Left, PageHit::Menu(i)) if crate::modern_ach::is_extra(i) => crate::ach::open(), // [b55 N5] the Achievements tab
					(MouseButton::Left, PageHit::Menu(i)) if s.screen.menu.get(i).is_some_and(|m| m.live) => scr::request(i, true, false),
					(MouseButton::Left, PageHit::Button(k)) => scr::answer(k == 0),
					(MouseButton::Right, _) if s.screen.dialog.is_some() => scr::answer(false),
					(MouseButton::Right, _) if s.screen.shell.is_some() => scr::request(0, false, true),
					_ => {}
				}
				true // a click on the page never reaches the game (the left button is the game's Circle)
			}
			WindowEvent::MouseWheel { delta, .. } if crate::modern_ach::wheel(match delta { // [b56 Q1] the open Achievements page: the wheel moves the focus
				winit::event::MouseScrollDelta::LineDelta(_, y) => *y,
				winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32,
			}) => true,
			WindowEvent::KeyboardInput { event, .. } if s.screen.dialog.is_some() && event.state == ElementState::Pressed => match event.physical_key {
				PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
					scr::answer(true);
					true
				}
				PhysicalKey::Code(KeyCode::Escape | KeyCode::Backspace) => {
					scr::answer(false);
					true
				}
				_ => false,
			},
			_ => false,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_slot_pages_stay_without_the_world_while_they_may_draw() {
		assert_eq!(LOAD, PAGES.len() - 1, "the slot pages come last");
		assert_eq!(cleared(false, true), 0..PAGES.len(), "the pages may not draw: every one forgets its window state");
		assert_eq!(cleared(false, false), 0..PAGES.len());
		// The title (no world): the hover and the aim of the slot cards survive to the next draw (check A2: the bar walked).
		assert_eq!(cleared(true, false), 0..LOAD);
		assert!(!cleared(true, false).contains(&LOAD));
		assert!(cleared(true, true).is_empty(), "with the world each page clears below the one that drew");
	}

	#[test]
	fn the_painting_goes_under_the_pictures_crop_not_over_it() {
		let (ov, hd, black) = (RETAIL_OV_TEX, RETAIL_HD_TEX, 99usize);
		let r = [0.0; 4];
		let before = [(black, r), (ov, r), (hd, r)];
		// Load page: retail's quads removed, the crop (OV + HD, other rects) pushed: the painting at 1, under both.
		let crop = [(black, r), (ov, [1.0; 4]), (hd, [1.0; 4])];
		assert_eq!(painting_index(&before, &crop), 1);
		// Nothing removed (fade, no picture): on top of the retail quads, as build 56 Q3.
		assert_eq!(painting_index(&before, &before), 3);
		let more = [(black, r), (ov, r), (hd, r), (7usize, [2.0; 4])];
		assert_eq!(painting_index(&before, &more), 3);
		// Removed, nothing pushed.
		assert_eq!(painting_index(&before, &[(black, r)]), 1);
	}
}
