//! Mouse input for both Sound records. Retail changes the volume by three
//! units per held field. Follow the actual value and stop at the nearest
//! reachable point. No audio settings or game memory are written here.
use super::{list_walk, sound::{Sound, VOLUME_MAX}, scr::{LEFT, RIGHT}, Req, Walk, BIT, CROSS, MENU_BTNS, TRIANGLE};

struct Slide {
	row: usize,
	goal: u32,
	progress: Option<u32>,
	stalled: u8,
}

impl Slide {
	fn direction(&mut self, s: &Sound) -> Option<u16> {
		if self.row != s.cursor { return None }
		let v = if self.row == 0 { s.sfx } else { s.music };
		let remaining = v.abs_diff(self.goal);
		let end = self.goal == 0 || self.goal == VOLUME_MAX;
		if v == self.goal || (!end && remaining <= 1) { return None }
		// Abort if the page stopped accepting input or the value moves
		// away from the target. Never keep holding a stale direction.
		if let Some(prev) = self.progress {
			if remaining > prev { return None }
			self.stalled = if remaining == prev { self.stalled + 1 } else { 0 };
			if self.stalled >= 8 { return None }
		}
		self.progress = Some(remaining);
		Some(if v < self.goal { RIGHT } else { LEFT })
	}
}

pub(super) struct Controller {
	walk: Walk,
	slide: Option<Slide>,
}

impl Default for Controller {
	fn default() -> Self {
		Self { walk: list_walk(), slide: None }
	}
}

impl Controller {
	pub(super) fn step(&mut self, s: &Sound, b: u16, last: u16, requests: &[Req]) -> u16 {
		// A physical key takes over even while a long volume change runs.
		if b & MENU_BTNS != 0 {
			*self = Self::default();
			return b;
		}
		for &r in requests {
			match r {
				Req::Back => {
					self.slide = None;
					self.walk.press(BIT[TRIANGLE]);
					break;
				}
				Req::Volume(row, goal) if row < 2 && goal <= VOLUME_MAX => {
					if s.cursor != row || self.walk.busy() { self.walk.to(row, 0); }
					self.slide = Some(Slide { row, goal, progress: None, stalled: 0 });
				}
				Req::Row(row, pick) if row < 3 => {
					if self.slide.as_ref().is_some_and(|s| s.row == row) { continue }
					self.slide = None;
					self.walk.to(row, if row == 2 && pick { BIT[CROSS] } else { 0 });
				}
				_ => {}
			}
		}
		if self.walk.busy() {
			if self.walk.at_start() && last & MENU_BTNS != 0 { return b }
			let step = self.walk.step(s.cursor, 3, true);
			if self.walk.busy() || step != 0 { return b | step }
		}
		if let Some(direction) = self.slide.as_mut().and_then(|slide| slide.direction(s)) {
			return b | direction;
		}
		self.slide = None;
		b
	}
}

#[cfg(test)]
#[path = "modern_sound_mouse_tests.rs"]
mod tests;
