//! [PC] [b55 N5] R&C2's achievements (parity with R&C1's `rac1/trophies.rs`; the engine half is `engine/achievements.rs`, the list is
//! the PS3 "Going Commando HD" trophy set, research `rac2/notes_achievements.md`). This file is the list (`DEFS`) and the detector
//! (`read`, once per field from the game thread with the retail RAM, read only). Every address is fixed in the boot data (below
//! 0x1b0000, the same in every level), PAL SCES-516.07.
//!
//! Only triggers read in code or data are here (the others are in the notes under "left out"):
//! - skill points: the byte `0x1a7ae8 + k`, k = the position in retail's own skill list. The list menu (boot code, FUN_002cfb48 area,
//!   Ghidra line 83649) draws the title of index k from the table at 0x26ccd8 (6 bytes per entry: title text id 3128 + k,
//!   description id 3158 + k) and colours it by the flag byte of the same k; the table was read from the disc ELF. The names below
//!   are the retail titles of that table.
//! - platinum ("Gold" on PAL) bolts found: nonzero bytes of `0x19b2f8 .. +0x70`, capped at 40 (FUN_002b1930, the planet panel's count).
//! - bolts picked up in all (never lowered by spending): i32 at 0x1a7a94 (bolt pickup code, line 60854; kept over New Game+).
//! - [b64 A] items by the retail item-record table (0xe0 per record, ELF 0x239ba0, name text id at +8; notes section 9): owned byte
//!   `0x1a7b80 + item` of item 44 "RYNO II" and 43 "Zodiac" (the byte the pause Weapons page and retail FUN_00346428 test); the
//!   armour is the slot-map byte of item 6, written by FUN_00288910(6, worn tier) = the record `tier` steps down the chain
//!   6 -> 56 Tetrafiber -> 57 Duraplate -> 58 Electrosteel -> 59 Carbonox Armor (record +0x4a links, read from the disc ELF).
//! - [b64 A] Museum Tour: the level word 0x1a7a78 is 21 (the level whose text ids 0xb5a / 0xb40 read "Dantopia" / "Insomniac Museum").
//! - [b64 A] Challenge Mode: byte 0x1a7a92 != 0. FUN_002df760 (the New Game+ start: keeps weapons, skill points, bolts) is the only
//!   code that raises it (`+1`, c:90944); retail's own challenge test (c:39817) and the bolt multiplier (c:60703) read it.
//! Left out because no trigger is proven: Mutation Complete (the final boss is on Yeedil, level 20: no recording reaches it, the boot
//! code has no boss flag and the level-20 overlay writes nothing into the save block but the play timer; the level-done byte becomes
//! 2 on any trip away from a level, c:100678). Notes section 9.
use rac_engine::achievements::{AchPack, Def, Grade, Reading};

pub static PACK: AchPack = AchPack { game: "rac2", defs: &DEFS, read, icons: crate::ach_icons::SET };

const fn t(id: &'static str, name: &'static str, desc: &'static str, grade: Grade, max: u32) -> Def {
	Def { id, name, desc, grade, hidden: false, max, platinum: false }
}

use Grade::{Bronze as B, Gold as G, Silver as S};

/// How an entry is detected.
#[derive(Clone, Copy)]
enum Kind {
	/// Skill-point byte 0x1a7ae8 + k.
	Skill(usize),
	/// All skill points (count of nonzero bytes, retail's cap 30).
	Skills,
	/// Platinum bolts found (cap 40).
	PlatBolts,
	/// Bolts picked up in all >= goal.
	Bolts(u32),
	Platinum,
	/// Planets unlocked on the Galactic Map: nonzero flag bytes 0x1a7c51..+13 (the map's own unlock flags).
	Planets(u32),
	/// Weapon cells owned (`WEAPON_ITEMS`, owned byte 0x1a7b80 + item).
	WeaponsOwned(u32),
	/// Weapon cells whose slot-map byte names another record (an evolved weapon).
	Evolved(u32),
	/// Armour tier bought: slot-map byte of item 6 minus 55 (records 56..59).
	Armor(u32),
	/// Nanotech (maximum health) word 0x1a7a88 >= goal.
	Nano(u32),
	/// [b64 A] Owned byte 0x1a7b80 + item (items by the retail record names: 43 Zodiac, 44 RYNO II).
	Owned(usize),
	/// [b64 A] The level word is this level now (21 = the Insomniac Museum).
	AtLevel(i32),
	/// [b64 A] Challenge Mode started: the New Game+ count byte 0x1a7a92 is nonzero.
	Challenge,
}
use Kind::*;

