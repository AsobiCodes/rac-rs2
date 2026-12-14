//! Savestates for rac2-play: start from a state dir, quick save (F5) and quick load (F9). Since build 157 the game-neutral part (writer
//! thread, pending flag, window-title note, memory-card gate, prune / newest, own-play marker, F9 restart, parent wait) lives in the
//! engine (`rac_engine::quicksave`, shared with R&C1); this file keeps R&C2's names (`RAC2_STATE`, `RAC2_PARENT_PID`, `RAC2_QSAVE_AT`),
//! its share of the GS state (the GS pipe's `snap`) and the Modern camera file next to dyn.bin.
//!
//! RAC2_STATE=<dir> starts the game from a PCSX2 savestate dir (`python oracle/p2s.py X.p2s DIR`: eeMemory.bin, iopMemory.bin,
//! regs.bin, GS.bin ...) instead of the cold boot; `RAC2_STATE=last` takes the newest quick save. The machine is the oracle's savestate
//! machine (`Machine::load_resume`), so a state is also saved by a session that started from the disc (dyn.bin carries the cold-boot
//! kernel). F5 saves the machine at the end of the current field into `<player dir>/states/q<unix millis>_<field>` (GS local memory and
//! VU1 from the GS pipe after that field, `ovl_snap.rs`) on a thread of its own; the newest 3 are kept. F9 starts a new process from the
//! newest one.
pub use rac_engine::quicksave::{markerless_quick_save, mark_pending, newest, note, note_now, own_quick_load, states_dir, wait_for_save, SaveGate};

const NAMES: rac_engine::quicksave::Names = rac_engine::quicksave::Names { log: "rac2-play", state_env: "RAC2_STATE", parent_env: "RAC2_PARENT_PID", qsave_env: "RAC2_QSAVE_AT" };

/// The engine's quick save module with R&C2's names (idempotent: the first call wins).
fn init() {
	rac_engine::quicksave::set_names(NAMES);
}

/// `--replay REC` with `REC/state`: the replay resumes from it (lib.rs `main`, before anything reads `start_dir`).
pub fn set_start(dir: String) {
	init();
	rac_engine::quicksave::set_start(dir);
}

/// RAC2_STATE: the state dir the game starts from (None: cold boot).
pub fn start_dir() -> Option<String> {
	init();
	rac_engine::quicksave::start_dir()
}

/// The files `Machine::load_resume` and the GS pipe read from a state dir; the first one missing, if any.
pub(crate) fn missing_file(dir: &std::path::Path) -> Option<&'static str> {
	rac_engine::quicksave::missing_file(dir)
}

/// [tests] RAC2_QSAVE_AT=N: a quick save at the end of field N (the keyboard-free way to F5), then the run goes on.
pub fn save_at() -> Option<u64> {
	init();
	rac_engine::quicksave::save_at()
}

/// Game thread, at the end of `field` (before it is sent to the GS pipe): copies the machine and asks the pipe for its share; a thread
/// waits for it and writes the dir. False when this session cannot save right now (a save in flight, or the machine could not be copied).
pub fn save(m: &ee_oracle::Machine, field: u64, gs: &std::sync::Arc<rac_engine::gsfull::ovl_pipe::GsPipe>) -> bool {
	init();
	let cam = crate::modcam_hand::export();
	let (g1, g2) = (gs.clone(), gs.clone());
	rac_engine::quicksave::save(m, field, move || g1.snap.request(field), Box::new(move |d| g2.snap.take(d)), Box::new(move |dir| write_cam(dir, cam)))
}

/// F9: starts this exe again from the newest quick save (same arguments). True: started; the caller then ends this process.
pub fn restart_into_newest() -> bool {
	init();
	rac_engine::quicksave::restart_into_newest(crate::movie::playing())
}

/// The child of an F9 restart waits here, first thing in `main`, until the process that spawned it has exited (`RAC2_PARENT_PID`).
pub fn wait_for_parent() -> bool {
	init();
	rac_engine::quicksave::wait_for_parent()
}

/// The Modern camera's file next to dyn.bin: one line "yaw pitch boom" (f32 bits in hex, exact). Host side only (the game never reads it);
/// a state without it (a PCSX2 conversion, an older save) simply seeds from retail's pose.
const CAM_FILE: &str = "modcam.txt";

fn write_cam(dir: &std::path::Path, cam: Option<Vec<u32>>) {
	let Some(c) = cam else { return };
	let line: Vec<String> = c.iter().map(|w| format!("{w:08x}")).collect();
	let _ = std::fs::write(dir.join(CAM_FILE), line.join(" ") + "\n");
}

/// The words of the camera line; None for anything but 3 (the old file), `WORDS` or `WORDS_SH` hex words.
fn parse_cam(text: &str) -> Option<Vec<u32>> {
	let v: Option<Vec<u32>> = text.split_whitespace().map(|w| u32::from_str_radix(w, 16).ok()).collect();
	v.filter(|v| v.len() == 3 || v.len() == crate::modcam_pose::WORDS || v.len() == crate::modcam_pose::WORDS_SH)
}

/// A start from a state dir (`start_dir`): hands its saved Modern camera to the camera hand (no-op when the dir has none).
pub fn load_cam(dir: &str) {
	if let Some(c) = std::fs::read_to_string(std::path::Path::new(dir).join(CAM_FILE)).ok().and_then(|t| parse_cam(&t)) {
		crate::modcam_hand::import(&c);
		let f = |i: usize| f32::from_bits(c[i]);
		eprintln!("rac2-play: quick load: Modern camera yaw {:.2} pitch {:.2} boom {:.1} restored ({} words)", f(0), f(1), f(2), c.len());
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_camera_line_round_trips_exactly() {
		let c: Vec<u32> = (0..crate::modcam_pose::WORDS as u32).map(|i| (i as f32 * 1.37 - 5.0).to_bits()).collect();
		let line: Vec<String> = c.iter().map(|w| format!("{w:08x}")).collect();
		assert_eq!(parse_cam(&(line.join(" ") + "\n")), Some(c.clone()));
		assert_eq!(parse_cam("3f800000 3f800000 40000000").map(|v| v.len()), Some(3), "the old 3-word file");
		assert_eq!(parse_cam("zz 1 2"), None);
		assert_eq!(parse_cam("3f800000 3f800000"), None);
	}

	/// R&C2's names stay what the launchers, tour scripts and the real-clock rule know.
	#[test]
	fn the_names_are_the_old_variables() {
		assert_eq!((NAMES.state_env, NAMES.parent_env, NAMES.qsave_env, NAMES.log), ("RAC2_STATE", "RAC2_PARENT_PID", "RAC2_QSAVE_AT", "rac2-play"));
	}
}
