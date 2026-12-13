use super::*;

fn card(ty: u32, state: u32) -> Card {
	Card { ty, state, drawn: 5, ..Card::default() }
}

#[test]
fn the_create_save_question_asks_circle_yes_triangle_no() {
	// The user's blank card (b57\ng find runs): type 1, state 0xd.
	assert_eq!(plan(&card(1, 0xd)), Plan::Show { msgs: vec![0xc01], labels: vec![YES_O, NO_T] });
	// After No: "continue anyway?" with Cross Yes / Triangle No.
	assert_eq!(plan(&card(1, 0x18)), Plan::Show { msgs: vec![0xc03, 0xbfc], labels: vec![YES_X, NO_T] });
}

#[test]
fn no_dialog_or_not_drawn_yet_is_off_and_other_types_are_classic() {
	assert_eq!(plan(&card(0, 0xd)), Plan::Off);
	assert_eq!(plan(&Card { drawn: 0, ..card(1, 0xd) }), Plan::Off);
	assert_eq!(plan(&Card { hold: 1, ..card(1, 0xd) }), Plan::Off);
	assert_eq!(plan(&card(0xb, 0)), Plan::Classic);
	assert_eq!(plan(&card(9, 0)), Plan::Classic);
}

#[test]
fn messages_without_a_question_have_no_buttons_and_failures_continue() {
	assert_eq!(plan(&card(1, 0xe)), Plan::Show { msgs: vec![0xc10], labels: vec![] });
	assert_eq!(plan(&card(1, 0x12)), Plan::Show { msgs: vec![0xc14], labels: vec![CONTINUE] });
	assert_eq!(plan(&Card { c4: 3, ..card(4, 0) }), Plan::Show { msgs: vec![0xbf6], labels: vec![] });
	assert_eq!(plan(&card(1, 0x99)), Plan::Off);
}

#[test]
fn glyph_bytes_name_the_pad_buttons() {
	assert_eq!(button(b"\x11 Yes\0"), Some(Btn { bit: CIRCLE_BIT, text: "Yes".into() }));
	assert_eq!(button(b"\x12 No\0"), Some(Btn { bit: TRIANGLE_BIT, text: "No".into() }));
	assert_eq!(button(b"\x10 Continue\0").map(|b| b.bit), Some(CROSS_BIT));
	assert_eq!(button(b"Yes\0"), None);
	assert_eq!(button(b"\x10: Ja\0"), Some(Btn { bit: CROSS_BIT, text: "Ja".into() }));
}

#[test]
fn enter_confirms_the_first_button_and_esc_cancels_with_triangle() {
	let yes_no = CardBox { buttons: vec![Btn { bit: CIRCLE_BIT, text: "Yes".into() }, Btn { bit: TRIANGLE_BIT, text: "No".into() }], ..CardBox::default() };
	assert_eq!((confirm_bit(&yes_no), cancel_bit(&yes_no)), (Some(CIRCLE_BIT), Some(TRIANGLE_BIT)));
	let one = CardBox { buttons: vec![Btn { bit: CROSS_BIT, text: "Continue".into() }], ..CardBox::default() };
	assert_eq!((confirm_bit(&one), cancel_bit(&one)), (Some(CROSS_BIT), Some(CROSS_BIT)));
	let none = CardBox::default();
	assert_eq!((confirm_bit(&none), cancel_bit(&none)), (None, None));
}

#[test]
fn state_13_with_the_circle_label_is_answered_with_cross() {
	// Hotfix review minor 1: retail draws "(Circle) Yes" there but its stepper takes only Cross.
	let c = Card { s8d3c: 1, ..card(1, 0x13) };
	assert_eq!(plan(&c), Plan::Show { msgs: vec![0xbfa, 0xbfc], labels: vec![YES_O | AS_CROSS] });
}