pub static DEFS: [Def; 47] = [
	Def { id: "he_went_commando", name: "He Went Commando", desc: "Obtain all the other achievements", grade: Grade::Platinum, hidden: false, max: 0, platinum: true },
	t("platinum_power", "Platinum Power", "Collect all 40 Platinum Bolts", G, 40),
	t("super_skilled", "Super Skilled", "Master all 30 skill points", G, 30),
	t("destruction_time", "Destruction Time", "Own every weapon, fully upgraded", G, 0),
	t("bolts_to_trade", "I Got Bolts to Trade", "Collect 2,000,000 bolts", G, 2_000_000),
	t("challenge_mode", "Commando Again", "Finish the game and start Challenge Mode", G, 0),
	t("wrench_ninja_2", "Wrench Ninja II: Massacre", "Kill all the enemies on Joba with the wrench, without dying", S, 0),
	t("nano_max", "Nano to the Max", "Max out your nanotech", S, 0),
	t("thats_impossible", "That's Impossible!", "Win the Impossible challenge in the Megacorp games", S, 0),
	t("nice_ride", "Nice Ride", "Buy every weapon, shield and upgrade for the ship", S, 0),
	t("bolted_down", "Bolted Down", "Collect 1,000,000 bolts", S, 1_000_000),
	t("midtown_insanity", "Midtown Insanity", "Grind the rails of Damosel without taking damage", S, 0),
	t("wrench_ninja", "Wrench Ninja: Blade to Blade", "Defeat Chainblade using only the wrench", S, 0),
	t("now_its_time", "Now Its Time...", "Obtain the R.Y.N.O. II", S, 0),
	t("bfg", "BFG", "Obtain the Zodiac", S, 0),
	t("heal_your_chi", "Heal Your Chi", "Collect 100 crystals in the Tabora desert", B, 0),
	t("safety_deposit", "Safety Deposit", "Keep the 4 bank civilians on Damosel safe", B, 0),
	t("more_vandalism", "More Vandalism?", "Break every breakable in the Megacorp store on Oozla", B, 0),
	t("new_shoes", "Clank Needs a New Pair of Shoes", "Win 300 bolts and a skill point from the slot machines", B, 0),
	t("robo_rampage", "Robo Rampage", "Destroy every city building in the Dobbo boss battle", B, 0),
	t("bolt_scavenger_2", "Bolt Scavenger II", "Collect 100,000 bolts", B, 100_000),
	t("speed_demon", "Speed Demon", "Beat the Barlow hoverbike race in 2:10 or less", B, 0),
	t("prehistoric_rampage", "Prehistoric Rampage", "Shoot the pterodactyls on Oozla", B, 0),
	t("moon_child", "Be a Moon Child", "Mine all 101 moonstones on Grelbin", B, 0),
	t("two_b_hit", "2B Hit or Not 2B Hit", "Defeat the B2 Brawler without taking damage", B, 0),
	t("heavy_machinery", "Operate Heavy Machinery", "Destroy 10 robots with the cranes on Endako", B, 0),
	t("no_shocking", "No Shocking Developments", "Grind the power cable and the lumber yard on Boldan without damage", B, 0),
	t("more_bolts", "More Bolts?", "Collect 50,000 bolts", B, 50_000),
	t("snow_dan", "You Can Break a Snow Dan", "Blow up the snowman on Siberius", B, 0),
	t("bye_birdies", "Bye Bye Birdies", "Kill 12 birds on Joba", B, 0),
	t("my_hero", "You're My Hero", "Protect all the tourists from the squirrels on Todano", B, 0),
	t("try_to_sleep", "Try to Sleep", "Turn 16 squirrels into sheep on Todano", B, 0),
	t("moving_violation", "Moving Violation", "Shoot down 14 ships over Snivelak", B, 0),
	t("museum_tour", "Museum Tour", "Visit the Insomniac Museum", B, 0),
	t("yay_carbon", "Yay Carbon", "Obtain the Carbonox Armor", B, 0),
	t("space_tourist", "Space Tourist", "Unlock 5 planets on the Galactic Map", B, 5),
	t("galaxy_hopper", "Galaxy Hopper", "Unlock 10 planets on the Galactic Map", S, 10),
	t("across_galaxy", "Across the Galaxy", "Unlock all 13 planets on the Galactic Map", S, 13),
	t("armed_teeth", "Armed to the Teeth", "Own 10 weapons", B, 10),
	t("arms_dealer", "Arms Dealer", "Own 16 weapons", S, 16),
	t("full_arsenal", "Full Arsenal", "Own all 24 weapons", S, 24),
	t("evolving", "It's Evolving", "Evolve a weapon", B, 1),
	t("evolution_fan", "Evolution Fan", "Evolve 4 weapons", S, 4),
	t("suited_up", "Suited Up", "Buy an armour upgrade", B, 1),
	t("armour_collector", "Armour Collector", "Buy 3 armour upgrades", S, 3),
	t("nano_boosted", "Nano Boosted", "Raise your nanotech to 12", B, 12),
	t("nanotech_veteran", "Nanotech Veteran", "Raise your nanotech to 24", S, 24),
];

