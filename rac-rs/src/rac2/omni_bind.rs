//! R&C2's part of the mod host (build 56 Q5; the engine's `omni` folder is game-neutral, R&C1's part is `rac1/omni_bind.rs`): the binding built into
//! the exe, the RAM words the host reads, and the readers that are R&C2 code. `RAC2` is handed to the host by `mods_omni::init`.
//!
//! What is here is only what rac2/notes_gamefacts.md proves [C]; everything else the R&C1 binding offers is "not available on this game" to a
//! script (the binding has no such field / hook, `call_game` has no specs, `host.raycast` answers "cannot test", `world_to_screen` fails):
//! - level word 0x1a7a78 (0..=26, `rc2::LEVEL`), 27 levels.
//! - game mode: its word is per level, found by rule (`pc_input::find_mode`); values as R&C1 (0 gameplay, 1 movie, 2 cutscene, 3 pause, 4 dialog,
//!   5 vendor, 6 ship, 7 screen) [I for the names: the same numbering; notes_gamefacts.md "game mode"]. No exit word is known: the level word
//!   changing counts as unloading (events.rs), a reload of the same level is not seen.
//! - [b58 O] the hero's record, position and basis rows (window `omni_dyn::HERO`), the hero state / group, the moby table (`omni.mobys` by class and
//!   distance; no enemy test, no registry: those queries answer -1), the `moby` struct. `omni_dyn.rs` maps the moving addresses.
//! - pause page ids, the camera, the attach matrices, the hero skeleton, hooks, game functions, the card events: not known for R&C2 (empty / None).

use rac_engine::omni::clash::Feature;
use rac_engine::omni::game::Game;
use rac_engine::omni::game_ext::Readers;

/// The binding text (mod interface 1.3): `omni/rac2.json` next to the exe overrides it.
pub const BINDING: &str = include_str!("omni_bind/rac2.json");

/// The one feature of ours a mod can replace: the keyboard table (`omni.take_input("keyboard")`); nothing else of R&C2's PC features has a hook
/// point to clash with yet.
pub static FEATURES: [Feature; 1] = [Feature { id: "rac-rs.kbm", label: "rac-rs keyboard table", hooks: &[], writes: &[], needs: &[] }];

