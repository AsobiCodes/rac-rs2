//! [J2T] The JAPAN disc's (SCPS-15056) retail strings as the modern pages show them: the ONE place a JP string turns into display
//! text (`modern_screen::decode` sends every JP string here: `Texts::get` / `get_n`, `modern_load::split_lines`, the card box's
//! buttons, `modern_grid::ram_text`, `modern_items::long_text`). PAL / USA never come here.
//!
//! Facts [C] (RAM of runs\t1dump on rc2jp_2.exe: the title 690, the pause root 3060, scratchpad tt.py / fc.py, 2026-12-07):
//! - the JP text table is ONE language, 2296 records at the title / 2180 on Aranos, records {+0 string, +4 id} as PAL, and the ids
//!   ARE PAL's: 0xb62 "ガラメカ (ぶき)" (Weapons), 0xb67 "オプション", 0xbc4 "スペシャル", title 0xbb0 "あたらしくはじめる" / 0xba6
//!   "ロード" / 0xba3 "オプション", 0xc0d "セーブちゅう。..." (Saving Data), 0xb45 "アラノスじょうくう", 0x1b22 / 0x1b23 the two
//!   nebula names: `tid` stays the identity on JP (`modern_text_ids`).
//! - the bytes: one per glyph (`rac_engine::text::kana`), 0x01 = line break (183 at the title, e.g. 0xbe3 "...ベストセラー!{01}{01}..."
//!   = PAL's paragraph break at the same place), 0x0c / 0x08 highlight on / off, 0x10..0x19 the pad pictures at the SAME places as
//!   PAL's strings (0xb5f `11 2f 10` "[O]/[X] きりかえ" = PAL `10` "Toggle", 0xb7c `19 20 18` = PAL `19 20 18` "Track/Zoom",
//!   0xb6d "[R1]で ヘルプ" = PAL "Press [R1] for help"). No 0xf8..0xff, 0x0a or 0x1b in either live table (all 2296 / 2180 strings).
//! - Rule: the leading pad pictures of a hint word (PAL drops them; the page draws its own button there) are dropped as on PAL;
//!   pictures inside a sentence become the UI's inline chips of the player's glyph set (PAL drops those too, but a Japanese sentence
//!   reads "[O]を おしてください" = "press [O]": without the chip it says nothing). 0x01 -> a space (the UI wraps at spaces).
use rac_engine::text::kana;
use rac_engine::ui::GlyphSet;

/// The glyph set the modern pages draw pad pictures in (the Button glyphs option; PlayStation when no UI pack is registered).
pub fn glyphs() -> GlyphSet {
	rac_engine::pack::get().ui.map_or(GlyphSet::PlayStation, |p| GlyphSet::from_index((p.glyphs)()))
}

/// Whether `b` is a pad-picture byte (0x10..=0x19).
fn is_button(b: u8) -> bool {
	(kana::BUTTON_LO..kana::BUTTON_LO + kana::BUTTON_LEN as u8).contains(&b)
}

/// The glyph byte of a sheet button (0x10 Cross .. 0x17 R2; a picture with no pad button keeps its byte).
fn code_of(b: kana::Button) -> u8 {
	use kana::Button::*;
	match b {
		Cross => 0x10,
		Circle => 0x11,
		Triangle => 0x12,
		Square => 0x13,
		L1 => 0x14,
		R1 => 0x15,
		L2 => 0x16,
		R2 => 0x17,
		Other(x) => x,
	}
}

/// A JP string (up to its 0 byte) as display text in glyph set `set`, trimmed. Pure.
pub fn decode_in(bytes: &[u8], set: GlyphSet) -> String {
	decode_keys(bytes, set, &|_| None)
}

/// [J2T2] `decode_in` where an inner pad picture becomes the keycap chip `key(byte)` names (the keyboard: the player's PLAY key of
/// that button, as R&C2's retail prompts spell it, `pc_prompts::substitute` / `glyph_text::key_name`); None = the pad chip of `set`.
/// Pure.
pub fn decode_keys(bytes: &[u8], set: GlyphSet, key: &dyn Fn(u8) -> Option<String>) -> String {
	let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
	let mut b = &bytes[..end];
	// Leading pad pictures of a hint ("[O]/[X] きりかえ", "[T] おわる"): the page draws its own button there (PAL drops them).
	while let Some((&x, rest)) = b.split_first() {
		if is_button(x) || x == b' ' || x == b'/' {
			b = rest;
		} else {
			break;
		}
	}
	let joined: Vec<u8> = b.iter().map(|&x| if x == 0x01 { b' ' } else { x }).collect();
	let mut chip = |b: kana::Button| key(code_of(b)).filter(|n| !n.is_empty()).map_or_else(|| kana::chip(b, set), |n| rac_engine::ui::inline::key(&n));
	kana::decode_with(&joined, kana::Table::sheet(), &mut chip).replace('\n', " ").trim().to_string()
}

/// The keyboard name of glyph byte `code`: the live play key (`glyph_text::key_name`; the right stick says "Mouse" under the Modern
/// camera), None when no binding names it.
fn play_key(code: u8) -> Option<String> {
	rac_engine::input::glyph_text::key_name(code, crate::modcam_ui::modern()).and_then(|n| String::from_utf8(n.into_owned()).ok())
}

/// `decode_in` in the player's glyph set (`glyphs`); [J2T2] on the keyboard the inner pictures name the player's keys (as R&C2's
/// retail prompts do on PAL), on a pad they stay the glyph set's chips.
pub fn decode(bytes: &[u8]) -> String {
	if crate::pc_prompts::keyboard_in_use() {
		decode_keys(bytes, glyphs(), &play_key)
	} else {
		decode_in(bytes, glyphs())
	}
}

/// [J2W] REVIEW_B M3: a JP movie subtitle / title card (movie_subs.rs `decode`): every glyph through the sheet, pad pictures as
/// the chips of `set` (none dropped: a subtitle is a sentence, not a hint word), 0x01 / LF kept as line breaks (the movie's own
/// lines), other control bytes left out. Pure.
pub fn decode_lines(bytes: &[u8], set: GlyphSet) -> String {
	let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
	let mut chip = |b: kana::Button| kana::chip(b, set);
	bytes[..end]
		.split(|&b| b == 0x01 || b == b'\n')
		.map(|seg| kana::decode_with(seg, kana::Table::sheet(), &mut chip).replace('\n', " "))
		.collect::<Vec<_>>()
		.join("\n")
}

#[cfg(test)]
#[path = "modern_text_jp_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "modern_jp_places_tests.rs"]
mod places;
