//! [b56 R] The Game tab's Fast travel row and the Mods tab of R&C2's modern Options (R&C1: modern_menu/rows_game.rs, retail/pcmods.rs).
//! - `fasttravel` (Off / On, default Off = retail's whole flight; options key `fasttravel`, `fast_travel::on` / `apply`).
//! - Mods tab: "Load mods" (`mods_load`, the launcher's master tick) and one On / Off row per installed script mod (`mod_<id>`), both
//!   through `mods_page` (the launcher's `active.txt`); they apply at the next start (the row note says so). The row list is built once
//!   (the menu table is built once: `modern_menu::menu`), from the mods folder as it is then. Without the loader library only the master
//!   row shows, with the reason in its description, and nothing is written. Not a setting of the options file: `get` / `set` here.
//! - [b63] then "Texture packs" (`texpacks_load`, the launcher's Textures master tick) and one On / Off row per installed texture pack
//!   (`texpack_<id>`, PCSX2 packs too): no loader needed, they apply at the next planet (the engine re-reads `active.txt` per level load).
use crate::modern_rows::{row, NO, TOG};
use rac_engine::pcopts::PcOptions;
use rac_engine::texpack::store::Store;
use rac_engine::ui::{Cost, UiRow, UiSection, T5};
use std::sync::Mutex;

/// [b57 M] Whether the Fast travel row works. False until package F proves the black-trip fix (build 56: On kept the whole trip
/// black): the row stays in the list with a note, keeps its stored value, and the game acts as if it were Off (host/game.rs gates
/// `fast_travel::field` with this). Flip it to true when the fix is proven.
/// [b57 coordinator] true since package F stage 3: live trips to Siberius and Notak on a find-out exe arrive with retail's landing
/// scene, control and HUD (runs scratch_rc2_b42\b57\F\runs\on9, on10 against off7, off8).
pub const fn fast_travel_ready() -> bool {
	true
}

const NOT_READY: T5 = [
	"Not ready in this build: the whole flight plays, whatever this says.",
	"Pas pr\u{e8}t dans cette version : tout le vol est jou\u{e9}, quel que soit ce r\u{e9}glage.",
	"In dieser Version noch nicht fertig: der ganze Flug wird gespielt, egal was hier steht.",
	"A\u{fa}n no est\u{e1} listo en esta versi\u{f3}n: se reproduce todo el vuelo, sea cual sea este ajuste.",
	"Non ancora pronto in questa versione: si vede tutto il volo, qualunque sia questa impostazione.",
];

pub static FAST_TRAVEL: [UiRow; 2] = [UiRow {
	note: if fast_travel_ready() { None } else { Some(NOT_READY) },
	..row(
	"fasttravel",
	TOG,
	["Fast travel", "Voyage rapide", "Schnellreise", "Viaje r\u{e1}pido", "Viaggio rapido"],
	[
		"Cuts the wait at the end of the ship's flight between planets (about 3 to 4 seconds) once the next planet has loaded. Off plays the whole flight.",
		"Coupe l'attente \u{e0} la fin du vol du vaisseau entre les plan\u{e8}tes (environ 3 \u{e0} 4 secondes) d\u{e8}s que la suivante est charg\u{e9}e. Non joue tout le vol.",
		"K\u{fc}rzt das Warten am Ende des Schiffsflugs zwischen Planeten (etwa 3 bis 4 Sekunden), sobald der n\u{e4}chste geladen ist. Aus spielt den ganzen Flug.",
		"Acorta la espera al final del vuelo de la nave entre planetas (unos 3 a 4 segundos) en cuanto carga el siguiente. No reproduce todo el vuelo.",
		"Riduce l'attesa alla fine del volo della nave tra i pianeti (circa 3-4 secondi) appena il successivo \u{e8} caricato. No riproduce tutto il volo.",
	],
	NO,
	0,
	Cost::None,
	None,
)}, REFILL];

