//! [b78 A] R&C2's game art for the script mods' draw list (engine `omni/draw_art.rs`): the default font (so `omni.draw` text looks like
//! the game's own) and the item icons (`weapon.<name>`, `bolt`, ...). R&C1 hands the engine these from `rac1/host/hudart.rs publish_omni`;
//! R&C2 did not, so its mods drew with the built-in 5x7 font and no icons.
//!
//! Decoding runs with the level (`World::load`, a worker thread); `publish` runs on the render thread right after the world is installed
//! (`host/frame/world_build.rs install`): it uploads the pictures into the HUD texture slots (R&C2 uses none of them: its HUD is the
//! retail overlay picture) and tells `draw_art` which slot is which. Host-side tables only: no game RAM is touched.
//!
//! Where the pieces come from [C]: the font = font 1 of the level's three 256x128 sheets (`rac_formats::hud::level_fonts`), its glyph
//! table = the 232 four-byte entries {u, v, dy, advance} in the level overlay (`find_font_table`: located by the button cells 0x10..0x13,
//! which are the same on every level; the overlay moves the table per level); icons = the HUD sheets 0xea60 + n of the level (WAD banks,
//! `modern_icons_decode`), frame 0, colours doubled (the GS draws them at 2x), reached by item id through `WEAPON_CELLS`.
use crate::modern_icons_decode::{IconSet, WEAPON_CELLS};
use rac_engine::omni::draw_art::{self, defs, Art, Src};
use rac_formats::hud::Glyph;
use rac_formats::level::{Level, Texture};

/// The HUD sheet of the bolt counter's coin (frame 0) [C `modern_icons_decode` known_pixels].
pub const BOLT_SHEET: u16 = 0xea62;
/// Glyphs per font table [C notes_menus.md 3: tables 0x3a0 bytes apart].
const GLYPHS: usize = 232;

/// Named items for the mods: (item id, name, is a weapon). Base ids of the weapon cells and the evolved ids that share a cell's sheet
/// (names from the item records' text ids, `notes_fx_pool.md`). Items of the cells without a known name stay `item.<id>`.
pub const ICONS: [(u8, &str, bool); 24] = [
	(12, "bomb_glove", true),
	(14, "visibomb_gun", true),
	(22, "chopper", true),
	(23, "pulse_rifle", true),
	(24, "seeker_gun", true),
	(25, "hoverbomb_gun", true),
	(26, "blitz_gun", true),
	(27, "minirocket_tube", true),
	(28, "plasma_coil", true),
	(29, "lava_gun", true),
	(30, "lancer", true),
	(31, "synthenoid", true),
	(32, "spiderbot_glove", true),
	(37, "bouncer", true),
	(41, "miniturret_glove", true),
	(42, "gravity_bomb", true),
	(43, "zodiac", true),
	(44, "ryno_ii", true),
	(60, "heavy_lancer", true),
	(68, "blitz_cannon", true),
	(69, "megarocket_cannon", true),
	(70, "tetrabomb_gun", true),
	(71, "mini_nuke", true),
	(76, "heavy_bouncer", true),
];
/// The ids `omni.icon` names run over (draw_art builds `item.<id>` for every id of the range that has no name above).
pub const ICON_IDS: (u8, u8) = (9, 76);

/// The cell item whose sheet an item id draws: itself, or (evolved items) the base weapon of its chain.
pub fn sheet_item(id: u8) -> u8 {
	match id {
		60 => 30,
		68 => 26,
		69 => 27,
		70 => 25,
		71 => 42,
		76 => 37,
		x => x,
	}
}

/// The HUD sheet an icon source draws, None = nothing (R&C2's nanotech orb is not found yet).
pub fn sheet_of(src: Src) -> Option<u16> {
	match src {
		Src::Bolt => Some(BOLT_SHEET),
		Src::Nano => None,
		Src::Item(id) | Src::Hud(id) => {
			let it = sheet_item(id) as u16;
			WEAPON_CELLS.iter().find(|c| c.1 == it).map(|c| c.0)
		}
	}
}

/// One level's decoded art: the font sheet and glyph table, and the icon sheets by sheet id.
pub struct Decoded {
	pub font: Option<(Texture, Vec<Glyph>)>,
	pub sheets: Vec<(u16, Texture)>,
}

/// The first font glyph table in `overlay`: 232 entries {u, v, dy, adv} whose cells 0x10..0x13 are the button pictures (v 96, u 0 72
/// 48 24, advance 18) [C notes_menus.md 3]. Font 1 is the lowest of the three tables.
pub fn find_font_table(overlay: &[u8]) -> Option<usize> {
	let cell = |p: usize, code: usize, u: u8| overlay.get(p + code * 4..p + code * 4 + 4).is_some_and(|c| c[0] == u && c[1] == 96 && c[3] == 18);
	let last = overlay.len().checked_sub(GLYPHS * 4)?;
	(0..=last).step_by(4).find(|&p| cell(p, 0x10, 0) && cell(p, 0x11, 72) && cell(p, 0x12, 48) && cell(p, 0x13, 24))
}

