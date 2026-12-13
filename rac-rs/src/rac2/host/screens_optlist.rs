//! [PC] The window side of R&C2's modern Options list (build 45 P4B; game side `modern_optlist.rs`, builder
//! `modern_optlist_page.rs`): the display-frame draw (the page over the world in the pause, over the GS picture at the title; the
//! retail menu picture left out behind it) and the mouse and the question's keys while it is up. Hover = the row under the pointer
//! (a retail row: retail's cursor walks there; a PC row: focus), click = pick it (Cross only on arrival), right click = Back,
//! a tab click = that pause tab (modern_tabs.rs). Keys and the pad otherwise reach the game's list as always.
use super::screens::look;
use crate::modern_optlist::{self as ol, Req, TAB};
use crate::modern_optlist_page as page;
use crate::modern_screen::Kind;
use crate::modern_tabs::{self, Click};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::kit::data::HintKind;
use rac_engine::ui::kit::page::{PageHit, PageLayout, PageScreen};
use rac_engine::ui::kit::{page_draw, Scale};
use rac_engine::viewer::targets::{RETAIL_HD_TEX, RETAIL_OV_TEX};
use rac_engine::viewer::Gpu;
use std::sync::Mutex;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

struct Shown {
	record: u32,
	screen: PageScreen,
	layout: PageLayout,
	win: (u32, u32),
	hover: Option<usize>,
	drag: Option<usize>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Shown>> {
	SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Display-frame step (host/screens.rs `pages`): `read` = the readers may read (UI pipes fine, no engine page), `show` = the page
/// may draw, `world` = the engine draws the world. True = the list drew.
pub(super) fn draw(g: &mut Gpu, read: bool, show: bool, world: bool) -> bool {
	ol::set_ready(read && world, read);
	let f = if show { ol::facts() } else { None };
	let Some(f) = f.filter(|f| f.kind == Kind::Title || world) else {
		*lock() = None;
		return false;
	};
	let screen = page::build(&f, look());
	let (layout, prims) = page_draw::frame(&screen, &FontMeasure);
	g.ui_gpu.set_scene(prims); // valid for the next draw only: every frame while the page is up
	g.hud.retain(|q| q.tex != RETAIL_OV_TEX && q.tex != RETAIL_HD_TEX);
	let mut s = lock();
	let last = s.as_ref().filter(|s| {
		if s.record != f.record { return false }
		let bar = s.layout.panel.as_ref().and_then(|p| p.items.first()).and_then(|item| item.bar);
		s.screen.shell.is_some() == screen.shell.is_some() && s.screen.menu.len() == screen.menu.len() && bar.is_some() == f.sound.is_some()
	});
	let hover = last.and_then(|s| s.hover);
	let drag = last.and_then(|s| s.drag).filter(|_| f.sound.is_some());
	*s = Some(Shown { record: f.record, screen, layout, win: g.win_size(), hover, drag });
	true
}

/// Hit the bar over the full height of its row. After grabbing the bar,
/// dragging past either end clamps to the actual volume limit.
fn slider(layout: &PageLayout, i: usize, x: f32, drag: bool) -> Option<Req> {
	let track = layout.panel.as_ref()?.items.get(i)?.bar?;
	if track.w <= 0.0 || !x.is_finite() || (!drag && !(track.x..=track.right()).contains(&x)) { return None }
	let amount = ((x - track.x) / track.w).clamp(0.0, 1.0);
	Some(Req::Volume(i, (amount * crate::modern_optlist_sound::VOLUME_MAX as f32).round() as u32))
}

/// What a left click at design point (x, y) asks. Pure.
fn left_click(screen: &PageScreen, layout: &PageLayout, x: f32, y: f32) -> Option<Req> {
	if screen.shell.is_some() && screen.dialog.is_none() {
		match modern_tabs::click(layout, screen, TAB, x, y) {
			Click::Tab => return None,
			Click::Back => return Some(Req::Back),
			Click::None => {}
		}
	}
	match layout.hit(screen, x, y) {
		PageHit::Menu(i) if screen.shell.is_none() => Some(Req::Row(i, true)),
		PageHit::Item(i) => slider(layout, i, x, false).or(Some(Req::Row(i, true))),
		PageHit::Button(k) => Some(Req::Answer(k == 0)),
		PageHit::Hint(HintKind::Back | HintKind::Peek) => Some(if screen.dialog.is_some() { Req::Answer(false) } else { Req::Back }),
		_ => None,
	}
}

/// Window event while the list is shown (before the Options page's and the game's). True = the list took it.
pub(super) fn event(ui_pos: Option<(f32, f32)>, event: &WindowEvent) -> bool {
	let mut g = lock();
	let Some(s) = g.as_mut() else { return false };
	let design = |s: &Shown, x: f32, y: f32| Scale::fit(s.win.0, s.win.1).to_design(x, y);
	match event {
		WindowEvent::CursorMoved { position, .. } => {
			let (x, y) = design(s, position.x as f32, position.y as f32);
			if let Some(r) = s.drag.and_then(|i| slider(&s.layout, i, x, true)) {
				ol::request(s.record, r);
				return true;
			}
			match s.layout.hit(&s.screen, x, y) {
				PageHit::Menu(_) if s.screen.shell.is_some() => s.hover = None,
				PageHit::Item(i) | PageHit::Menu(i) if s.screen.dialog.is_none() => {
					if s.hover != Some(i) {
						s.hover = Some(i);
						ol::request(s.record, Req::Row(i, false));
					}
				}
				_ => s.hover = None,
			}
			false
		}
		WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
			let Some((x, y)) = ui_pos else { return true };
			let (x, y) = design(s, x, y);
			let req = match button {
				MouseButton::Left => left_click(&s.screen, &s.layout, x, y),
				MouseButton::Right if s.screen.dialog.is_some() => Some(Req::Answer(false)),
				MouseButton::Right => Some(Req::Back),
				_ => None,
			};
			s.drag = if let Some(Req::Volume(i, _)) = req { Some(i) } else { None };
			if let Some(r) = req {
				ol::request(s.record, r);
			}
			true // a click on the page never reaches the game (the left button is the game's Circle)
		}
		WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } | WindowEvent::Focused(false) => {
			s.drag = None;
			false
		}
		WindowEvent::KeyboardInput { event, .. } if s.screen.dialog.is_some() && event.state == ElementState::Pressed => match event.physical_key {
			PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
				ol::request(s.record, Req::Answer(true));
				true
			}
			PhysicalKey::Code(KeyCode::Escape | KeyCode::Backspace) => {
				ol::request(s.record, Req::Answer(false));
				true
			}
			_ => false,
		},
		_ => false,
	}
}