/// Parallel to `DEFS` (a test holds the ids together).
static KINDS: [(&str, Kind); 47] = [
	("he_went_commando", Platinum),
	("platinum_power", PlatBolts),
	("super_skilled", Skills),
	("destruction_time", Skill(26)),
	("bolts_to_trade", Bolts(2_000_000)),
	("challenge_mode", Challenge),
	("wrench_ninja_2", Skill(18)),
	("nano_max", Skill(23)),
	("thats_impossible", Skill(0)),
	("nice_ride", Skill(29)),
	("bolted_down", Bolts(1_000_000)),
	("midtown_insanity", Skill(7)),
	("wrench_ninja", Skill(1)),
	("now_its_time", Owned(RYNO_II)),
	("bfg", Owned(ZODIAC)),
	("heal_your_chi", Skill(5)),
	("safety_deposit", Skill(27)),
	("more_vandalism", Skill(15)),
	("new_shoes", Skill(25)),
	("robo_rampage", Skill(24)),
	("bolt_scavenger_2", Bolts(100_000)),
	("speed_demon", Skill(2)),
	("prehistoric_rampage", Skill(13)),
	("moon_child", Skill(6)),
	("two_b_hit", Skill(19)),
	("heavy_machinery", Skill(28)),
	("no_shocking", Skill(4)),
	("more_bolts", Bolts(50_000)),
	("snow_dan", Skill(16)),
	("bye_birdies", Skill(20)),
	("my_hero", Skill(10)),
	("try_to_sleep", Skill(22)),
	("moving_violation", Skill(11)),
	("museum_tour", AtLevel(MUSEUM)),
	("yay_carbon", Armor(4)),
	("space_tourist", Planets(5)),
	("galaxy_hopper", Planets(10)),
	("across_galaxy", Planets(13)),
	("armed_teeth", WeaponsOwned(10)),
	("arms_dealer", WeaponsOwned(16)),
	("full_arsenal", WeaponsOwned(24)),
	("evolving", Evolved(1)),
	("evolution_fan", Evolved(4)),
	("suited_up", Armor(1)),
	("armour_collector", Armor(3)),
	("nano_boosted", Nano(12)),
	("nanotech_veteran", Nano(24)),
];

/// The 24 cells of the pause Weapons page (item ids, `modern_grid::WEAPONS`), the owned byte is `OWNED + item`.
const WEAPON_ITEMS: [usize; 24] = [30, 42, 22, 24, 23, 41, 26, 45, 31, 29, 37, 27, 28, 25, 32, 16, 18, 12, 53, 14, 17, 43, 44, 9];

const LEVEL: usize = 0x1a7a78;
const LIFETIME: usize = 0x1a7a94;
const SKILLS: usize = 0x1a7ae8;
const PLAT: usize = 0x19b2f8;
const PLANETS: usize = 0x1a7c51;
const OWNED: usize = 0x1a7b80;
const SLOT_MAP: usize = 0x1395e8;
const NANO: usize = 0x1a7a88;
/// [b64 A] The New Game+ (Challenge Mode) count byte (+2 of the word 0x1a7a90).
const CHALLENGE: usize = 0x1a7a92;
/// [b64 A] Item ids by the retail record names (record +8 = text id: 0xa84 "RYNO II", 0xa91 "Zodiac").
const RYNO_II: usize = 44;
const ZODIAC: usize = 43;
/// [b64 A] Level word of the Insomniac Museum.
const MUSEUM: i32 = 21;
const MIN_RAM: usize = 0x1a7d00;

/// Every retail RAM range this file reads (base, length); documentation and a test, all below 0x1b0000.
pub const ADDRS: [(usize, usize); 9] =
	[(LEVEL, 4), (LIFETIME, 4), (SKILLS, 32), (PLAT, 112), (PLANETS, 13), (OWNED, 64), (SLOT_MAP, 64), (NANO, 4), (CHALLENGE, 1)];

/// The detector. None while RAM is not a game (too short, level word out of range).
pub fn read(ram: &[u8]) -> Option<Vec<Reading>> {
	if ram.len() < MIN_RAM {
		return None;
	}
	let w = |a: usize| i32::from_le_bytes([ram[a], ram[a + 1], ram[a + 2], ram[a + 3]]);
	if !(0..=26).contains(&w(crate::disc_usa::va(LEVEL))) {
		return None;
	}
	let nz = |a: usize, n: usize| ram[a..a + n].iter().filter(|&&b| b != 0).count() as u32;
	let skills = nz(crate::disc_usa::va(SKILLS), 30);
	let plat = nz(crate::disc_usa::va(PLAT), 112).min(40);
	let bolts = w(crate::disc_usa::va(LIFETIME)).max(0) as u32;
	let planets = nz(crate::disc_usa::va(PLANETS), 13);
	let owned = WEAPON_ITEMS.iter().filter(|&&i| ram[crate::disc_usa::va(OWNED) + i] != 0).count() as u32;
	// The slot map is only read once it is a map (items that never change are still themselves: not on the title / before a load).
	let map_ok = [1usize, 2, 3, 4, 5, 7, 8].iter().all(|&i| ram[crate::disc_usa::va(SLOT_MAP) + i] as usize == i);
	let evolved = if map_ok { WEAPON_ITEMS.iter().filter(|&&i| evolved_rec(ram[crate::disc_usa::va(SLOT_MAP) + i], i)).count() as u32 } else { 0 };
	let armor = if map_ok && (56..=59).contains(&ram[crate::disc_usa::va(SLOT_MAP) + 6]) { u32::from(ram[crate::disc_usa::va(SLOT_MAP) + 6]) - 55 } else { 0 };
	let nano = w(crate::disc_usa::va(NANO)).clamp(0, 99) as u32;
	let level = w(crate::disc_usa::va(LEVEL));
	Some(
		KINDS
			.iter()
			.map(|(_, k)| match *k {
				Skill(i) => cond(ram[crate::disc_usa::va(SKILLS) + i] != 0),
				Skills => count(skills, 30),
				PlatBolts => count(plat, 40),
				Bolts(goal) => count(bolts.min(goal), goal),
				Platinum => Reading::default(),
				Planets(g) => count(planets.min(g), g),
				WeaponsOwned(g) => count(owned.min(g), g),
				Evolved(g) => count(evolved.min(g), g),
				Armor(g) => count(armor.min(g), g),
				Nano(g) => count(nano.min(g), g),
				Owned(i) => cond(ram[crate::disc_usa::va(OWNED) + i] != 0),
				AtLevel(l) => cond(level == l),
				Challenge => cond(ram[crate::disc_usa::va(CHALLENGE)] != 0),
			})
			.collect(),
	)
}