/// The glyph table at `at` in `overlay`, as R&C1's reader makes it (`toc/files.rs font_glyph_tables`).
pub fn glyphs_at(overlay: &[u8], at: usize) -> Option<Vec<Glyph>> {
	let t = overlay.get(at..at + GLYPHS * 4)?;
	Some(t.chunks_exact(4).map(|c| Glyph { u: c[0] as u16, v: c[1] as u16, dy: c[2] as i8 as i16, adv: c[3] as i16 }).collect())
}

/// Decodes the level's font and icons. A missing piece stays None / absent (the draw pass falls back to its built-in font / no icon).
pub fn decode(l: &Level) -> Decoded {
	let font = l
		.sections
		.first()
		.and_then(|s| s.as_deref())
		.and_then(|ov| glyphs_at(ov, find_font_table(ov)?))
		.and_then(|g| rac_formats::hud::level_fonts(l, &[g]).ok())
		.and_then(|mut f| (!f.is_empty()).then(|| f.remove(0)))
		.map(|f| (f.tex, f.glyphs));
	let mut sheets = Vec::new();
	if let Ok(set) = IconSet::from_level(l) {
		let mut want: Vec<u16> = defs_sheets();
		want.sort_unstable();
		want.dedup();
		for id in want {
			if let Some(i) = set.icon_for(id) {
				let rgba = crate::modern_grid_icons::doubled(i.rgba).chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
				sheets.push((id, Texture { w: i.w, h: i.h, rgba }));
			}
		}
	}
	Decoded { font, sheets }
}

/// Every sheet an icon of the engine's table can draw.
fn defs_sheets() -> Vec<u16> {
	let mut v = vec![BOLT_SHEET];
	v.extend(ICONS.iter().filter_map(|i| sheet_of(Src::Item(i.0))));
	v
}

fn copy(t: &Texture) -> Texture {
	Texture { w: t.w, h: t.h, rgba: t.rgba.clone() }
}

/// The texture list in HUD slot order (slot = 1 + index; slot 0 is the engine's built-in font) and the table `draw_art` gets.
pub fn plan(d: &Decoded, defs: &[draw_art::IconDef]) -> (Vec<Texture>, Art) {
	let mut tex: Vec<Texture> = Vec::new();
	let font = d.font.as_ref().map(|(t, g)| {
		tex.push(copy(t));
		(tex.len(), g.clone())
	});
	let mut slot_of: Vec<(u16, (usize, f32, f32))> = Vec::new();
	for (id, t) in &d.sheets {
		tex.push(copy(t));
		slot_of.push((*id, (tex.len(), t.w as f32, t.h as f32)));
	}
	let icons = defs.iter().map(|d| sheet_of(d.src).and_then(|s| slot_of.iter().find(|x| x.0 == s).map(|x| x.1))).collect();
	(tex, Art { font, icons, images: Vec::new() })
}

/// Render thread: uploads the level's art and hands `draw_art` its slots (call once per installed world).
pub fn publish(g: &mut rac_engine::viewer::Gpu, d: &Decoded) {
	let (mut tex, mut art) = plan(d, defs());
	let game = tex.len();
	art.images = draw_art::images::append(&mut tex); // [b79 P3] the mods' own images (nothing without a running mod)
	g.set_hud_art_smooth(&tex, game); // [b82 E] the mods' images filtered when shrunk (smooth plate edges); the game's art as before
	draw_art::set(art);
	// [b80 T2] R&C2 maps the mods' 512 x 448 space over the whole window: text gets square proportions (R27 "text is stretched").
	rac_engine::omni::draw_quads::set_square_text(true);
	// [b82 E] The mods' text in the sharp vector font (user 2026-11-30: "the font ... still look low quality"); `modtext=game` = the game font.
	rac_engine::omni::draw_font::set_sharp_text(sharp_text(&crate::options::get()));
}

/// [b82 E] Player key of the mods' text font (pc_options.txt): `sharp` (default, also no key) = the vector font at the window's pixel
/// size (engine omni/draw_font.rs), `game` = the game's HUD font as before build 82.
pub const KEY_MODTEXT: &str = "modtext";

