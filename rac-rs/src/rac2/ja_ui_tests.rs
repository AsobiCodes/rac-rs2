//! [JP b18 X] Completeness of the Japanese tables on the R&C2 side: every shipped row is a real Japanese text (kana present, holes
//! as in the English key, every glyph in the faces the UI draws with) and every achievement name / description has a row.
use rac_engine::ui::font::FontSet;
use rac_engine::ui::ja::table::unescape;
use rac_engine::ui::ja::{Table, ENGINE_TSV};
use rac_engine::ui::{UiMenu, T5};

use super::TSV;

/// English keys whose Japanese is on purpose Latin only (a product / mode name, a badge): the row exists, no kana needed.
const LATIN_OK: &[&str] = &["Mods", "New", "{num_a} of {num_b}", "{key}", "Enter", "Esc"];

/// The cells as the runtime table reads them (`table::unescape`), so a hole or a glyph hidden behind an escape is seen.
fn rows(tsv: &'static str) -> Vec<(String, String)> {
	tsv.lines()
		.map(|l| l.strip_suffix('\r').unwrap_or(l))
		.filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("en\tja"))
		.filter_map(|l| {
			let mut c = l.split('\t');
			Some((unescape(c.next()?).into_owned(), unescape(c.next()?).into_owned()))
		})
		.collect()
}

fn holes(s: &str) -> Vec<String> {
	let mut v: Vec<String> = Vec::new();
	let mut rest = s;
	while let Some(a) = rest.find('{') {
		let Some(b) = rest[a..].find('}') else { break };
		v.push(rest[a..a + b + 1].to_string());
		rest = &rest[a + b + 1..];
	}
	v.sort();
	v
}

fn is_kana_or_kanji(c: char) -> bool {
	matches!(c, '\u{3041}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}')
}

/// Both tables the game builds on a Japanese disc (engine words + this pack's).
fn shipped() -> Vec<(&'static str, String, String)> {
	let mut v = Vec::new();
	for (name, tsv) in [("engine.tsv", ENGINE_TSV), ("ja_ui.tsv", TSV)] {
		for (en, ja) in rows(tsv) {
			v.push((name, en, ja));
		}
	}
	v
}

#[test]
fn every_shipped_row_is_real_japanese() {
	let mut bad = Vec::new();
	for (name, en, ja) in shipped() {
		if ja.trim().is_empty() {
			bad.push(format!("{name}: empty ja for {en:?}"));
			continue;
		}
		let has_letters = en.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2;
		if has_letters && !ja.chars().any(is_kana_or_kanji) && !LATIN_OK.contains(&en.as_str()) {
			bad.push(format!("{name}: no kana in {en:?} -> {ja:?}"));
		}
		if holes(&en) != holes(&ja) {
			bad.push(format!("{name}: holes differ {en:?} -> {ja:?}"));
		}
	}
	assert!(bad.is_empty(), "{} bad rows:\n{}", bad.len(), bad.join("\n"));
}

/// No tofu box: every character of every Japanese text has a glyph in the Barlow faces or the shipped Japanese face.
#[test]
fn every_japanese_glyph_is_in_the_font() {
	let fs = FontSet::get();
	let mut bad = Vec::new();
	for (name, en, ja) in shipped() {
		let ja = ja.replace('\n', " ").replace('\t', " "); // real control characters now (unescaped cells)
		for c in ja.chars() {
			if c.is_ascii_control() || ('\u{e000}'..='\u{f8ff}').contains(&c) {
				continue; // chips / the KEEP marker are private-use, not drawn as text
			}
			if !fs.fallback_has(c) && !fs.covers(c) {
				bad.push(format!("{name}: U+{:04X} {c} in {en:?} -> {ja:?}", c as u32));
				break;
			}
		}
	}
	assert!(bad.is_empty(), "{} rows with a missing glyph:\n{}", bad.len(), bad.join("\n"));
}

/// Every achievement name and description of the list has a row (the list is drawn through the table).
#[test]
fn every_achievement_text_is_translated() {
	let t = Table::from_tsvs(&[ENGINE_TSV, TSV]);
	let mut bad = Vec::new();
	for d in crate::ach::DEFS.iter() {
		for en in [d.name, d.desc] {
			// an acronym name (BFG) is the same in Japanese
			let acronym = en.len() <= 4 && en.chars().all(|c| c.is_ascii_uppercase());
			if t.get(en) == en && !acronym {
				bad.push(format!("{}: {en:?}", d.id));
			}
		}
	}
	assert!(bad.is_empty(), "{} achievement texts without a Japanese row:\n{}", bad.len(), bad.join("\n"));
}

/// English texts of an Options table that are fine without a Japanese row: no letters (numbers, symbols), or an exact product / mode
/// name or unit that stays Latin. [JP20 X3] Exact names only (a prefix like "DLSS" would also hide a new English sentence).
const OPTIONS_LATIN_OK: &[&str] = &["DLSS", "FSR", "PlayStation", "FPS", "VSync", "MSAA", "HDR", "SSAO", "FXAA", "TAA", "px", "ms", "Vulkan", "DirectX 12", "DX12", "PS2", "HUD", "DLSS 2x", "DLSS 3x", "DLSS 4x", "FSR 2x", "FSR 3 / 4"];