#[test]
fn buttons_the_stepper_ignores_are_named() {
	// Minor 3: state 0xd takes Circle only while [0x1bace0] is 0 and Triangle only while [0x1bacc4] is 0.
	assert_eq!(ignored_bits(&card(1, 0xd)), 0);
	assert_eq!(ignored_bits(&Card { e0: 1, ..card(1, 0xd) }), CIRCLE_BIT);
	assert_eq!(ignored_bits(&Card { c4: 1, ..card(1, 0xd) }), TRIANGLE_BIT);
	assert_eq!(ignored_bits(&Card { e0: 1, ..card(1, 0x18) }), CROSS_BIT | CIRCLE_BIT | TRIANGLE_BIT);
	assert_eq!(ignored_bits(&Card { e0: 1, ..card(1, 0x12) }), 0);
	assert_eq!(ignored_bits(&Card { e0: 1, ..card(4, 0xd) }), 0);
}

#[test]
fn the_disc_yes_no_words_lose_their_glyph_byte() {
	// [J2T] The create box's labels YES_O / NO_T (glyph byte, then the word).
	assert_eq!(yes_no_of(b"\x11 Yes\0", b"\x12 No\0"), Some(("Yes".into(), "No".into())));
	assert_eq!(yes_no_of(b"Yes\0", b"\x12 No\0"), None, "no glyph byte: not a label");
	assert_eq!(yes_no_of(b"\x11\0", b"\x12 No\0"), None, "an empty word");
}

/// [b129 R m2] The Yes / No back-off waits only while no valid text table exists; a valid table never waits and clears the back-off.
#[test]
fn the_yes_no_back_off_never_waits_on_a_valid_table() {
	let mut retry = 800;
	assert!(!yn_wait(false, &mut retry) && retry == 799, "no table: back off");
	let mut retry = 0;
	assert!(yn_wait(false, &mut retry), "back-off over: look again");
	let mut retry = 800;
	assert!(yn_wait(true, &mut retry) && retry == 0, "valid table: read now, back-off cleared");
}

#[test]
fn only_the_japanese_disc_takes_the_disc_words() {
	let disc = ("\u{306f}\u{3044}".to_string(), "\u{3044}\u{3044}\u{3048}".to_string());
	assert_eq!(yes_no_for(true, Some(&disc), 0), disc.clone());
	// PAL / USA: the PC words in the menu language, as before (English, German).
	assert_eq!(yes_no_for(false, Some(&disc), 0), ("Yes".to_string(), "No".to_string()));
	assert_eq!(yes_no_for(false, None, 2), (modern_pages::word(&modern_pages::YES, 2).to_string(), modern_pages::word(&modern_pages::NO, 2).to_string()));
	// JP before the words were read: the PC words.
	assert_eq!(yes_no_for(true, None, 0), ("Yes".to_string(), "No".to_string()));
}

#[test]
fn the_overwrite_and_quit_boxes_use_the_given_words_and_leads() {
	let disc = ("\u{306f}\u{3044}".to_string(), "\u{3044}\u{3044}\u{3048}".to_string());
	let q = crate::modern_load::Question { lines: vec!["x".into()], yes_no: true };
	let d = crate::modern_load_page::dialog_with(&q, disc.clone());
	assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.clone())).collect::<Vec<_>>(), vec![(Symbol::Circle, disc.0.clone()), (Symbol::Triangle, disc.1.clone())]);
	// JP Quit box: Circle lead (`confirm_shown` on a Circle-confirm disc) with the disc's words.
	let d = crate::modern_optlist_quit::dialog_with(Some("q"), 0, Symbol::Circle, disc.clone());
	assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.clone())).collect::<Vec<_>>(), vec![(Symbol::Circle, disc.0), (Symbol::Triangle, disc.1)]);
	// PAL (the process-wide Circle switch is never set in tests): the overwrite box keeps Circle Yes, the Quit box Cross Yes, PC words.
	let d = crate::modern_load_page::dialog(&q, 0);
	assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.as_str())).collect::<Vec<_>>(), vec![(Symbol::Circle, "Yes"), (Symbol::Triangle, "No")]);
	let d = crate::modern_optlist_quit::dialog(Some("q"), 0);
	assert_eq!(d.buttons.iter().map(|b| (b.symbol, b.text.as_str())).collect::<Vec<_>>(), vec![(Symbol::Cross, "Yes"), (Symbol::Triangle, "No")]);
}