/// [b56 Q1] (review minor 8) A weapon cell is evolved when its slot-map byte is ANOTHER record in the evolved range 56..=79 (the
/// identity region past the 56 base items; the bank's evolved records are 60, 66, 68, 71, 74): a zero byte (unowned, shared
/// record) or an old identity / base value never counts.
fn evolved_rec(rec: u8, item: usize) -> bool {
	usize::from(rec) != item && (56..=79).contains(&rec)
}

fn cond(met: bool) -> Reading {
	Reading { met, ..Reading::default() }
}

fn count(n: u32, goal: u32) -> Reading {
	Reading { met: n >= goal, progress: n, epoch: None }
}

/// 0 = the file was not asked for yet, 1 = a helper thread loads it, 2 = loaded ([b56 Q1] review minor 7: the first load, which can
/// wait for a launcher that holds the file for up to 240 ms, never runs on the game thread).
static PAUSE_UP: AtomicBool = AtomicBool::new(false);
static PRELOAD: AtomicU8 = AtomicU8::new(0);

/// The game thread's call every field (host/game.rs). `from_state`: the session started from a savestate dir that is not a player's own
/// quick load (`RAC2_STATE` without a parent: the state launchers share `achievements.json` with the real game): latched as cheated,
/// as Debug mode is. `real_play`: the field is part of a player's session (not a lockstep, replay or scripted run, no movie, past the
/// boot); only then the detector runs (R&C1: `!front && !booting`, `field_gs.rs`).
pub fn field(ram: &[u8], real_play: bool, from_state: bool) {
	// [b56 Q1] The pause root is up NOW (the newest field). The display's `Scene::paused` is the HELD scene from before the pause
	// (host/freeze.rs), so it was false all through a pause: the hint never showed, `open` was refused and the engine closed the list.
	let page_test = page_test(); // [b57 A]
	PAUSE_UP.store((real_play || page_test) && crate::modern_screen::pause_up(ram), Ordering::Relaxed);
	let dbg = crate::options::debug_mode();
	// [b60 S] R7: one cause for "achievements are off" (Debug mode beats the old quick save beats any other state start)
	let why = cause_of(dbg, crate::states::markerless_quick_save());
	rac_engine::achievements::note_cheats_why(dbg || from_state || page_test, dbg, why);
	if !real_play && !page_test {
		return;
	}
	match PRELOAD.load(Ordering::Acquire) {
		0 => {
			PRELOAD.store(1, Ordering::Release);
			let spawned = std::thread::Builder::new().name("rac2-ach-load".into()).spawn(|| {
				rac_engine::achievements::field(&[]); // too short to read: only loads the file
				PRELOAD.store(2, Ordering::Release);
			});
			if spawned.is_err() {
				PRELOAD.store(2, Ordering::Release);
			}
		}
		// [b57 A] the page test only loads the file (read-only: cheated is latched above) and never runs the detector
		2 if !real_play => {}
		2 => rac_engine::achievements::field(ram),
		_ => {}
	}
}

/// [b60 S] The cause value of this field's latch (pure): Debug mode first, then a quick save without the own-play mark, else a
/// plain state / test start.
fn cause_of(debug: bool, old_save: bool) -> rac_engine::achievements::CheatCause {
	use rac_engine::achievements::CheatCause as C;
	if debug {
		C::Debug
	} else if old_save {
		C::OldSave
	} else {
		C::Other
	}
}