fn rd32(ram: &[u8], at: usize) -> Option<u32> {
	ram.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The game mode of a RAM image by `pc_input::find_mode`'s rule; None when no place matches (boot, a load).
pub fn mode(ram: &[u8]) -> Option<u32> {
	crate::pc_input::find_mode(ram).and_then(|a| rd32(ram, a))
}

/// No level-loop exit word is known for R&C2.
pub fn exit(_ram: &[u8]) -> bool {
	false
}

/// [b57 A] (m13) The mode a script sees when no mode place matches (boot, a load) or the title menu runs: not one of `modes`, so the host
/// names it "unknown" and never "gameplay" (0).
pub const UNKNOWN_MODE: u32 = 0xffff;

/// The reader the host gets: `mode` with "unknown" for no place, and for the title menu (retail's mode word reads 0 there).
pub fn reader_mode(ram: &[u8]) -> Option<u32> {
	Some(reader_mode_of(mode(ram), crate::modern_screen::title_state(ram) == 4))
}

fn reader_mode_of(found: Option<u32>, title: bool) -> u32 {
	if title { UNKNOWN_MODE } else { found.unwrap_or(UNKNOWN_MODE) }
}

pub const READERS: Readers = Readers { mode: reader_mode, exit };

/// [b57 A] Host entries R&C2 does not bind: `omni.has("raycast")` and the like answer false (no line test, no game function specs, no camera).
pub static UNBOUND: [&str; 1] = ["call_game"]; // [b59 O] raycast (omni_cast.rs) and world_to_screen (`camera` below) are bound now

/// [b71 H] As R&C1 (`rac1/omni_bind.rs usa`): the disc that runs, so the loader tells mods "ntsc" on the USA disc and a mod's `games`
/// list means the same in both games (a mod made for `["pal"]` only does not load on USA).
fn usa() -> bool {
	crate::disc_usa::usa()
}

fn va(pal: u32) -> u32 {
	crate::disc_usa::va(pal) // [b70 U2] PAL: unchanged
}

fn pause_page(_ram: &[u8], _level_word: i32, _mode: u32) -> Option<u32> {
	None
}

type View = ([f32; 3], [f32; 3], [f32; 3], f32);

/// [b59 O] The render camera of this field as `world_to_screen` wants it: eye, forward, up and the tangent scalar. Eye and forward are
/// `aim_point::view` (basis column 2, eye +0x30 / 1024); up is minus basis column 1 (the view's down, as `scene::View::camera`); the vertical
/// tangent is half-screen-y / (y-scale x 32) like the native renderer's `tan_half`, divided by PROJ_Y_RATIO because the engine multiplies it back.
/// The horizontal field then widens with the window, as the renderer does [I]. None while the render state is not plausible.
pub fn camera_of(ram: &[u8]) -> Option<View> {
	let a = crate::aim_point::addrs(ram)?;
	let (eye, fwd) = crate::aim_point::view(ram, &a)?;
	let f = |at: u32| rac_formats::bytes::f32_at(ram, at as usize).ok();
	let up = [-f(a.basis + 0x04)?, -f(a.basis + 0x14)?, -f(a.basis + 0x24)?];
	let tan_v = f(a.half + 4)? / (f(a.proj + 0x14)? * crate::addrs::CAM_PROJ_UNIT);
	let scalar = tan_v / rac_engine::viewer::PROJ_Y_RATIO;
	(up.iter().all(|x| x.is_finite()) && scalar.is_finite() && scalar > 0.0).then_some((eye, fwd, up, scalar))
}

fn camera(ram: &[u8], _level: u32) -> Option<View> {
	camera_of(ram)
}

fn card(_c: &ee_oracle::cpu::Cpu, _tick: u64) -> Vec<rac_engine::omni::Event> {
	Vec::new()
}

/// [b70 U2] The record of both discs; `RAC2` (PAL) and `RAC2_USA` take it with their own RAM words, `game()` picks one.
const BASE: Game = Game {
	id: c"rac2",
	binding: BINDING,
	funcs: "",
	reloc: "",
	data_map: "",
	levels: 27,
	level_word: ee_oracle::rc2::LEVEL,
	exit_word: 0,
	mode_word: 0,
	modes: &[(0, "gameplay"), (1, "movie"), (2, "cutscene"), (3, "pause"), (4, "dialog"), (5, "vendor"), (7, "screen"), (6, "ship")],
	scene_modes: &[1, 2, 5],
	menu_mode: 3,
	pages: &[],
	// 0: no overlay global is mapped (the per-level shifts of R&C2's data are not known), so `relocate` answers "no run for this address".
	exe_data_end: 0,
	vblank_wait: 0,
	hero_cell: 0x18c130, // [b58 O] [C notes_gamefacts.md]: the hero moby pointer, every level
	hero_state: 0x18c134,
	death_states: &[],
	hero_pos: 0,
	attach_matrices: 0,
	attach_list: &[],
	pad_words: [0, 0],
	new_game_level: 0,
	ng_plus: "",
	seg_collide: "",
	seg_record: 0,
	features: &FEATURES,
	hook_writes: &[],
	keyboard_feature: 0,
	icons: &[],
	icon_ids: (1, 0),
	usa,
	va,
	pause_page,
	camera,
	card,
};
pub static RAC2: Game = BASE;
/// [b71 H] The USA disc (SCUS-97268): built once at run time (review A n1: no address literals), the RAM words and the binding's "ntsc"
/// column through the disc table (`disc_usa`), the "pal" column as it is. Window addresses (`omni_dyn`) are mapped at run time on both discs.
static RAC2_USA: std::sync::OnceLock<Game> = std::sync::OnceLock::new();

/// A boot-data address on the USA disc, None when the disc table does not know it (boot data is the same in every level's scope).
fn usa_boot(pal: u32) -> Option<u32> {
	// [b72 F m3] An overlay address is per level: the boot scope's answer would be right on no level, so the field does not exist.
	if pal & 0x1ff_ffff >= crate::disc_usa_map::OVL_LO {
		return None;
	}
	match crate::disc_usa::lookup(crate::disc_usa::SCOPE_BOOT, pal) {
		(u, true) => Some(u),
		_ => None,
	}
}

fn usa_game() -> Game {
	let w = |pal: u32| usa_boot(pal).unwrap_or(pal);
	let binding: &'static str = Box::leak(usa_binding(BINDING, usa_boot).unwrap_or_else(|_| BINDING.to_string()).into_boxed_str());
	Game { binding, level_word: w(BASE.level_word), hero_cell: w(BASE.hero_cell), hero_state: w(BASE.hero_state), ..BASE }
}

/// [b71 H] The binding for the USA disc: "ntsc" joins `discs`, and every base / field address outside the window (`omni::window`) gets
/// `map(pal)` as its "ntsc" value; an address the map does not know loses its "ntsc" value (the field "does not exist on this disc", never
/// a wrong word). Hook symbols, structs and the moby section (window cells) stay as they are.
pub fn usa_binding(text: &str, map: impl Fn(u32) -> Option<u32>) -> Result<String, String> {
	use rac_engine::omni::json::Json;
	let fix = |a: &mut Json| {
		let Json::Obj(v) = a else { return };
		let pal = v.iter().find(|(k, _)| k == "pal").and_then(|(_, x)| x.str()).and_then(hex);
		let Some(pal) = pal.filter(|&p| !rac_engine::omni::window::in_window(p)) else { return };
		v.retain(|(k, _)| k != "ntsc");
		if let Some(u) = map(pal) {
			v.push(("ntsc".into(), Json::Str(format!("0x{u:08X}"))));
		}
	};
	let mut j = rac_engine::omni::json::parse(text)?;
	let Json::Obj(top) = &mut j else { return Err("the binding is not an object".into()) };
	for (k, v) in top.iter_mut() {
		match (k.as_str(), v) {
			("discs", Json::Arr(d)) if !d.iter().any(|x| x.str() == Some("ntsc")) => d.push(Json::Str("ntsc".into())),
			("bases", Json::Obj(b)) => b.iter_mut().for_each(|(_, x)| fix(x)),
			("fields", Json::Arr(f)) => {
				for x in f.iter_mut() {
					if let Json::Obj(fv) = x {
						fv.iter_mut().filter(|(k, _)| k == "address").for_each(|(_, a)| fix(a));
					}
				}
			}
			_ => {}
		}
	}
	Ok(j.to_text())
}

fn hex(s: &str) -> Option<u32> {
	u32::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok()
}

/// The record of the disc that runs.
pub fn game() -> &'static Game {
	if crate::disc_usa::usa() { RAC2_USA.get_or_init(usa_game) } else { &RAC2 }
}