/// [b127 P3] "Refill all ammo" (R&C1's row `refill`, key `buyall`, default On; rac1/modern_menu/rows_camera.rs VENDOR). Off = retail's
/// vendor: no Buy all ammo row, no focus on it, Square starts nothing (`modern_vendor_buyall::enabled`).
pub const REFILL: UiRow = row(
	"refill",
	TOG,
	["Refill all ammo", "Tout recharger", "Alle Munition auff\u{fc}llen", "Rellenar toda la munici\u{f3}n", "Ricarica tutte le munizioni"],
	[
		"At a vendor, one button fills the ammo of every weapon.",
		"Chez un vendeur, un seul bouton remplit les munitions de chaque arme.",
		"Beim H\u{e4}ndler f\u{fc}llt eine Taste die Munition jeder Waffe auf.",
		"Con un vendedor, un bot\u{f3}n rellena la munici\u{f3}n de cada arma.",
		"Da un venditore, un tasto ricarica le munizioni di ogni arma.",
	],
	NO,
	1, // On by default (`PcOptions::buyall_on`)
	Cost::None,
	None,
);

pub const S_GAMEPLAY: T5 = ["Gameplay", "Jeu", "Spiel", "Juego", "Gameplay"];
pub const T_GAME: T5 = ["Game", "Jeu", "Spiel", "Juego", "Gioco"];
pub const T_MODS: T5 = ["Mods", "Mods", "Mods", "Mods", "Mod"];
const S_MODS: T5 = ["Mods", "Mods", "Mods", "Mods", "Mod"];
const LOAD_MODS: T5 = ["Load mods", "Charger les mods", "Mods laden", "Cargar mods", "Carica mod"];
const NEXT_START: T5 = ["Applies at the next start", "S'applique au prochain d\u{e9}marrage", "Gilt ab dem n\u{e4}chsten Start", "Se aplica en el pr\u{f3}ximo inicio", "Si applica al prossimo avvio"];
const MASTER_DESC: T5 = [
	"Turns every script mod on or off. The mods below choose which ones run.",
	"Active ou coupe tous les mods de script. Les mods ci-dessous choisissent lesquels tournent.",
	"Schaltet alle Skript-Mods ein oder aus. Die Mods darunter bestimmen, welche laufen.",
	"Activa o desactiva todos los mods de script. Los mods de abajo eligen cu\u{e1}les se ejecutan.",
	"Attiva o disattiva tutti i mod di script. I mod qui sotto scelgono quali vengono eseguiti.",
];
const NO_LOADER: T5 = [
	"The mod loader (omniloader.dll) was not found next to the game, so script mods cannot run. Install it with the launcher.",
	"Le chargeur de mods (omniloader.dll) est introuvable \u{e0} c\u{f4}t\u{e9} du jeu : les mods de script ne peuvent pas tourner. Installez-le avec le lanceur.",
	"Der Mod-Lader (omniloader.dll) fehlt neben dem Spiel, Skript-Mods k\u{f6}nnen nicht laufen. Installiere ihn mit dem Launcher.",
	"No se encontr\u{f3} el cargador de mods (omniloader.dll) junto al juego; los mods de script no pueden ejecutarse. Inst\u{e1}lalo con el lanzador.",
	"Il caricatore di mod (omniloader.dll) non \u{e8} accanto al gioco, quindi i mod di script non possono girare. Installalo con il launcher.",
];
const MOD_DESC: T5 = [
	"Runs this script mod from the next start on (when Load mods is On).",
	"Lance ce mod de script d\u{e8}s le prochain d\u{e9}marrage (si Charger les mods est sur Oui).",
	"Startet diesen Skript-Mod ab dem n\u{e4}chsten Start (wenn Mods laden Ein ist).",
	"Ejecuta este mod de script desde el pr\u{f3}ximo inicio (si Cargar mods est\u{e1} en S\u{ed}).",
	"Esegue questo mod di script dal prossimo avvio (se Carica mod \u{e8} su S\u{ec}).",
];

/// The mods folder as a store, loaded once with the table and kept in step with the switches.
static STORE: Mutex<Option<Store>> = Mutex::new(None);

fn store() -> std::sync::MutexGuard<'static, Option<Store>> {
	STORE.lock().unwrap_or_else(|e| e.into_inner())
}

fn leak(s: String) -> &'static str {
	Box::leak(s.into_boxed_str())
}

