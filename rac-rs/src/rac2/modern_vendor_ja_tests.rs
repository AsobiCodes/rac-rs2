//! [JP b21 V3] The class test of the vendor text on the Japanese disc (R&C2): every line the modern vendor page composes is Japanese
//! words around names and numbers, measured text = drawn text, and the PAL words per language are unchanged. The REAL composers run
//! over sample shops under `JaScope` (this thread only), for the 1.0 and the 2.0 skin. (R&C1's twin: `vendor_ja_tests.rs`.)
use super::ja_scope::{jp_table, JaScope};
use super::*;
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::ja::tr_in;
use rac_engine::ui::skin::{scoped, Skin};

/// Sample item names: no English vendor word inside.
const NAMES: [&str; 7] = ["Zeta Gun", "Plasma Coil", "Ryno", "Tesla Claw", "Drone Xel", "Visibomb", "Hydro Shock"];

/// Every maximal run of ASCII letters of `s` that is no whole word of a sample name (review B21 n2: not a substring test) and not the
/// on-purpose "NEW"; a piece of a name only at the line's start or end (a cut).
fn latin_left(s: &str) -> Vec<String> {
	let words: Vec<String> = NAMES.iter().flat_map(|n| n.split(' ')).map(|w| w.to_lowercase()).collect();
	// Maximal runs of ASCII letters with their char ranges.
	let chars: Vec<char> = s.chars().collect();
	let (mut runs, mut i) = (Vec::new(), 0);
	while i < chars.len() {
		if chars[i].is_ascii_alphabetic() {
			let a = i;
			while i < chars.len() && chars[i].is_ascii_alphabetic() {
				i += 1;
			}
			runs.push((a, i));
		} else {
			i += 1;
		}
	}
	let mut out = Vec::new();
	for (a, b) in runs {
		let run: String = chars[a..b].iter().collect();
		let low = run.to_lowercase();
		// A whole name word, or the on-purpose marker; a piece of a name only where a cut can have split it: at the very start
		// (a name tail) or the very end (a name head) of the line, and only a run of two letters or more (a lone "a" or "s" at an
		// edge is a leftover English article / unit, not a cut).
		let ok = words.contains(&low)
			|| run == "NEW"
			|| (low.chars().count() >= 2 && a == 0 && words.iter().any(|w| w.ends_with(low.as_str())))
			|| (low.chars().count() >= 2 && b == chars.len() && words.iter().any(|w| w.starts_with(low.as_str())));
		if !ok {
			out.push(run);
		}
	}
	out
}

fn assert_ja(s: &str, what: &str) {
	let left = latin_left(s);
	assert!(left.is_empty(), "{what}: Latin words {left:?} left in {s:?}");
}

fn row(i: usize, ammo: bool, price: u32, owned: u32, max: u32) -> Row {
	Row { slot: i as u32, ammo, name: NAMES[i % NAMES.len()].to_string(), price, owned, max }
}

fn shop(rows: Vec<Row>, cur: usize, stage: u32, qty: u32, bolts: u32, all_focus: bool) -> Shop {
	Shop { rows, cur, stage, qty, bolts, all_focus, ..Shop::default() }
}

fn page(s: &Shop) -> Built {
	build(&Facts { shop: s, focus: None, scroll: 0, lang: 0, device: Device::Pad, glyphs: GlyphSet::PlayStation, model: None }, &FontMeasure).expect("page")
}

fn samples() -> Vec<(&'static str, Shop)> {
	let mix = || vec![row(0, false, 7500, 0, 0), row(1, true, 5, 22, 40), row(2, true, 1, 150, 240), row(3, false, 1, 0, 0), row(4, true, 1000, 0, 100)];
	let many: Vec<Row> = (0..18).map(|i| if i % 3 == 0 { row(i, false, 100 * (i as u32 + 1), 0, 0) } else { row(i, true, 10 + i as u32, i as u32, 100) }).collect();
	vec![
		("browse weapon, affordable", shop(mix(), 0, 0, 0, 9000, false)),
		("browse weapon, too dear", shop(mix(), 0, 0, 0, 4200, false)),
		("ammo row", shop(mix(), 1, 0, 0, 4200, false)),
		("ammo row price 1", shop(mix(), 2, 0, 0, 4200, false)),
		("weapon price 1", shop(mix(), 3, 0, 0, 4200, false)),
		("buy all, rounds", shop(mix(), 1, 0, 0, 4200, true)),
		("buy all, 18 rows", shop(many, 0, 0, 0, 90000, true)),
		("hungry, 0 bolts", shop(mix(), 1, 0, 0, 0, true)),
		("all full", shop(vec![row(0, true, 5, 40, 40), row(1, true, 1, 240, 240)], 0, 0, 0, 9000, true)),
		("prompt qty 1", shop(mix(), 1, 1, 1, 4200, false)),
		("prompt qty 1000 (1,000+ total)", shop(mix(), 4, 1, 1000, 99999, false)),
		("prompt weapon price 1", shop(mix(), 3, 1, 1, 4200, false)),
		("prompt weapon", shop(mix(), 0, 1, 1, 9000, false)),
	]
}