#[cfg(test)]
mod tests {
	/// [b71 H] The USA record: its words and the binding's "ntsc" column through the disc table, the level word = the oracle's USA one.
	#[test]
	fn usa_words_and_binding() {
		let g = super::usa_game();
		let w = |pal: u32| super::usa_boot(pal).expect("known on USA");
		assert_eq!(g.level_word, ee_oracle::rc2::LEVEL_USA);
		assert_eq!(g.level_word, w(super::RAC2.level_word));
		assert_eq!((g.hero_cell, g.hero_state), (w(super::RAC2.hero_cell), w(super::RAC2.hero_state)));
		assert_ne!(g.hero_cell, super::RAC2.hero_cell, "the USA hero cell moved");
		let pal = rac_engine::omni::binding::Binding::parse(super::BINDING).unwrap();
		let usa = rac_engine::omni::binding::Binding::parse(g.binding).expect("the USA binding parses");
		assert_eq!(pal.fields.len(), usa.fields.len());
		for (p, u) in pal.fields.iter().zip(&usa.fields) {
			assert_eq!((&p.name, p.pal), (&u.name, u.pal), "the pal column stays");
			if rac_engine::omni::window::in_window(p.pal) {
				assert_eq!(u.ntsc, p.ntsc, "{}: a window address stays", p.name);
			} else {
				assert!(p.pal & 0x1ff_ffff < crate::disc_usa_map::OVL_LO, "{}: a boot field, below OVL_LO", p.name);
				assert_eq!(u.ntsc, w(p.pal), "{}: every boot word is known on USA", p.name);
			}
		}
		let bolts = usa.fields.iter().find(|f| f.name == "bolts").unwrap();
		assert_ne!(bolts.ntsc, bolts.pal, "bolts moved on USA");
		assert!(g.binding.contains("\"ntsc\""), "ntsc is one of the discs");
		assert!(std::ptr::eq(super::game(), &super::RAC2));
		// R&C1's rule (engine layout.rs): the USA disc tells mods "ntsc", PAL "pal" (no native mod).
		assert_eq!(rac_engine::omni::layout::disc_string(true, None, false).0, "ntsc");
		assert_eq!(rac_engine::omni::layout::disc_string(false, None, false).0, "pal");
	}