/// [b63] The texture pack rows: the "Texture packs" master (`texpacks_load`) and one row per installed pack (`texpack_<id>`). They need
/// no loader and apply at the next planet (the engine re-reads `active.txt` at each level load), as R&C1's Mods page (retail/pcmods.rs).
const TEXPACKS_LOAD: &str = "texpacks_load";
const TEXPACK_: &str = "texpack_";
const PACKS: T5 = ["Texture packs", "Packs de textures", "Texturpakete", "Paquetes de texturas", "Pacchetti di texture"];
const NEXT_PLANET: T5 = ["Applies at the next planet", "S'applique \u{e0} la prochaine plan\u{e8}te", "Gilt ab dem n\u{e4}chsten Planeten", "Se aplica en el pr\u{f3}ximo planeta", "Si applica al prossimo pianeta"];
const PACKS_DESC: T5 = [
	"Uses the texture packs switched on below, including packs made for PCSX2. Changes show at the next planet.",
	"Utilise les packs de textures activ\u{e9}s ci-dessous, y compris ceux faits pour PCSX2. Les changements apparaissent \u{e0} la prochaine plan\u{e8}te.",
	"Verwendet die unten eingeschalteten Texturpakete, auch solche f\u{fc}r PCSX2. \u{c4}nderungen gelten ab dem n\u{e4}chsten Planeten.",
	"Usa los paquetes de texturas activados abajo, tambi\u{e9}n los hechos para PCSX2. Los cambios se ven en el pr\u{f3}ximo planeta.",
	"Usa i pacchetti di texture attivati qui sotto, anche quelli fatti per PCSX2. Le modifiche si vedono al prossimo pianeta.",
];
const PACK_DESC: T5 = [
	"Uses this texture pack from the next planet on (when Texture packs is On).",
	"Utilise ce pack de textures d\u{e8}s la prochaine plan\u{e8}te (si Packs de textures est sur Oui).",
	"Verwendet dieses Texturpaket ab dem n\u{e4}chsten Planeten (wenn Texturpakete Ein ist).",
	"Usa este paquete de texturas desde el pr\u{f3}ximo planeta (si Paquetes de texturas est\u{e1} en S\u{ed}).",
	"Usa questo pacchetto di texture dal prossimo pianeta (se Pacchetti di texture \u{e8} su S\u{ec}).",
];

/// [b64 m6] The master's note while the mods folder holds no texture pack.
const NO_PACKS: T5 = [
	"No texture pack in the mods folder",
	"Aucun pack de textures dans le dossier mods",
	"Kein Texturpaket im Ordner mods",
	"Ning\u{fa}n paquete de texturas en la carpeta mods",
	"Nessun pacchetto di texture nella cartella mods",
];

/// [b57 A] The row note while the loader library is absent (the rows keep their value; nothing is written).
const NOT_AVAILABLE: T5 = [
	"Not available: omniloader.dll is missing",
	"Indisponible : omniloader.dll est introuvable",
	"Nicht verf\u{fc}gbar: omniloader.dll fehlt",
	"No disponible: falta omniloader.dll",
	"Non disponibile: manca omniloader.dll",
];

/// [b17 L] The row note of a native mod with hooks while the loader library is older than ABI 1.9 (engine `omni::old_loader`): the
/// game refuses it (it would fault on the game thread); the row is greyed, its value kept.
const OLD_LOADER: T5 = [
	"Needs a newer omniloader.dll: update it in the launcher",
	"Exige un omniloader.dll plus r\u{e9}cent : mettez-le \u{e0} jour dans le launcher",
	"Braucht eine neuere omniloader.dll: im Launcher aktualisieren",
	"Necesita un omniloader.dll m\u{e1}s reciente: actual\u{ed}zalo en el launcher",
	"Serve un omniloader.dll pi\u{f9} recente: aggiornalo nel launcher",
];

