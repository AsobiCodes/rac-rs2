//! R&C2's side of the script-mod loader (build 56 Q5): the three calls the field loop (`host/game.rs`) makes, as R&C1 makes them from
//! `retail/worker.rs` and `worker/field_run.rs`. The loader itself (finding the mods, the OmniLoader library, the hook layer, the draw list, the log)
//! is the engine's `omni` folder; this pack hands it `omni_bind::RAC2`.
//!
//! With no mod folder (`<mods>/*/omni-mod.json`), with `RAC_OMNI=0`, with no mod switched on in `active.txt` or without `omniloader.dll` next to the
//! exe, `rac_engine::omni::init` loads nothing and `pad` / `tick` return at once: the machine is not touched (the gate's RAM hashes stay as they are).
//! A script's error is the loader's: it is logged (`omni: [id] ...`) and the mod is stopped; it never reaches the game's thread.

use ee_oracle::cpu::Cpu;

/// After the machine is booted, before its first field (R&C1: `Retail::load`): hands over R&C2's part and starts the loader.
pub fn init(c: &mut Cpu) {
	rac_engine::omni::game_ext::set_readers(crate::omni_bind::READERS);
	rac_engine::omni::game_ext::set_unbound(&crate::omni_bind::UNBOUND); // [b57 A] before the host table is built
	rac_engine::omni::game_ext::set_dyn_window(crate::omni_dyn::map); // [b58 O]
	rac_engine::omni::game_ext::set_cast(crate::omni_cast::cast); // [b59 O]
	rac_engine::omni::game::set(crate::omni_bind::game()); // [b70 U2] the record of the disc that runs
	rac_engine::omni::init(crate::omni_bind::game(), c);
	// A table rebuild (every overlay load) voids the host's cache of the hands under hook entries and of the compiled-code spans a write is checked against.
	ee_oracle::ver::on_rebuild(rebuilt);
}

fn rebuilt(_ram: &[u8]) {
	rac_engine::omni::layer_rebuilt();
}

/// Before the field runs, after the pad is set (`Machine::set_pad`): the mods' `on_pad` callbacks may change the report.
pub fn pad(c: &mut Cpu) {
	rac_engine::omni::pad(c);
}

/// After the field ran: events (level loaded / unloading, mode), the mods' `on_frame`, their draw list.
pub fn tick(c: &mut Cpu) {
	rac_engine::omni::tick(c);
}