	#[test]
	fn an_unknown_address_loses_its_ntsc_value() {
		let f = |n: &str, a: &str| format!("<\"name\":\"{n}\",\"type\":\"i32\",\"address\":<\"pal\":\"{a}\",\"ntsc\":\"{a}\">>");
		let t = format!("<\"discs\":[\"pal\"],\"fields\":[{},{}]>", f("a", "0x00100000"), f("b", "0x40E00010")).replace('<', "{").replace('>', "}");
		let out = super::usa_binding(&t, |p| (p != 0x10_0000).then_some(p + 4)).unwrap();
		let j = rac_engine::omni::json::parse(&out).unwrap();
		let f = j.get("fields").unwrap().arr();
		assert!(f[0].get("address").unwrap().get("ntsc").is_none());
		assert_eq!(f[1].get("address").unwrap().get("ntsc").and_then(|x| x.str()), Some("0x40E00010"));
		assert_eq!(j.get("discs").unwrap().arr().len(), 2);
	}
	use super::*;

	#[test]
	fn the_binding_parses_and_has_the_proven_words() {
		let b = rac_engine::omni::binding::Binding::parse(BINDING).expect("rac2.json parses");
		assert!(b.hooks.is_empty() && b.skeleton.is_none(), "no hook points and no hero skeleton for R&C2 yet");
		// [b58 O] the moby table and the hero's window fields
		let m = b.mobys.as_ref().expect("mobys section");
		assert!(!m.enemies && m.class == 0xaa && m.stride == 0x100 && m.dead_from == 0xfd && m.tail == 0xff);
		assert_eq!(m.cells, rac_engine::omni::window::OVERLAY_WINDOW + crate::omni_dyn::POOL);
		assert!(b.struct_offset("moby", "class") == Some(0xaa) && b.struct_offset("moby", "x") == Some(0x10));
		for f in ["hero.position.x", "hero.position.z", "hero.state", "omni.hero.moby", "rac2.hero.group", "omni.hero.health"] {
			assert!(b.has_field(f, true), "{f}");
		}
		let x = b.fields.iter().find(|f| f.name == "hero.position.x").unwrap();
		assert_eq!(x.pal, rac_engine::omni::window::OVERLAY_WINDOW + crate::omni_dyn::HERO + 0x10);
		for f in ["bolts", "rac2.level", "rac2.max_health", "rac2.hero.health", "rac2.hero.facing.x", "rac2.hero.facing.z"] {
			assert!(b.has_field(f, true), "{f}");
		}
		assert!(!b.has_field("omni.weapon.blaster.ammo", true), "an R&C1 field must not exist here");
	}

