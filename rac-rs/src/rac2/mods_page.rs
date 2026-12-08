//! What a Mods page of R&C2 needs from the mod loader, as plain data (build 56 Q5): the installed script / native mods with their switch,
//! and the switches. No menu code is here (the modern menu's Mods page is Q3's / a later batch's); it is the data side R&C1's `pcmods.rs`
//! builds its rows from, on the game-neutral `texpack::store::Store` (the launcher's `active.txt`) so the launcher and the game agree.
//!
//! Switching a script / native mod applies at the next start (the loader starts once per run, as in R&C1); the file is written at once.

use rac_engine::texpack::active::Master;
use rac_engine::texpack::store::Store;

/// One installed script / native mod.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModRow {
	pub id: String,
	pub name: String,
	pub on: bool,
}

/// The mod loader can run here: its library is next to the exe and `RAC_OMNI` is not 0. Without it script mods are not offered (texture
/// packs never need it).
pub fn loader_ready() -> bool {
	rac_engine::omni::game_ext::loader_available()
}

/// The script / native mods of a store, in the store's order.
pub fn rows(store: &Store) -> Vec<ModRow> {
	store.mods.iter().filter(|m| Master::of_kind(&m.kind) == Master::Mods).map(|m| ModRow { id: m.id.clone(), name: m.name.clone(), on: store.is_on(&m.id) }).collect()
}

/// The "Load mods" master tick.
pub fn master_on(store: &Store) -> bool {
	store.masters.is_on(Master::Mods)
}

/// [b63] The installed texture packs (PCSX2 packs too), in the store's order. They need no loader: the engine reads them at each level
/// load (`texpack::refresh` from `prepared::prepare`), so a switch applies at the next planet.
pub fn packs(store: &Store) -> Vec<ModRow> {
	store.mods.iter().filter(|m| Master::of_kind(&m.kind) == Master::Textures).map(|m| ModRow { id: m.id.clone(), name: m.name.clone(), on: store.is_on(&m.id) }).collect()
}

/// [b63] The "Texture packs" master tick.
pub fn packs_on(store: &Store) -> bool {
	store.masters.is_on(Master::Textures)
}

/// Switches one mod and writes `active.txt`.
pub fn set(store: &mut Store, id: &str, on: bool) -> std::io::Result<()> {
	store.set_mod(id, on);
	store.save()
}

/// The mods folder as a store (None outside an install without `RAC_MODS_DIR`).
pub fn load() -> Option<Store> {
	rac_engine::texpack::mods::mods_root().map(|r| Store::load(&r))
}

/// What the Mods tab shows, as one number: the loader state, the master tick and every listed mod (id, name, switch). [b58 A]
fn signature() -> u64 {
	use std::hash::{Hash, Hasher};
	let mut h = std::collections::hash_map::DefaultHasher::new();
	loader_ready().hash(&mut h);
	match load() {
		Some(st) => (true, master_on(&st), rows(&st), packs_on(&st), packs(&st)).hash(&mut h),
		None => false.hash(&mut h),
	}
	h.finish()
}

/// [b59 S] Review R4: a CHEAP change test of the mods folder, no manifest is parsed and no warning printed: the loader state, and for the
/// folder, `active.txt` and every entry its name, kind and modified time (a mod's own `mod.json` / `omni-mod.json` too). Only when this
/// number changed does `live_menu` pay for one `Store::load`.
fn cheap_stamp() -> u64 {
	use std::hash::{Hash, Hasher};
	let mut h = std::collections::hash_map::DefaultHasher::new();
	loader_ready().hash(&mut h);
	if let Some(root) = rac_engine::texpack::mods::mods_root() {
		folder_stamp(&root, &mut h);
	}
	h.finish()
}

fn folder_stamp(root: &std::path::Path, h: &mut impl std::hash::Hasher) {
	use std::hash::Hash;
	let mut one = |p: &std::path::Path, h: &mut dyn std::hash::Hasher| {
		let md = std::fs::metadata(p).ok();
		md.as_ref().map(|m| (m.len(), m.is_dir(), m.modified().ok())).hash(&mut HasherRef(h));
	};
	one(&root.join("active.txt"), h);
	let mut names: Vec<_> = std::fs::read_dir(root).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default();
	names.sort();
	for p in names {
		p.file_name().hash(&mut HasherRef(h));
		one(&p, h);
		if p.is_dir() {
			for f in ["mod.json", "omni-mod.json"] {
				one(&p.join(f), h);
			}
		}
	}
}

/// `&mut dyn Hasher` as a `Hasher` (so `Hash::hash` can take it).
struct HasherRef<'a>(&'a mut dyn std::hash::Hasher);

impl std::hash::Hasher for HasherRef<'_> {
	fn finish(&self) -> u64 {
		self.0.finish()
	}
	fn write(&mut self, bytes: &[u8]) {
		self.0.write(bytes)
	}
}