/// The Mods tab's section (built once): the master row and ONE row per installed script mod (name + On / Off, [b57 A] m12). Without the
/// loader library ([b57 A] m11) every row stays in the list with its stored value but carries the "not available" note and writes nothing.
pub fn mods_section() -> UiSection {
	let loaded = crate::mods_page::load();
	let ready = crate::mods_page::loader_ready();
	let note = if ready { NEXT_START } else { NOT_AVAILABLE };
	let mut rows = vec![row("mods_load", TOG, LOAD_MODS, if ready { MASTER_DESC } else { NO_LOADER }, NO, 1, Cost::None, None)];
	rows[0].note = Some(note);
	rac_engine::ui::live::set_dim(rows[0].id, !ready); // [b59 M2] no loader: the rows are greyed, keep their value
	if let Some(st) = &loaded {
		for m in crate::mods_page::rows(st) {
			let name = leak(m.name.clone());
			let mut r = row(leak(format!("mod_{}", m.id)), TOG, [name; 5], MOD_DESC, NO, 0, Cost::None, None);
			// [b17 L] an old loader library refuses this native mod (hooks): the reason instead of "next start", greyed.
			let old = ready && rac_engine::omni::old_loader::refuses(&m.id);
			r.note = Some(if old { OLD_LOADER } else { note });
			rac_engine::ui::live::set_dim(r.id, !ready || old);
			rows.push(r);
		}
	}
	// [b63] the texture packs: no loader needed, applied at the next planet. [b64 m6] With no pack installed the master has no
	// effect: greyed with the "no pack" note, its value kept (grey-out rule).
	let packs = loaded.as_ref().map(crate::mods_page::packs).unwrap_or_default();
	let mut master = row(TEXPACKS_LOAD, TOG, PACKS, PACKS_DESC, NO, 1, Cost::None, None);
	master.note = Some(if packs.is_empty() { NO_PACKS } else { NEXT_PLANET });
	rac_engine::ui::live::set_dim(master.id, packs.is_empty());
	rows.push(master);
	for m in packs {
		let name = leak(m.name.clone());
		let mut r = row(leak(format!("{TEXPACK_}{}", m.id)), TOG, [name; 5], PACK_DESC, NO, 0, Cost::None, None);
		r.note = Some(NEXT_PLANET);
		rac_engine::ui::live::set_dim(r.id, false);
		rows.push(r);
	}
	*store() = loaded;
	UiSection { title: S_MODS, rows: Box::leak(rows.into_boxed_slice()) }
}

/// `get` of the Mods tab's rows (None = not one of them).
pub fn mods_value(id: &str) -> Option<i32> {
	let g = store();
	if id == "mods_load" {
		return Some(g.as_ref().is_none_or(crate::mods_page::master_on) as i32);
	}
	if id == TEXPACKS_LOAD {
		return Some(g.as_ref().is_none_or(crate::mods_page::packs_on) as i32);
	}
	let id = id.strip_prefix("mod_").or_else(|| id.strip_prefix(TEXPACK_))?;
	Some(g.as_ref().is_some_and(|s| s.is_on(id)) as i32)
}

/// [b63] `set` of the texture pack rows (no loader needed); false = not one of them.
fn packs_set(id: &str, v: i32) -> bool {
	let master = id == TEXPACKS_LOAD;
	let Some(pack) = (if master { Some("") } else { id.strip_prefix(TEXPACK_) }) else { return false };
	let mut g = store();
	let Some(s) = g.as_mut() else { return true };
	let r = if master {
		s.masters.set(rac_engine::texpack::active::Master::Textures, v != 0);
		s.save()
	} else {
		crate::mods_page::set(s, pack, v != 0)
	};
	if let Err(e) = r {
		eprintln!("rac2: mods: cannot save {id}: {e}");
	}
	true
}

/// `set` of the Mods tab's rows; false = not one of them. Writes `active.txt` at once; script mods: nothing without the loader.
pub fn mods_set(id: &str, v: i32) -> bool {
	if packs_set(id, v) {
		return true;
	}
	let master = id == "mods_load";
	if !master && !id.starts_with("mod_") {
		return false;
	}
	if !crate::mods_page::loader_ready() {
		return true;
	}
	let mut g = store();
	let Some(s) = g.as_mut() else { return true };
	let r = if master {
		s.masters.set(rac_engine::texpack::active::Master::Mods, v != 0);
		s.save()
	} else {
		crate::mods_page::set(s, &id[4..], v != 0)
	};
	if let Err(e) = r {
		eprintln!("rac2: mods: cannot save {id}: {e}");
	}
	true
}

/// The options-file rows of this file.
pub fn value(o: &PcOptions, id: &str) -> Option<i32> {
	match id {
		"fasttravel" => Some(crate::fast_travel::on(o) as i32),
		"refill" => Some(o.buyall_on() as i32),
		_ => None,
	}
}