/// [b57 A] TEST ONLY: `RAC2_ACH_PAGE_TEST=1` lets a scripted tour run (never real play) show and open the Achievements page: the
/// pause state reaches the page, the file is loaded, the session is latched "cheated" (so nothing unlocks and nothing is written),
/// the detector never runs. Read from the process environment only (not pc_options.txt), set by no launcher; ENV.md.
fn page_test() -> bool {
	static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
	*ON.get_or_init(|| std::env::var("RAC2_ACH_PAGE_TEST").is_ok_and(|v| v.trim() == "1"))
}

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU8, Ordering};

static PAUSED: AtomicBool = AtomicBool::new(false);
/// The modern page shows the open list this display frame (`modern_ach.rs`; the HUD list then stays away).
static HOSTED: AtomicBool = AtomicBool::new(false);
/// Pad buttons of the last field while the hosted page was up (edges), and the Circle / Triangle that closed it and are still down.
static LAST: AtomicU16 = AtomicU16::new(0);
static EAT: AtomicU16 = AtomicU16::new(0);
/// Fields the up / down direction has been held on the hosted page (its auto-repeat).
static HOLD: AtomicU8 = AtomicU8::new(0);

/// -1 up, 1 down, 0 none: the d-pad or the left stick (`s` = [rx, ry, lx, ly]; |byte - 0x7f| > 0x2f).
fn vert(b: u16, s: [u8; 4]) -> i32 {
	let ly = i32::from(s[3]) - 0x7f;
	if b & P_UP != 0 || ly < -0x2f {
		-1
	} else if b & P_DOWN != 0 || ly > 0x2f {
		1
	} else {
		0
	}
}

const P_SELECT: u16 = 0x100;
static SELECT_DOWN: AtomicBool = AtomicBool::new(false);
const P_L1: u16 = 0x04;
const P_R1: u16 = 0x08;
const P_TRIANGLE: u16 = 0x10;
const P_CIRCLE: u16 = 0x20;
const P_LEFT: u16 = 0x8000;
const P_RIGHT: u16 = 0x2000;
const P_UP: u16 = 0x1000;
const P_DOWN: u16 = 0x4000;

/// Cards the page shows now (the banner of a cheated session takes one).
fn page_size() -> usize {
	crate::modern_ach::CARDS - usize::from(rac_engine::achievements::cheated())
}

fn rows() -> usize {
	rac_engine::achievements::list_view().map_or(0, |v| v.rows.len())
}

/// The modern pause page is the picture ([b56 Q1] review minor 9: also while the list is closed, so the engine's HUD hint line does
/// not draw over the page's own Achievements tab and hint bar; it hosts the open list too).
fn hosted_now() -> bool {
	crate::modern_screen::facts().is_some_and(|f| f.kind == crate::modern_screen::Kind::Pause)
}

/// The display frame's call (host/frame.rs): the pop-up, the hint and the list (the engine's HUD list unless the modern page hosts it),
/// and the pause state the window's key handler reads.
pub fn draw(hud: &mut Vec<rac_engine::overlay::Quad>, w: f32, h: f32, paused: bool, ui_open: bool) {
	let paused = paused || PAUSE_UP.load(Ordering::Relaxed); // [b56 Q1] see `field`
	PAUSED.store(paused, Ordering::Relaxed);
	let hosted = paused && hosted_now();
	HOSTED.store(hosted, Ordering::Relaxed);
	rac_engine::achievements::set_hosted(hosted);
	rac_engine::achievements::hold_toast(ui_open);
	rac_engine::achievements::draw(hud, w, h, paused);
}

/// The Achievements button under the pause root's tabs was clicked (host/screens.rs): open the list.
pub fn open() {
	if PAUSED.load(Ordering::Relaxed) && !rac_engine::achievements::is_open() {
		rac_engine::achievements::open();
	}
}

/// The window's key (host.rs, after the Debug keys): true = taken. F6 opens the list on the pause root; its keys move the hosted page's
/// focus (the engine's own list handles them when the HUD list is the picture).
pub fn key(k: winit::keyboard::KeyCode, pressed: bool, repeat: bool) -> bool {
	use winit::keyboard::KeyCode as K;
	let ach = rac_engine::achievements::is_open() && HOSTED.load(Ordering::Relaxed);
	if !ach || k == K::F6 {
		return rac_engine::achievements::ui_key(k, pressed, repeat, PAUSED.load(Ordering::Relaxed));
	}
	let (page, n) = (page_size(), rows());
	let step = match k {
		K::ArrowUp => 1,
		K::ArrowDown => 2,
		K::PageUp | K::ArrowLeft => 3,
		K::PageDown | K::ArrowRight => 4,
		K::Home => 5,
		K::End => 6,
		K::Escape => 7,
		_ => return false,
	};
	if pressed {
		let p = page as isize;
		match step {
			1 => rac_engine::achievements::move_focus(-1, page, n),
			2 => rac_engine::achievements::move_focus(1, page, n),
			3 => rac_engine::achievements::move_focus(-p, page, n),
			4 => rac_engine::achievements::move_focus(p, page, n),
			5 => rac_engine::achievements::move_focus(isize::MIN, page, n),
			6 => rac_engine::achievements::move_focus(isize::MAX, page, n),
			_ if !repeat => rac_engine::achievements::close(),
			_ => {}
		}
	}
	true
}

