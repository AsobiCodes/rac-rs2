use super::*;
use rac_engine::ui::GlyphSet;

#[test]
fn jp_strings_from_the_dumps() {
	// [C] t1dump ram00690 / ram03060: 0xb62, 0xb67, 0xb5f, 0xbe3 head.
	assert_eq!(decode_in(&[0xca, 0xbd, 0xef, 0xe7, 0xca, 0x20, 0x28, 0xa1, 0xbd, 0x8b, 0x29, 0], GlyphSet::PlayStation), "ガラメカ (ぶき)");
	assert_eq!(decode_in(&[0xc9, 0xe1, 0xbe, 0xd0, 0xed, 0xf7, 0], GlyphSet::PlayStation), "オプション");
	// Leading pad pictures of a hint are dropped as on PAL ("[O]/[X] きりかえ" = PAL "Toggle").
	assert_eq!(decode_in(&[0x11, 0x2f, 0x10, 0x20, 0x8b, 0xb0, 0x8a, 0x87, 0], GlyphSet::PlayStation), "きりかえ");
	// 0x01 line breaks and the highlight codes: a space / dropped.
	assert_eq!(decode_in(&[0x0c, 0xc1, 0x08, 0x01, 0x01, 0x81, 0], GlyphSet::PlayStation), "ア  あ");
}

#[test]
fn inner_pad_pictures_become_chips() {
	let s = decode_in(&[0x81, 0x15, 0x81, 0], GlyphSet::PlayStation);
	assert!(s.starts_with('あ') && s.ends_with('あ') && s.chars().count() > 2, "{s:?}");
}

#[test]
fn screen_decode_routes_jp_only() {
	let b = [0xc9u8, 0xe1, 0xbe, 0xd0, 0xed, 0xf7, 0];
	assert_eq!(crate::disc_usa::tests::as_jp(|| crate::modern_screen::decode(&b)), "オプション");
	assert_ne!(crate::modern_screen::decode(&b), "オプション", "PAL keeps its Latin decode");
	assert_eq!(crate::modern_screen::decode(b" Quick Select\0"), "Quick Select");
}

#[test]
fn jp_manager_layout_is_usa() {
	crate::disc_usa::tests::as_jp(|| {
		assert_eq!(crate::modern_screen::mgr_off(0x39b90), 0x39b90 - 0xb0);
		assert_eq!(crate::modern_screen::mgr_word(0x5c3a306d), 0, "the title's string word");
	});
}

#[test]
fn keyboard_names_inner_pictures_with_keys() {
	// [J2T2] 0xb6d-like "[R1]で ヘルプ" mid-sentence: the key named by the caller becomes a keycap chip; no name = the pad chip.
	let s = [0x81u8, 0x15, 0x81, 0];
	let kb = decode_keys(&s, GlyphSet::PlayStation, &|c| (c == 0x15).then(|| "E".to_string()));
	assert_eq!(kb, format!("あ{}あ", rac_engine::ui::inline::key("E")));
	assert_eq!(decode_keys(&s, GlyphSet::PlayStation, &|_| None), decode_in(&s, GlyphSet::PlayStation));
	// The leading hint pictures stay dropped on the keyboard too.
	assert_eq!(decode_keys(&[0x11, 0x2f, 0x10, 0x20, 0x8b, 0], GlyphSet::PlayStation, &|_| Some("G".into())), "き");
}