	#[test]
	fn the_mode_reader_follows_the_find_rule() {
		let mut ram = vec![0u8; 0x1b0000];
		assert_eq!(mode(&ram), None, "no place matches an empty RAM");
		// place 0x1a8f80: mode 3, previous mode 3, -2 at +8... the rule: previous <= 8 and (-2 at +8)
		let at = crate::disc_usa::va(0x1a8f80usize); // [b71 H] routed (PAL: unchanged)
		ram[at..at + 4].copy_from_slice(&3u32.to_le_bytes());
		ram[at + 4..at + 8].copy_from_slice(&0u32.to_le_bytes());
		ram[at + 8..at + 12].copy_from_slice(&(-2i32 as u32).to_le_bytes());
		assert_eq!(mode(&ram), Some(3));
		assert!(!exit(&ram));
	}

	/// [b57 A] m13: no place, or the title menu, is "unknown" (not in `modes`), never gameplay 0.
	#[test]
	fn no_place_and_the_title_are_unknown_not_gameplay() {
		assert_eq!(reader_mode_of(None, false), UNKNOWN_MODE);
		assert_eq!(reader_mode_of(Some(0), true), UNKNOWN_MODE);
		assert_eq!(reader_mode_of(Some(0), false), 0);
		assert_eq!(reader_mode_of(Some(3), false), 3);
		assert!(!RAC2.modes.iter().any(|m| m.0 == UNKNOWN_MODE));
		assert_eq!(reader_mode(&vec![0u8; 0x1b0000]), Some(UNKNOWN_MODE));
	}

	/// [b57 A] The capability query: the entries R&C2 cannot serve are declared unbound; R&C2 offers no data for them.
	#[test]
	fn unserved_entries_are_declared_unbound() {
		assert!(UNBOUND.contains(&"call_game") && !UNBOUND.contains(&"raycast") && !UNBOUND.contains(&"world_to_screen"));
		assert!(!rac_engine::omni::game_ext::has_seg_collide(&RAC2) && !rac_engine::omni::game_ext::present(RAC2.funcs));
	}

	#[test]
	fn the_game_part_is_consistent() {
		assert_eq!(RAC2.id().to_string(), "rac2");
		assert!(RAC2.keyboard_feature < RAC2.features.len());
		assert!(!rac_engine::omni::game_ext::scans_code(&RAC2) && !rac_engine::omni::game_ext::has_ng_plus(&RAC2));
	}

	/// [b59 O] On bank states (skipped without the bank): the hero is in front of the camera and projects inside the window; a point behind
	/// the eye is not in front; "right" of the projection agrees with the basis' first column.
	#[test]
	fn the_camera_projects_the_hero_on_the_bank() {
		use rac_engine::omni::draw_w2s::project;
		for state in ["0012", "0310"] {
			let Ok(ram) = std::fs::read(format!("E:/ratchet/rac2/states/fg1/{state}/eeMemory.bin")) else { return };
			let (eye, fwd, up, scalar) = camera_of(&ram).expect("a camera");
			let h = crate::omni_dyn::hero(&ram).unwrap();
			let p = [0, 4, 8].map(|k| f32::from_bits(rd32(&ram, h as usize + 0x10 + k).unwrap()));
			let tan_v = scalar * rac_engine::viewer::PROJ_Y_RATIO;
			let (xy, front) = project(eye, fwd, up, tan_v, 1280.0, 960.0, p);
			assert!(front, "state {state}: the hero is in front of the camera");
			assert!((0.0..1280.0).contains(&xy[0]) && (0.0..960.0).contains(&xy[1]), "state {state}: {xy:?}");
			let behind = [eye[0] - fwd[0] * 5.0, eye[1] - fwd[1] * 5.0, eye[2] - fwd[2] * 5.0];
			assert!(!project(eye, fwd, up, tan_v, 1280.0, 960.0, behind).1);
		}
	}
}