/// The game thread's pad each field (host/game.rs): while the list is open the game gets a neutral pad. The hosted page's own moves:
/// Up / Down a card, Left / Right / L1 / R1 a page, Triangle / Circle close.
pub fn pad(b: u16, s: [u8; 4]) -> (u16, [u8; 4]) {
	const NEUTRAL: (u16, [u8; 4]) = (0, [0x80; 4]);
	if rac_engine::achievements::is_open() && HOSTED.load(Ordering::Relaxed) {
		let new = b & !LAST.swap(b, Ordering::Relaxed);
		if new & (P_TRIANGLE | P_CIRCLE) != 0 {
			rac_engine::achievements::close();
			EAT.store(b & (P_TRIANGLE | P_CIRCLE), Ordering::Relaxed);
		} else {
			let (page, n) = (page_size(), rows());
			let p = page as isize;
			// [b85 N] rac-rs2#22 ("cannot be navigated with a controller"): the left stick walks the cards like the d-pad (dead zone as
			// retail's pad writer), and a held direction repeats (one card on the press, after 20 fields every 4th).
			let dir = vert(b, s);
			let hold = if dir != 0 { HOLD.load(Ordering::Relaxed).saturating_add(1) } else { 0 };
			HOLD.store(hold, Ordering::Relaxed);
			let d = if dir != 0 && (hold == 1 || (hold > 20 && hold % 4 == 0)) {
				dir as isize
			} else if new & (P_LEFT | P_L1) != 0 {
				-p
			} else if new & (P_RIGHT | P_R1) != 0 {
				p
			} else {
				0
			};
			if d != 0 {
				rac_engine::achievements::move_focus(d, page, n);
			}
		}
		return NEUTRAL;
	}
	LAST.store(0, Ordering::Relaxed);
	HOLD.store(0, Ordering::Relaxed);
	// [b56 Q1] Select (the keyboard's M) on the modern pause root opens the list: the pad's way in (the tab row of the pause menu wraps
	// after SPECIAL, retail's own rows). The press is the list's, not the game's.
	let fresh_select = b & P_SELECT != 0 && !SELECT_DOWN.swap(true, Ordering::Relaxed);
	if b & P_SELECT == 0 {
		SELECT_DOWN.store(false, Ordering::Relaxed);
	}
	if fresh_select && PAUSED.load(Ordering::Relaxed) && HOSTED.load(Ordering::Relaxed) {
		open();
		EAT.fetch_or(P_SELECT, Ordering::Relaxed);
		return NEUTRAL;
	}
	let eat = EAT.load(Ordering::Relaxed) & b;
	EAT.store(eat, Ordering::Relaxed);
	if eat != 0 || rac_engine::achievements::ui_pad(b, s) {
		NEUTRAL
	} else {
		(b, s)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// [b60 S] R7: one cause value; Debug mode is never blamed on the save.
	#[test]
	fn the_cheat_cause_puts_debug_mode_before_the_old_save() {
		use rac_engine::achievements::CheatCause as C;
		assert_eq!(cause_of(true, true), C::Debug);
		assert_eq!(cause_of(true, false), C::Debug);
		assert_eq!(cause_of(false, true), C::OldSave);
		assert_eq!(cause_of(false, false), C::Other);
	}

	#[test]
	fn the_stick_and_the_dpad_walk_the_page_vertically() {
		assert_eq!(vert(0, [0x80; 4]), 0);
		assert_eq!(vert(P_UP, [0x80; 4]), -1);
		assert_eq!(vert(0, [0x80, 0x80, 0x80, 0x10]), -1);
		assert_eq!(vert(0, [0x80, 0x80, 0x80, 0xf0]), 1);
		assert_eq!(vert(0, [0x80, 0x80, 0x80, 0x90]), 0, "inside the dead zone");
	}

	fn ram() -> Vec<u8> {
		vec![0; 0x1b0000]
	}
	fn set32(r: &mut [u8], a: usize, v: i32) {
		r[a..a + 4].copy_from_slice(&v.to_le_bytes());
	}
	fn get(r: &[u8], id: &str) -> Reading {
		let i = DEFS.iter().position(|d| d.id == id).unwrap();
		read(r).unwrap()[i]
	}

	#[test]
	fn the_list_is_consistent() {
		assert_eq!(DEFS.len(), 47);
		for (d, (id, _)) in DEFS.iter().zip(&KINDS) {
			assert_eq!(d.id, *id);
		}
		let mut ids: Vec<_> = DEFS.iter().map(|d| d.id).collect();
		ids.sort();
		ids.dedup();
		assert_eq!(ids.len(), DEFS.len(), "ids are unique");
		assert_eq!(DEFS.iter().filter(|d| d.platinum).count(), 1);
		// A skill index is used by one entry only, and stays inside the 30 retail skill points.
		let mut ks: Vec<usize> = KINDS.iter().filter_map(|(_, k)| if let Skill(i) = k { Some(*i) } else { None }).collect();
		let n = ks.len();
		ks.sort();
		ks.dedup();
		assert_eq!(ks.len(), n);
		assert!(ks.iter().all(|&k| k < 30));
		assert!(ADDRS.iter().all(|&(a, l)| a + l < 0x1b0000));
	}

	#[test]
	fn no_game_no_reading_and_nothing_in_a_fresh_game() {
		let mut r = ram();
		assert!(read(&r[..1000]).is_none());
		set32(&mut r, LEVEL, 99);
		assert!(read(&r).is_none());
		set32(&mut r, LEVEL, -1);
		assert!(read(&r).is_none());
		set32(&mut r, LEVEL, 3);
		assert!(read(&r).unwrap().iter().all(|x| !x.met));
	}

	#[test]
	fn each_skill_unlocks_only_its_entry() {
		let mut r = ram();
		set32(&mut r, LEVEL, 3);
		let ks: Vec<(&str, usize)> = KINDS.iter().filter_map(|(id, k)| if let Skill(i) = k { Some((*id, *i)) } else { None }).collect();
		for (id, k) in &ks {
			let before = read(&r).unwrap();
			r[SKILLS + k] = 1;
			let after = read(&r).unwrap();
			let changed: Vec<_> = (0..DEFS.len()).filter(|&i| before[i].met != after[i].met).map(|i| DEFS[i].id).collect();
			assert_eq!(changed, vec![*id], "skill {k}");
		}
		// 23 skills set: Super Skilled is not met and counts them; all 30 meet it.
		assert!(!get(&r, "super_skilled").met && get(&r, "super_skilled").progress == 23);
		for i in 0..30 {
			r[SKILLS + i] = 1;
		}
		assert!(get(&r, "super_skilled").met && get(&r, "super_skilled").progress == 30);
		r[SKILLS + 30] = 1; // the two bytes after the 30 skills are not skills
		assert_eq!(get(&r, "super_skilled").progress, 30);
	}

	#[test]
	fn story_weapon_armour_and_nano_triggers() {
		let mut r = ram();
		set32(&mut r, LEVEL, 4);
		set32(&mut r, NANO, 4);
		for i in 0..80 {
			r[SLOT_MAP + i] = i as u8; // identity map = nothing evolved
		}
		let met = |r: &[u8], id: &str| get(r, id).met;
		assert!(read(&r).unwrap().iter().all(|x| !x.met));
		// planets: flag 0 is not a planet, 14+ neither
		r[PLANETS - 1] = 1;
		r[PLANETS + 13] = 1;
		assert_eq!(get(&r, "space_tourist").progress, 0);
		for i in 0..4 {
			r[PLANETS + i] = 1;
		}
		assert!(!met(&r, "space_tourist"));
		r[PLANETS + 4] = 1;
		assert!(met(&r, "space_tourist") && !met(&r, "galaxy_hopper"));
		for i in 0..13 {
			r[PLANETS + i] = 1;
		}
		assert!(met(&r, "galaxy_hopper") && met(&r, "across_galaxy") && get(&r, "across_galaxy").progress == 13);
		// weapons: only the 24 cell items count; item 3 (a gadget) does not
		r[OWNED + 3] = 1;
		for &i in &WEAPON_ITEMS[..9] {
			r[OWNED + i] = 1;
		}
		assert_eq!(get(&r, "armed_teeth").progress, 9);
		r[OWNED + WEAPON_ITEMS[9]] = 1;
		assert!(met(&r, "armed_teeth") && !met(&r, "arms_dealer"));
		for &i in &WEAPON_ITEMS[..16] {
			r[OWNED + i] = 1;
		}
		assert!(met(&r, "arms_dealer") && !met(&r, "full_arsenal"));
	for &i in &WEAPON_ITEMS {
		r[OWNED + i] = 1;
	}
	assert!(met(&r, "full_arsenal") && get(&r, "full_arsenal").progress == 24);
		// evolved weapon: map byte != item; item 10 (not a cell) does not count
		r[SLOT_MAP + 30] = 17; // a record below the evolved range (a stray byte) is no evolution
	assert!(!met(&r, "evolving"));
	r[SLOT_MAP + 30] = 0; // nor an empty one
	assert!(!met(&r, "evolving"));
	r[SLOT_MAP + 30] = 30;
	r[SLOT_MAP + 10] = 74;
		assert!(!met(&r, "evolving"));
		r[SLOT_MAP + 30] = 60;
		assert!(met(&r, "evolving") && !met(&r, "evolution_fan"));
		r[SLOT_MAP + 26] = 68;
		r[SLOT_MAP + 23] = 66;
		r[SLOT_MAP + 42] = 71;
		assert!(met(&r, "evolution_fan"));
		// armour tier: item 6 maps to record 56..59
		assert!(!met(&r, "suited_up"));
		r[SLOT_MAP + 6] = 56;
		assert!(met(&r, "suited_up") && !met(&r, "armour_collector"));
		r[SLOT_MAP + 6] = 58; // Electrosteel: the third upgrade, not yet the Carbonox Armor
		assert!(met(&r, "armour_collector") && get(&r, "armour_collector").progress == 3 && !met(&r, "yay_carbon"));
		r[SLOT_MAP + 6] = 59;
		assert!(met(&r, "armour_collector") && get(&r, "armour_collector").progress == 3 && met(&r, "yay_carbon"));
		r[SLOT_MAP + 6] = 90; // outside the armour records: nothing
		assert!(!met(&r, "suited_up") && !met(&r, "yay_carbon"));
		r[SLOT_MAP + 6] = 59;
		r[SLOT_MAP + 1] = 0; // a map that is not a map (title, load): no armour at all
		assert!(!met(&r, "yay_carbon"));
		r[SLOT_MAP + 1] = 1;
		// nanotech
		set32(&mut r, NANO, 11);
		assert!(!met(&r, "nano_boosted"));
		set32(&mut r, NANO, 12);
		assert!(met(&r, "nano_boosted") && !met(&r, "nanotech_veteran"));
		set32(&mut r, NANO, 24);
		assert!(met(&r, "nanotech_veteran"));
		set32(&mut r, NANO, -3);
		assert_eq!(get(&r, "nano_boosted").progress, 0);
	}

	#[test]
	fn platinum_bolts_count_nonzero_bytes_capped() {
		let mut r = ram();
		set32(&mut r, LEVEL, 2);
		for i in 0..39 {
			r[PLAT + i] = 1;
		}
		assert!(!get(&r, "platinum_power").met);
		assert_eq!(get(&r, "platinum_power").progress, 39);
		r[PLAT + 39] = 7;
		assert!(get(&r, "platinum_power").met);
		for i in 40..112 {
			r[PLAT + i] = 1;
		}
		assert_eq!(get(&r, "platinum_power").progress, 40, "retail caps at 40");
		r[PLAT + 112] = 1;
		assert_eq!(get(&r, "platinum_power").progress, 40, "byte 112 is outside the 28 groups");
	}

	#[test]
	fn lifetime_bolts_and_not_the_bolts_in_hand() {
		let mut r = ram();
		set32(&mut r, LEVEL, 2);
		set32(&mut r, 0x1a7a80, 5_000_000); // the bolts in hand are not the lifetime total
		assert!(!get(&r, "more_bolts").met);
		set32(&mut r, LIFETIME, 49_999);
		assert!(!get(&r, "more_bolts").met);
		assert_eq!(get(&r, "more_bolts").progress, 49_999);
		set32(&mut r, LIFETIME, 50_000);
		assert!(get(&r, "more_bolts").met && !get(&r, "bolt_scavenger_2").met);
		set32(&mut r, LIFETIME, 1_000_000);
		assert!(get(&r, "bolted_down").met && get(&r, "bolt_scavenger_2").met && !get(&r, "bolts_to_trade").met);
		set32(&mut r, LIFETIME, 9_000_000);
		let g = get(&r, "bolts_to_trade");
		assert!(g.met && g.progress == 2_000_000, "the counter stops at its goal");
		set32(&mut r, LIFETIME, -5);
		assert_eq!(get(&r, "more_bolts").progress, 0);
	}

	/// [b64 A] The new entries of build 64: each flips on its own byte only.
	#[test]
	fn ryno_zodiac_museum_and_challenge_mode() {
		let mut r = ram();
		set32(&mut r, LEVEL, 18);
		let only = |r: &[u8], before: &[Reading]| -> Vec<&str> {
			let after = read(r).unwrap();
			(0..DEFS.len()).filter(|&i| before[i].met != after[i].met).map(|i| DEFS[i].id).collect()
		};
		let b = read(&r).unwrap();
		r[OWNED + 44] = 1;
		assert_eq!(only(&r, &b), vec!["now_its_time"]);
		let b = read(&r).unwrap();
		r[OWNED + 43] = 1;
		assert_eq!(only(&r, &b), vec!["bfg"]);
		// the neighbours of the two weapons (Gravity Bomb 42, Shield Charger 45) are not them
		let mut q = ram();
		set32(&mut q, LEVEL, 18);
		q[OWNED + 42] = 1;
		q[OWNED + 45] = 1;
		assert!(!get(&q, "bfg").met && !get(&q, "now_its_time").met);
		// the museum: only while the level word is 21
		let b = read(&r).unwrap();
		set32(&mut r, LEVEL, MUSEUM);
		assert_eq!(only(&r, &b), vec!["museum_tour"]);
		set32(&mut r, LEVEL, 20);
		assert!(!get(&r, "museum_tour").met);
		// Challenge Mode: the count byte, not its neighbours in the same word
		let b = read(&r).unwrap();
		r[CHALLENGE - 1] = 5;
		r[CHALLENGE + 1] = 5;
		assert!(only(&r, &b).is_empty());
		r[CHALLENGE] = 1;
		assert_eq!(only(&r, &b), vec!["challenge_mode"]);
		r[CHALLENGE] = 3;
		assert!(get(&r, "challenge_mode").met);
	}
}