#[test]
fn every_vendor_page_text_is_japanese_on_jp_in_both_skins() {
	let _ja = JaScope::new();
	for skin in [Skin::V1, Skin::V2] {
		for (what, s) in samples() {
			let b = scoped(skin, || page(&s));
			let mut seen = 0;
			for p in &b.prims {
				if let Prim::Text(r) = p {
					seen += 1;
					assert_ja(&r.text, &format!("{what} ({skin:?})"));
				}
			}
			assert!(seen > 3, "{what}: the page has text");
		}
	}
}

#[test]
fn composers_give_japanese_and_the_same_text_when_looked_up_again() {
	let _ja = JaScope::new();
	let mut lines = Vec::new();
	for n in [0u32, 1, 2, 5, 999, 1000, 1500, 1_234_567] {
		lines.push(cost_line(0, n));
		lines.push(buyall_sub(0, n.max(1), n));
		lines.push(rounds_label(0, n));
		for p in [1u32, 5, 1000] {
			lines.push(ammo_sub(0, n, n + 40, p));
		}
	}
	for l in &lines {
		assert_ja(l, "composer");
		assert_eq!(tr_in(jp_table(), l), l.as_str(), "a composed line is not translated again: {l:?}");
	}
	assert!(cost_line(0, 1500).starts_with("1,500 "));
	assert_ja(&cost_line(0, 1), "one");
}

#[test]
fn refill_lists_cut_into_two_japanese_lines_that_measure_as_drawn() {
	let _ja = JaScope::new();
	let mut cut = false;
	for n in 1..=18usize {
		let list: Vec<&str> = (0..n).map(|i| NAMES[i % NAMES.len()]).collect();
		for w in (120..=380).step_by(20) {
			let lines = super::all::refill_lines(&FontMeasure, 0, &list, w as f32);
			assert!(!lines.is_empty() && lines.len() <= 2, "{n} names at {w}: {lines:?}");
			// [JP21 R] the list separator is the Japanese comma, no space after it, and no Latin ", " is left
			let all = lines.join("");
			assert!(!all.contains(", "), "no Latin comma on JP: {lines:?}");
			assert!(!all.contains("\u{3001} "), "no space after the Japanese comma: {lines:?}");
			for l in &lines {
				assert_ja(l, "refill line");
				assert_eq!(tr_in(jp_table(), l), l.as_str(), "measured = drawn: {l:?}");
			}
			cut |= lines.join("").contains("\u{307b}\u{304b}");
		}
	}
	assert!(cut, "a long list shows ほか N こ");
}

#[test]
fn names_and_numbers_never_go_through_the_table() {
	let _ja = JaScope::new();
	for name in ["Platinum Bolts", "Bolt", "Total"] {
		assert_eq!(fill(&REFILLS, 0, name), format!("\u{307b}\u{3058}\u{3085}\u{3046}\u{ff1a}{name}"), "{name}");
	}
	assert_eq!(fill(&REFILLS_MORE, 0, "4"), "\u{307b}\u{304b} 4\u{3053}");
	let r = jp_table().get("Collect 40 Platinum Bolts");
	assert!(!r.ends_with("\u{30dc}\u{30eb}\u{30c8}"), "{r:?}");
}

#[test]
fn pal_words_are_unchanged_in_each_language() {
	let want = ["Ammo +120 \u{b7} 1,500 Bolts", "Munitions +120 \u{b7} 1,500 Boulons", "Munition +120 \u{b7} 1,500 Bolzen", "Munici\u{f3}n +120 \u{b7} 1,500 Tuercas", "Munizioni +120 \u{b7} 1,500 Bulloni"];
	for (lang, w) in want.iter().enumerate() {
		assert_eq!(buyall_sub(lang, 120, 1500), *w, "lang {lang}");
	}
	assert_eq!(ammo_sub(0, 22, 40, 5), "Ammo 22 / 40 \u{b7} 5 Bolts each");
	assert_eq!(cost_line(0, 1), "1 Bolt");
	assert_eq!(fill(&REFILLS, 0, "Platinum Bolts"), "Refills: Platinum Bolts");
}

/// [JP21 R] PAL / USA keep ", " between the names.
#[test]
fn refill_lists_keep_the_latin_comma_off_the_japan_disc() {
	let lines = super::all::refill_lines(&FontMeasure, 0, &["Zeta Gun", "Ryno"], 1000.0);
	assert!(lines.join("").contains("Zeta Gun, Ryno"), "{lines:?}");
}

/// [b22 B, tour U2] On JP a price of 1 reads like any other: "{n} ボルト" with the same one space (singular and plural share the word).
#[test]
fn a_price_of_one_reads_like_the_others_on_jp() {
	let _ja = JaScope::new();
	for n in [1u32, 2, 50, 5000] {
		let l = cost_line(0, n);
		let want = format!("{} \u{30dc}\u{30eb}\u{30c8}", if n == 5000 { "5,000".to_string() } else { n.to_string() });
		assert_eq!(l, want, "price {n}");
	}
}