/// [b82 E] Sharp mod text with options `o` (anything but `modtext=game`).
pub fn sharp_text(o: &rac_engine::pcopts::PcOptions) -> bool {
	!o.extra_get(KEY_MODTEXT).is_some_and(|v| v.trim().eq_ignore_ascii_case("game"))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn iso() -> Option<String> {
		let p = std::env::var("RAC2_ISO").unwrap_or_else(|_| "E:/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)/Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso".into());
		std::path::Path::new(&p).exists().then_some(p)
	}

	#[test]
	fn names_and_sheets() {
		assert_eq!(sheet_of(Src::Item(30)), Some(0xea64));
		assert_eq!(sheet_of(Src::Item(60)), Some(0xea64), "Heavy Lancer draws the Lancer's sheet");
		assert_eq!(sheet_of(Src::Hud(42)), Some(0xea65));
		assert_eq!(sheet_of(Src::Bolt), Some(BOLT_SHEET));
		assert_eq!(sheet_of(Src::Nano), None);
		// every named base weapon has a cell; evolved names reach one through `sheet_item`
		for (id, n, _) in ICONS {
			assert!(sheet_of(Src::Item(id)).is_some(), "{n} ({id}) has no sheet");
		}
		let mut names: Vec<&str> = ICONS.iter().map(|i| i.1).collect();
		names.sort_unstable();
		names.dedup();
		assert_eq!(names.len(), ICONS.len());
	}

	#[test]
	fn font_table_scan_finds_the_cells() {
		let mut ov = vec![0u8; 0x2000];
		let at = 0x400;
		for (code, u) in [(0x10, 0u8), (0x11, 72), (0x12, 48), (0x13, 24)] {
			ov[at + code * 4..at + code * 4 + 4].copy_from_slice(&[u, 96, 0xfe, 18]);
		}
		assert_eq!(find_font_table(&ov), Some(at));
		let g = glyphs_at(&ov, at).unwrap();
		assert_eq!((g.len(), g[0x11].u, g[0x11].v, g[0x11].dy, g[0x11].adv), (232, 72, 96, -2, 18));
		assert_eq!(find_font_table(&ov[..0x300]), None);
	}

	#[test]
	fn modtext_key() {
		use rac_engine::pcopts::PcOptions;
		assert!(sharp_text(&PcOptions::parse("")));
		assert!(sharp_text(&PcOptions::parse("modtext=sharp
")));
		assert!(!sharp_text(&PcOptions::parse("modtext=game
")));
		assert!(!sharp_text(&PcOptions::parse("modtext= Game 
")));
	}

	/// [b82 E] The game font's ink metrics (level 2), the reference the sharp mod text (engine omni/draw_font.rs `CAP`, `BASE`) matches:
	/// prints them; asserts the constants stay within one texel of the measured ones.
	#[test]
	fn game_font_metrics() {
		let Some(iso) = iso() else { return };
		let l = rac_formats::rc2::level::load_level(&iso, 2).unwrap();
		let d = decode(&l);
		let (font, glyphs) = d.font.as_ref().expect("font decoded");
		let amax = font.rgba.iter().map(|p| p[3]).max().unwrap_or(0);
		let rows = |c: u8| -> Option<(i32, i32)> {
			let g = glyphs[c as usize];
			let ink: Vec<i32> = (0..16).filter(|&y| (0..16).any(|x| font.rgba[(g.v as usize + y) * font.w + g.u as usize + x][3] as u32 * 2 > amax as u32)).map(|y| y as i32 + g.dy as i32).collect();
			Some((*ink.first()?, *ink.last()? + 1))
		};
		let (ht, hb) = rows(b'H').unwrap();
		let (xt, _) = rows(b'x').unwrap();
		let letters: Vec<f32> = (b'A'..=b'Z').chain(b'a'..=b'z').map(|c| glyphs[c as usize].adv as f32).collect();
		let avg = letters.iter().sum::<f32>() / letters.len() as f32;
		let digits: Vec<f32> = (b'0'..=b'9').map(|c| glyphs[c as usize].adv as f32).collect();
		eprintln!("game font: H ink rows {ht}..{hb} (cap {}), x top {xt}, letter adv avg {avg:.2}, digit adv {digits:?}, space {}", hb - ht, glyphs[32].adv);
		let (cap, base) = rac_engine::omni::draw_font::game_metrics();
		assert!(((hb - ht) as f32 - cap).abs() <= 1.0 && (hb as f32 - base).abs() <= 1.0, "measured cap {} base {hb} vs {cap} {base}", hb - ht);
	}

	/// The real level 2: the table is found, the font decodes, the lancer / bolt sheets are in the plan with slots.
	#[test]
	fn level_art_plan() {
		let Some(iso) = iso() else { return };
		let l = rac_formats::rc2::level::load_level(&iso, 2).unwrap();
		let d = decode(&l);
		let (font, glyphs) = d.font.as_ref().expect("font decoded");
		assert_eq!((font.w, font.h, glyphs.len()), (256, 128, 232));
		assert!(glyphs[b'A' as usize].adv > 0 && glyphs[b'A' as usize].adv < 40);
		assert!(d.sheets.iter().any(|s| s.0 == 0xea64) && d.sheets.iter().any(|s| s.0 == BOLT_SHEET));
		let defs = vec![
			draw_art::IconDef { name: "bolt".into(), src: Src::Bolt },
			draw_art::IconDef { name: "weapon.lancer".into(), src: Src::Item(30) },
			draw_art::IconDef { name: "nanotech".into(), src: Src::Nano },
		];
		let (tex, art) = plan(&d, &defs);
		assert_eq!(art.font.as_ref().map(|f| f.0), Some(1));
		assert!(art.icons[0].is_some() && art.icons[1].is_some() && art.icons[2].is_none());
		assert_eq!(tex.len(), 1 + d.sheets.len());
		let (slot, w, _) = art.icons[1].unwrap();
		assert_eq!((tex[slot - 1].w as f32, w), (32.0, 32.0));
	}
}
