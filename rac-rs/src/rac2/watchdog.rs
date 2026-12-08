//! [PC] [b60 S] Watchdog for a dead modern page (parity row "watchdog", R&C1 `rac1/modern_menu/watchdog.rs` is the model). The modern
//! pause root / title root (`host/screens.rs draw`) hides retail's picture behind its page and takes the window's clicks. When the page
//! it builds has nothing to draw (an empty primitive list) for `SILENT_MS` in a row while it is up, the screen is blank and every click
//! is dead. Then the page is given up: the retail (classic) screen and mouse are back, once, with one log line. A tripped page stays
//! down until it was asked down once (the menu left or closed), so a menu that stays open does not bring the blank page straight back.
//! Only the two root pages are watched; the vendor, map, grid and card pages hold their own readers.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// How long an up page may draw nothing before it is given up (ms, as R&C1).
pub const SILENT_MS: u64 = 1500;

/// The rule (pure): up, empty and silent for at least `SILENT_MS` (the time since the page last drew something, or came up).
pub fn stuck(up: bool, empty: bool, silent_ms: u64) -> bool {
	up && empty && silent_ms >= SILENT_MS
}

/// One watch: when the page last drew something (or came up), and whether it was given up.
pub struct Watch {
	last_ok: AtomicU64,
	was_up: AtomicBool,
	tripped: AtomicBool,
}

impl Watch {
	pub const fn new() -> Watch {
		Watch { last_ok: AtomicU64::new(0), was_up: AtomicBool::new(false), tripped: AtomicBool::new(false) }
	}

	/// One display frame at `now` ms: the page is `up` and its last build was `empty`. True = give the page up now (first time only).
	pub fn note(&self, up: bool, empty: bool, now: u64) -> bool {
		if !up {
			self.was_up.store(false, Ordering::Relaxed);
			self.tripped.store(false, Ordering::Relaxed); // asked down once: the trip is over
			return false;
		}
		if self.tripped.load(Ordering::Relaxed) {
			return false;
		}
		if !self.was_up.swap(true, Ordering::Relaxed) || !empty {
			self.last_ok.store(now, Ordering::Relaxed); // came up now, or drew something
			return false;
		}
		if stuck(up, empty, now.saturating_sub(self.last_ok.load(Ordering::Relaxed))) {
			self.tripped.store(true, Ordering::Relaxed);
			return true;
		}
		false
	}

	/// The page was given up and has not been asked down since.
	pub fn tripped(&self) -> bool {
		self.tripped.load(Ordering::Relaxed)
	}
}

static ROOT: Watch = Watch::new();

fn now_ms() -> u64 {
	static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
	T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// The root pages' watch, once per display frame (`host/screens.rs pages`). Logs once per trip.
pub fn root(up: bool, empty: bool) {
	if ROOT.note(up, empty, now_ms()) {
		eprintln!("rac2-play: watchdog: the modern page was up with nothing drawn for {} ms: given up (classic screen and mouse back)", SILENT_MS);
	}
}

/// The root page is given up (the window draws no modern root page; the retail picture shows).
pub fn root_tripped() -> bool {
	ROOT.tripped()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_an_up_empty_silent_page_is_stuck() {
		assert!(stuck(true, true, SILENT_MS));
		assert!(!stuck(true, true, SILENT_MS - 1), "not long enough");
		assert!(!stuck(true, false, 10_000), "something is drawn");
		assert!(!stuck(false, true, 10_000), "not up");
	}

	/// A page that draws nothing from the first frame trips once after the time; a drawn frame restarts the clock; asking it down
	/// ends the trip and lets it come up again.
	#[test]
	fn a_dead_page_trips_once_and_stays_down_until_asked_down() {
		let w = Watch::new();
		assert!(!w.note(true, true, 100), "came up now");
		assert!(!w.note(true, true, 100 + SILENT_MS - 1));
		assert!(w.note(true, true, 100 + SILENT_MS), "trips");
		assert!(w.tripped() && !w.note(true, true, 5000), "once only");
		assert!(!w.note(true, false, 6000) && w.tripped(), "frames that draw do not bring it back");
		assert!(!w.note(false, true, 6100) && !w.tripped(), "asked down: over");
		assert!(!w.note(true, true, 6200), "up again: a new clock");
		let v = Watch::new();
		v.note(true, true, 0);
		v.note(true, false, 1400); // drew something
		assert!(!v.note(true, true, 1400 + SILENT_MS - 1), "the drawn frame restarted the clock");
		assert!(v.note(true, true, 1400 + SILENT_MS));
	}
}