pub fn apply(o: &mut PcOptions, id: &str, v: i32) -> bool {
	match id {
		"fasttravel" => {
			crate::fast_travel::apply(o, v != 0);
		}
		"refill" => o.buyall = Some(v != 0),
		_ => return false,
	}
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fast_travel_is_off_on_a_new_file_and_round_trips() {
		let mut o = PcOptions::new();
		assert_eq!(value(&o, "fasttravel"), Some(0));
		assert!(apply(&mut o, "fasttravel", 1));
		let o2 = PcOptions::parse(&o.to_text());
		assert_eq!((value(&o2, "fasttravel"), o2.extra_get("fasttravel")), (Some(1), Some("on")));
		assert!(apply(&mut o, "fasttravel", 0) && o.extra_get("fasttravel").is_none(), "Off removes the key (retail)");
		assert!(!apply(&mut o, "fog", 1) && value(&o, "fog").is_none());
	}

	#[test]
	fn refill_row_round_trips_the_buyall_key_and_is_on_by_default() {
		let mut o = PcOptions::new();
		assert_eq!((value(&o, "refill"), REFILL.def), (Some(1), 1), "a new file: Buy all ammo on");
		assert!(apply(&mut o, "refill", 0) && value(&o, "refill") == Some(0) && !o.buyall_on());
		let o2 = PcOptions::parse(&o.to_text());
		assert_eq!((value(&o2, "refill"), o2.buyall), (Some(0), Some(false)));
		assert!(apply(&mut o, "refill", 1) && PcOptions::parse(&o.to_text()).buyall_on());
		assert_eq!(FAST_TRAVEL[1].id, "refill");
	}

	#[test]
	fn fast_travel_row_carries_the_not_ready_note_while_it_is_not_ready() {
		assert_eq!(FAST_TRAVEL[0].note.is_some(), !fast_travel_ready());
		assert_eq!(FAST_TRAVEL[0].def, 0, "the stored value stays: the row is only a note while it is not ready");
	}

	#[test]
	fn the_mods_rows_are_not_options_file_rows() {
		assert!(!mods_set("fog", 1) && mods_value("fog").is_none());
		let sec = mods_section();
		assert_eq!(sec.rows[0].id, "mods_load");
		let script = |r: &&UiRow| r.id == "mods_load" || r.id.starts_with("mod_");
		// [b57 A] a script row always has a note: "applies at the next start" with the loader, "not available" without it.
		// [b17 L] a native mod with hooks under a loader older than ABI 1.9: the "newer omniloader.dll" note, greyed.
		let ready = crate::mods_page::loader_ready();
		let old = |r: &UiRow| ready && r.id.strip_prefix("mod_").is_some_and(rac_engine::omni::old_loader::refuses);
		let want = |r: &UiRow| if old(r) { OLD_LOADER } else if ready { NEXT_START } else { NOT_AVAILABLE };
		assert!(sec.rows.iter().filter(script).all(|r| r.note == Some(want(r))));
		// [b59 M2] the script rows are dim exactly while the loader is missing (or, [b17 L], too old for this mod)
		assert!(sec.rows.iter().filter(script).all(|r| rac_engine::ui::live::dim(r.id) == (!ready || old(r))));
		// [b63] the texture pack rows follow the script rows, "applies at the next planet"; a pack row is never dim (no loader needed).
		// [b64 m6] the master is dim, with the "no pack" note, exactly while no pack is installed.
		let packs: Vec<&UiRow> = sec.rows.iter().filter(|r| !script(r)).collect();
		assert_eq!(packs[0].id, TEXPACKS_LOAD);
		let none = packs.len() == 1;
		assert_eq!((packs[0].note, rac_engine::ui::live::dim(TEXPACKS_LOAD)), (Some(if none { NO_PACKS } else { NEXT_PLANET }), none));
		assert!(packs[1..].iter().all(|r| r.id.starts_with(TEXPACK_) && r.note == Some(NEXT_PLANET) && !rac_engine::ui::live::dim(r.id)));
		assert!(mods_value(TEXPACKS_LOAD).is_some() && mods_value("texpack_nothing").is_some());
	}
}