/// (shown rows number, cheap stamp, last check, the table).
type Live = Option<(u64, u64, std::time::Instant, &'static rac_engine::ui::UiMenu)>;
static LIVE: std::sync::Mutex<Live> = std::sync::Mutex::new(None);

/// [b58 A] The modern menu's table: built on the first ask, rebuilt when the mods folder changed (a mod added or removed, a switch
/// changed by the launcher, the loader library found). The folder is looked at once every 2 seconds at most, by a cheap stamp (names and
/// modified times, [b59 S]); only a changed stamp pays for a full `Store::load` (whose warnings are therefore printed once per change,
/// not every 2 s). A menu that is open keeps the table it was opened with, the next opening shows the new rows.
pub fn live_menu(build: impl FnOnce() -> &'static rac_engine::ui::UiMenu) -> &'static rac_engine::ui::UiMenu {
	let mut g = LIVE.lock().unwrap_or_else(|e| e.into_inner());
	let now = std::time::Instant::now();
	if let Some((sig, stamp, at, m)) = g.as_mut() {
		if at.elapsed() < std::time::Duration::from_secs(2) {
			return m;
		}
		*at = now;
		let st = cheap_stamp();
		if st == *stamp {
			return m;
		}
		*stamp = st;
		let s = signature();
		if s == *sig {
			return m;
		}
		let menu = build();
		*g = Some((s, st, now, menu));
		return menu;
	}
	let (st, s) = (cheap_stamp(), signature());
	let menu = build();
	*g = Some((s, st, now, menu));
	menu
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tmp(name: &str) -> std::path::PathBuf {
		let d = std::env::temp_dir().join(format!("rac2_mods_page_{name}_{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&d);
		std::fs::create_dir_all(&d).unwrap();
		d
	}

	#[test]
	fn a_script_mod_is_listed_switched_and_written_in_the_launchers_format() {
		let root = tmp("rows");
		std::fs::create_dir_all(root.join("hello")).unwrap();
		std::fs::write(root.join("hello").join("omni-mod.json"), r#"{"id":"hello","name":"Hello"}"#).unwrap();
		let mut store = Store::load(&root);
		let r = rows(&store);
		assert_eq!(r.len(), 1);
		assert_eq!((r[0].id.as_str(), r[0].on), ("hello", false));
		set(&mut store, "hello", true).unwrap();
		let again = Store::load(&root);
		assert!(rows(&again)[0].on && master_on(&again));
		assert!(std::fs::read_to_string(root.join("active.txt")).unwrap().contains("hello"));
		let _ = std::fs::remove_dir_all(&root);
	}

	/// [b63] A PCSX2 texture pack (mod.json kind "textures", the launcher's import) is listed as a pack, not as a script mod, and its
	/// switch and the "Texture packs" master tick are written in the launcher's format.
	#[test]
	fn a_texture_pack_is_listed_and_switched_apart_from_the_script_mods() {
		let root = tmp("packs");
		std::fs::create_dir_all(root.join("hd").join("textures")).unwrap();
		let game = rac_engine::pack::get().mods.game;
		std::fs::write(root.join("hd").join("mod.json"), format!(r#"{{"format":1,"id":"hd","name":"HD pack","game":"{game}","kind":"textures","serials":["SCUS-97268"],"source":"pcsx2"}}"#)).unwrap();
		std::fs::create_dir_all(root.join("hello")).unwrap();
		std::fs::write(root.join("hello").join("omni-mod.json"), r#"{"id":"hello","name":"Hello"}"#).unwrap();
		let mut store = Store::load(&root);
		let p = packs(&store);
		assert_eq!(p.iter().map(|m| (m.id.as_str(), m.name.as_str(), m.on)).collect::<Vec<_>>(), [("hd", "HD pack", false)]);
		assert!(rows(&store).iter().all(|m| m.id != "hd"), "a pack is not a script mod row");
		set(&mut store, "hd", true).unwrap();
		store.masters.set(Master::Textures, false);
		store.save().unwrap();
		let again = Store::load(&root);
		assert!(packs(&again)[0].on && !packs_on(&again) && master_on(&again));
		let _ = std::fs::remove_dir_all(&root);
	}

	/// [b59 S] R4: the cheap stamp changes when a mod folder appears, a manifest changes or `active.txt` changes, and not otherwise.
	#[test]
	fn the_cheap_stamp_follows_the_folder() {
		use std::hash::Hasher;
		let root = tmp("stamp");
		let stamp = |r: &std::path::Path| {
			let mut h = std::collections::hash_map::DefaultHasher::new();
			folder_stamp(r, &mut h);
			h.finish()
		};
		let s0 = stamp(&root);
		assert_eq!(s0, stamp(&root), "no change, same stamp");
		std::fs::create_dir_all(root.join("hello")).unwrap();
		let s1 = stamp(&root);
		assert_ne!(s0, s1, "a mod folder appeared");
		std::fs::write(root.join("hello").join("omni-mod.json"), r#"{"id":"hello"}"#).unwrap();
		let s2 = stamp(&root);
		assert_ne!(s1, s2, "a manifest appeared");
		std::fs::write(root.join("active.txt"), "hello
").unwrap();
		assert_ne!(s2, stamp(&root), "the switch file changed");
		let _ = std::fs::remove_dir_all(&root);
	}
}
