//! R&C2's side of the script-mod loader (build 56 Q5): the three calls the field loop (`host/game.rs`) makes, as R&C1 makes them from
//! `retail/worker.rs` and `worker/field_run.rs`. The loader itself (finding the mods, the OmniLoader library, the hook layer, the draw list, the log)
//! is the engine's `omni` folder; this pack hands it `omni_bind::RAC2`.
//!
//! With no mod folder (`<mods>/*/omni-mod.json`), with `RAC_OMNI=0`, with no mod switched on in `active.txt` or without `omniloader.dll` next to the
//! exe, `rac_engine::omni::init` loads nothing and `pad` / `tick` return at once: the machine is not touched (the gate's RAM hashes stay as they are).
//! A script's error is the loader's: it is logged (`omni: [id] ...`) and the mod is stopped; it never reaches the game's thread.

use ee_oracle::cpu::Cpu;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// After the machine is booted, before its first field (R&C1: `Retail::load`): hands over R&C2's part and starts the loader.
pub fn init(c: &mut Cpu) {
	// [J2E3] JP (SCPS-15056) runs mods as USA: the record `omni_bind::game()` (JP addresses, USA specs), the native mods' data map in the
	// `jp L` sections of rac2_data.txt (USA level-0 numbering, mods are told "ntsc2")
	rac_engine::omni::game_ext::set_data_disc(data_disc);
	rac_engine::omni::game_ext::set_readers(crate::omni_bind::READERS);
	rac_engine::omni::game_ext::set_unbound(&crate::omni_bind::UNBOUND); // [b57 A] before the host table is built
	rac_engine::omni::game_ext::set_dyn_window(crate::omni_dyn::map); // [b58 O]
	rac_engine::omni::host::set_dyn_value(crate::omni_bind::computed::read); // [b79 P1] rac2.item_table, rac2.hero.in_hand_slot
	rac_engine::omni::game_ext::set_cast(crate::omni_cast::cast); // [b59 O]
	// [b109 B-m1] The hands the code table was built with (`boot.rs enable_rec` ran before this call): counted BEFORE the spawn pack registers
	// its update-chain hand, so `rebuild_if_hooked` sees that hand as growth and installs it at once, also on a savestate start with no
	// mod hook (else the squad copies stayed off retail's update chain until the next overlay load). One table rebuild per session.
	HANDS_SEEN.store(ee_oracle::rec::reloc_hands().len(), Ordering::Relaxed);
	crate::omni_spawn::register(); // [b105 AMR2b] ABI 1.8 moby_spawn_like
	rac_engine::omni::game_ext::set_program(crate::omni_bind::PROGRAM); // [b86 O] relocate / loaded_level answer for the program in RAM
	rac_engine::omni::game::set(crate::omni_bind::game()); // [b70 U2] the record of the disc that runs
	rac_engine::omni::init(crate::omni_bind::game(), c);
	// A table rebuild (every overlay load) voids the host's cache of the hands under hook entries and of the compiled-code spans a write is checked against.
	ee_oracle::ver::on_rebuild(rebuilt);
	rebuild_if_hooked(c);
	MODS_RUNNING.store(rac_engine::omni::live_settings::any_loaded(), Ordering::Relaxed); // [b104 FO RV4b-F2] no list built
}

/// [J2E3] The data-map sections of the disc that runs.
fn data_disc() -> rac_engine::omni::data_map::MapDisc {
	use rac_engine::omni::data_map::MapDisc;
	if crate::disc_usa::jp() {
		MapDisc::Jp
	} else if crate::disc_usa::usa() {
		MapDisc::Usa
	} else {
		MapDisc::Pal
	}
}

fn rebuilt(_ram: &[u8]) {
	rac_engine::omni::layer_rebuilt();
}

/// [b78 C] The registered relocatable hands the code table was last built with (built-in PC hooks + mod hooks).
static HANDS_SEEN: AtomicUsize = AtomicUsize::new(0);

/// [b78 C] Mod hooks are relocatable hands registered while the loader loads the mods (`omni::init`, or a later reload from the Mods page);
/// `Table::build` installs only the hands registered before it ran, and R&C2's table is rebuilt only when the code at a function entry
/// changes (`rec::level_key` is 0 for R&C2). So a savestate start, or a reload in the middle of a level, kept a table without the hooks
/// until the next level load (build 78 T: the hook counters stayed 0). Rebuild once when the number of hands grew; with no mod hook the
/// count grows once (the chain hand, [b109]) and the table is rebuilt once (same code, same RAM). No unwind [b78 review m1]: the hand test reads `c.rec` at
/// every compiled entry, so the new table takes effect at the next call (as `rec_flushed` swaps a table without unwinding), and an unwind
/// outside the host's `unwind::parked` check could lose a hook frame (b45 P1).
fn rebuild_if_hooked(c: &mut Cpu) {
	let n = ee_oracle::rec::reloc_hands().len();
	if n <= HANDS_SEEN.swap(n, Ordering::Relaxed) || c.rec.is_none() {
		return;
	}
	let lvl = ee_oracle::rec::level_key(&c.mem);
	c.rec = Some(Box::new(ee_oracle::rec::Table::build(&c.mem, lvl)));
	eprintln!("omni: code table rebuilt with {n} relocatable hand(s), so the mod hooks take effect now");
}

/// [b78 review m2] A script mod is running (refreshed about once a second from the loader's list). The pause page shows a mod's level
/// badges only then: a quick save made with a mod keeps its badge bytes in RAM, and loading it with the mod off must look as retail.
static MODS_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn mods_running() -> bool {
	MODS_RUNNING.load(Ordering::Relaxed)
}

/// Before the field runs, after the pad is set (`Machine::set_pad`): the mods' `on_pad` callbacks may change the report.
pub fn pad(c: &mut Cpu) {
	crate::omni_input::field(); // [b79 P2] the window's keys / mouse since the last field (off without mods)
	rac_engine::omni::pad(c);
}

/// After the field ran: events (level loaded / unloading, mode), the mods' `on_frame`, their draw list.
pub fn tick(c: &mut Cpu) {
	// [b79 SC] card events (saving / save_loaded / new_game); [b80 R m3] only while a mod is loaded (no RAM reads without mods)
	if MODS_RUNNING.load(Ordering::Relaxed) {
		rac_engine::omni::note_front(crate::omni_bind::card::front(&c.mem.ram));
	}
	rac_engine::omni::tick(c);
	rebuild_if_hooked(c); // [b78 C] a reload from the Mods page registers its hooks here
	let t = rac_engine::omni::tick_no();
	if t % 50 == 1 {
		MODS_RUNNING.store(rac_engine::omni::live_settings::any_loaded(), Ordering::Relaxed); // [b104 FO RV4b-F2] no list built
	}
}