/// Every text of the Options screen's table (tab and section names, row labels, help lines, value names, notes, presets, dependency
/// banners, notices, the screen's own words) with its place. The walk that every Options test of this file shares.
fn walk(menu: &UiMenu) -> Vec<(String, T5)> {
	let mut v: Vec<(String, T5)> = Vec::new();
	for tab in menu.tabs {
		v.push((format!("tab {}", tab.id), tab.name));
		for sec in tab.sections {
			v.push((format!("section of {}", tab.id), sec.title));
			for r in sec.rows {
				v.push((format!("row {} label", r.id), r.label));
				v.push((format!("row {} help", r.id), r.desc));
				for w in r.values {
					v.push((format!("row {} value", r.id), *w));
				}
				if let Some(n) = &r.note {
					v.push((format!("row {} note", r.id), *n));
				}
			}
		}
	}
	for p in menu.presets {
		v.push(("preset".into(), p.name));
	}
	for n in menu.needs {
		for (k, w) in [("banner", n.banner), ("detail", n.detail), ("button", n.button)] {
			if w[0].is_empty() {
				continue; // an empty banner = no banner
			}
			v.push((format!("needs {} {k}", n.row), w));
		}
	}
	for d in menu.dead {
		v.push((format!("dead {}", d.row), d.why));
	}
	for n in menu.notices {
		v.push((format!("notice {}", n.row), n.text));
	}
	let c = &menu.chrome;
	for (k, w) in [
		("title", c.title),
		("title_front", c.title_front),
		("autosave", c.autosave),
		("now", c.now),
		("default", c.default),
		("speed_impact", c.speed_impact),
		("peek_note", c.peek_note),
		("view_game", c.view_game),
		("back_to_menu", c.back_to_menu),
		("change", c.change),
		("back", c.back),
		("reset", c.reset),
		("switch_tab", c.switch_tab),
		("custom", c.custom),
		("cost1", c.cost_names[0]),
		("cost2", c.cost_names[1]),
		("cost3", c.cost_names[2]),
		("off", c.off_on[0]),
		("on", c.off_on[1]),
	] {
		v.push((format!("chrome {k}"), w));
	}
	v
}

fn has_letters(en: &str) -> bool {
	en.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2
}

/// Every English text the Options screen draws from the pack's table that has no Japanese row. Missing = a Japanese player sees English.
fn uncovered(menu: &UiMenu, t: &Table) -> Vec<String> {
	let mut bad: Vec<String> = Vec::new();
	for (what, w) in walk(menu) {
		let en = w[0];
		if !has_letters(en) || OPTIONS_LATIN_OK.contains(&en) || en.contains('\u{e0f0}') {
			continue;
		}
		if t.get(en) == en {
			bad.push(format!("{what}: {en:?}"));
		}
	}
	bad.sort();
	bad.dedup();
	bad
}

/// [JP19 X2] The completeness check covers what the runtime looks up in the Options screen, not only the achievements.
#[test]
fn every_options_text_has_a_japanese_row() {
	let t = Table::from_tsvs(&[ENGINE_TSV, TSV]);
	// [JP20 X3] a walk that finds nothing must fail (it would pass with no text at all)
	let walked = walk(&crate::modern_menu::menu()).len();
	assert!(walked > 400, "the Options walk found only {walked} texts");
	let bad = uncovered(&crate::modern_menu::menu(), &t);
	assert!(bad.is_empty(), "{} Options texts without a Japanese row:\n{}", bad.len(), bad.join("\n"));
}

/// English words that are the same word in all five PAL languages (names, units, loan words the retail game also leaves alone).
const SAME_IN_ALL_OK: &[&str] = &["Auto", "Select", "Debug"];

/// [JP20 X3] The class check behind "Stick" in the Camera tab: no PC text of the Options screen has the English word in all 5 languages
/// unless it is a name / unit / shared word of the allow-lists above (exact texts).
#[test]
fn no_options_text_is_english_in_every_language() {
	let mut bad: Vec<String> = Vec::new();
	for (what, w) in walk(&crate::modern_menu::menu()) {
		if has_letters(w[0]) && w.iter().all(|x| *x == w[0]) && !OPTIONS_LATIN_OK.contains(&w[0]) && !SAME_IN_ALL_OK.contains(&w[0]) {
			bad.push(format!("{what}: {:?}", w[0]));
		}
	}
	bad.sort();
	bad.dedup();
	assert!(bad.is_empty(), "{} Options texts that are English in all 5 languages:\n{}", bad.len(), bad.join("\n"));
}

/// [JP22 B m5] The PAL side of the same walk: every text of the Options table has all 5 languages (none is left empty where the English
/// one has text), so a player of any language sees a word, not a blank.
#[test]
fn every_options_text_exists_in_all_five_languages() {
	let mut bad: Vec<String> = Vec::new();
	for (what, w) in walk(&crate::modern_menu::menu()) {
		for (lang, x) in w.iter().enumerate() {
			if x.is_empty() != w[0].is_empty() {
				bad.push(format!("{what} lang {lang}: {:?} (English {:?})", x, w[0]));
			}
		}
	}
	bad.sort();
	bad.dedup();
	assert!(bad.is_empty(), "{} Options texts missing in a PAL language:\n{}", bad.len(), bad.join("\n"));
}

// [JP20 V1 -> b21 V] The vendor lines (stock sub line, Buy all ammo row and price label, Totals, "Refills:" lines) are composed from
// Japanese WORDS in the pack (modern_vendor_page.rs `word` / `fill`) instead of whole-line templates (batch 20's four rows are gone):
// the class test over the real composers and pages is `modern_vendor_ja_tests.rs`.