#[cfg(test)]
#[test]
fn extra_ui_volume_tracks_and_title_hits_in_both_skins() {
	use crate::modern_optlist_sound::{Sound, VOLUME_MAX};
	use rac_engine::ui::skin;
	for style in [skin::Skin::V1, skin::Skin::V2] {
		skin::scoped(style, || {
			let mut f = ol::Facts { kind: Kind::Title, sound: Some(Sound::default()), ..Default::default() };
			let page = page::build(&f, Default::default());
			let (layout, _) = page_draw::frame(&page, &FontMeasure);
			let rows = &layout.panel.as_ref().unwrap().items;
			for (i, row) in rows.iter().take(2).enumerate() {
				let b = row.bar.unwrap();
				assert_eq!(left_click(&page, &layout, b.cx(), b.cy()), Some(Req::Volume(i, VOLUME_MAX / 2)));
				assert_eq!(slider(&layout, i, b.x - 100.0, true), Some(Req::Volume(i, 0)));
				assert_eq!(slider(&layout, i, b.right() + 100.0, true), Some(Req::Volume(i, VOLUME_MAX)));
				assert!(slider(&layout, i, b.x - 100.0, false).is_none());
			}
			let toggle = rows[2].rect;
			assert_eq!(left_click(&page, &layout, toggle.cx(), toggle.cy()), Some(Req::Row(2, true)));
			f.sound = None;
			f.title_menu = true;
			f.retail = vec!["New".into(), "Load".into(), "Options".into()];
			let title = page::build(&f, Default::default());
			let (layout, _) = page_draw::frame(&title, &FontMeasure);
			let item = layout.menu[2].rect;
			assert_eq!(left_click(&title, &layout, item.cx(), item.cy()), Some(Req::Row(2, true)));
		});
	}
}
