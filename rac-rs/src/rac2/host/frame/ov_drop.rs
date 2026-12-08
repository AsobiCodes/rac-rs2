//! [PC] [b56 P2] A used GS picture is freed on a helper thread, not on the window thread.
//!
//! Every GS picture (`gsfull::ovl_pipe::Frame`) carries its sharp HUD (1920 x 1439 RGBA8 = 11 MB at a 1440p window), the effects plane
//! and its depth; the window thread freed them at the end of `take_picture` (frame.rs), once per picture. A free that big goes back to
//! the system (unmapping its pages), which costs the freeing thread kernel time. The helper takes that off the render thread's frame.
//! The sharp HUD buffer is not freed but given back to the capture (`gscap::hd_recycle`), which reads the next picture into it: no
//! fresh 11 MB (first-touch page faults) per picture. Nothing reads a picture after it is handed over, so the order does not matter.
//! RAC2_DROP_BG=0 frees on the window thread as before (no reuse).

use rac_engine::gsfull::ovl_pipe::Frame;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

fn on() -> bool {
	static ON: OnceLock<bool> = OnceLock::new();
	*ON.get_or_init(|| std::env::var("RAC2_DROP_BG").map_or(true, |v| v != "0"))
}

/// The helper's queue (None: it could not be started, or the switch is off).
fn queue() -> Option<&'static Mutex<Sender<Frame>>> {
	static Q: OnceLock<Option<Mutex<Sender<Frame>>>> = OnceLock::new();
	Q.get_or_init(|| {
		if !on() {
			return None;
		}
		let (tx, rx) = channel::<Frame>();
		std::thread::Builder::new().name("ov-drop".into()).spawn(move || {
			while let Ok(mut f) = rx.recv() {
				if let Some(h) = f.hd.take() {
					rac_engine::gscap::hd_recycle(h.rgba);
				}
			}
		}).ok()?;
		Some(Mutex::new(tx))
	})
	.as_ref()
}

/// Frees `f` on the helper (here when it is off or gone, or when `f` has no sharp HUD: a picture without one frees in ~0 ms here,
/// while the hand-over to the helper cost 0.07 s over a 218 s DX12 run, 4 frames > 5 ms; measured b56 P2).
pub(super) fn later(f: Frame) {
	if f.hd.is_none() {
		return;
	}
	let Some(q) = queue() else { return };
	let q = q.lock().unwrap_or_else(|e| e.into_inner());
	if let Err(back) = q.send(f) {
		drop(q);
		drop(back.0);
	}
}
