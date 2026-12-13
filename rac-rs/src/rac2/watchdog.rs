//! [PC] [b60 S] Watchdog for a dead modern page (parity row "watchdog", R&C1 `rac1/modern_menu/watchdog.rs` is the model). The modern
//! pause root / title root (`host/screens.rs draw`) hides retail's picture behind its page and takes the window's clicks. When the page
//! it builds has nothing to draw (an empty primitive list) for `SILENT_MS` in a row while it is up, the screen is blank and every click
//! is dead. Then the page is given up: the retail (classic) screen and mouse are back, once, with one log line. A tripped page stays
//! down until it was asked down once (the menu left or closed), so a menu that stays open does not bring the blank page straight back.
//! [b127 PA] Also one watch per host as R&C1: the vendor, the Galactic Map and the Ship Shack (`host/screens_vendor.rs`, `screens_map.rs`,
//! `screens_ship.rs`): a tripped host draws nothing (classic screen and mouse back) until its game screen is left. The grid and card
//! pages hold their own readers.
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
	screen: AtomicBool,
}

impl Watch {
	pub const fn new() -> Watch {
		Watch { last_ok: AtomicU64::new(0), was_up: AtomicBool::new(false), tripped: AtomicBool::new(false), screen: AtomicBool::new(false) }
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

	/// [b131 E2 n1] An engine UI covers the page at `now`: the clock restarts when the page is next built (as if it came up then), the
	/// trip is kept. Else an empty first build after a long UI would trip at once from the time before the UI.
	pub fn covered(&self) {
		self.was_up.store(false, Ordering::Relaxed);
	}

	/// The page was given up and has not been asked down since.
	pub fn tripped(&self) -> bool {
		self.tripped.load(Ordering::Relaxed)
	}
}

static ROOT: Watch = Watch::new();
static VENDOR: Watch = Watch::new();
static MAP: Watch = Watch::new();
static SHACK: Watch = Watch::new();

/// The hosts with their own watch besides the root pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
	Vendor,
	Map,
	Shack,
}

impl Host {
	fn watch(self) -> &'static Watch {
		match self {
			Host::Vendor => &VENDOR,
			Host::Map => &MAP,
			Host::Shack => &SHACK,
		}
	}
	fn name(self) -> &'static str {
		match self {
			Host::Vendor => "vendor",
			Host::Map => "Galactic Map",
			Host::Shack => "Ship Shack",
		}
	}
}

/// A host's watch, once per display frame while the game shows its screen: `up` = the page was built, `empty` = its primitive list was
/// empty. Pass `up = false` when the game screen is gone (that ends a trip). Logs once per trip.
pub fn host(h: Host, up: bool, empty: bool) {
	if h.watch().note(up, empty, now_ms()) {
		eprintln!("rac2-play: watchdog: the modern {} page was up with nothing drawn for {} ms: given up (classic screen and mouse back)", h.name(), SILENT_MS);
	}
}

/// [b129 R m1] Game thread, once per field: the game's own screen (shop / map / Shack) is up, read or not. While a host is tripped the
/// game side publishes no page, so the host's "no page" path must not read that as "screen left" (it would clear the trip and the
/// blank page would flap back every 1.5 s): it asks `screen_is_up` first.
pub fn screen(h: Host, up: bool) {
	h.watch().screen.store(up, Ordering::Relaxed);
}

/// The game screen of this host is up (see `screen`).
pub fn screen_is_up(h: Host) -> bool {
	h.watch().screen.load(Ordering::Relaxed)
}

/// [b131 E2 n1] An engine UI (F6 / PC page) is over this host's game screen: its page clock restarts when the UI closes.
pub fn covered(h: Host) {
	h.watch().covered();
}

/// The host was given up and its game screen has not been left since: it draws no modern page.
pub fn host_tripped(h: Host) -> bool {
	h.watch().tripped()
}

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

	/// Each host has its own watch: one tripped host does not take the others down, and the trip ends when its screen is left.
	/// [b129 R m1] A tripped host whose game side still sees the screen keeps its trip: only `note(false)` (screen gone) ends it.
	#[test]
	fn the_screen_flag_is_per_host() {
		screen(Host::Map, true);
		assert!(screen_is_up(Host::Map) && !screen_is_up(Host::Shack));
		screen(Host::Map, false);
		assert!(!screen_is_up(Host::Map));
	}

	/// [b131 E2 n1] A UI over the page restarts the clock: an empty first build after it does not trip at once; a trip is kept.
	#[test]
	fn a_ui_over_the_page_restarts_the_clock() {
		let w = Watch::new();
		assert!(!w.note(true, false, 0));
		w.covered();
		assert!(!w.note(true, true, 10 * SILENT_MS), "first build after the UI: a new clock");
		assert!(w.note(true, true, 11 * SILENT_MS), "still empty for the full time: trips");
		w.covered();
		assert!(w.tripped() && !w.note(true, true, 20 * SILENT_MS), "the trip is kept");
	}

	#[test]
	fn hosts_trip_alone_and_recover_when_left() {
		let (v, m, s) = (Watch::new(), Watch::new(), Watch::new());
		for w in [&v, &m, &s] {
			assert!(!w.note(true, true, 0));
		}
		assert!(v.note(true, true, SILENT_MS), "vendor is stuck");
		assert!(!m.note(true, false, SILENT_MS), "the map draws");
		assert!(v.tripped() && !m.tripped() && !s.tripped());
		assert!(!v.note(true, true, SILENT_MS + 5000), "a tripped host stays down while its screen stays");
		assert!(!v.note(false, false, SILENT_MS + 6000) && !v.tripped(), "screen left: over");
		assert!(!host_tripped(Host::Vendor) && !host_tripped(Host::Map) && !host_tripped(Host::Shack));
		assert_eq!((Host::Vendor.name(), Host::Map.name(), Host::Shack.name()), ("vendor", "Galactic Map", "Ship Shack"));
	}
}
