use super::*;
use crate::modern_optlist::{layout, Nav};
use rac_engine::input::binds::{BIT, CROSS};

const PAL_PAUSE: [u32; 7] = [ID_HELP_DESK, 0xba5, 0xba6, ID_CONTROLS, 0xba8, 0xba9, 0xbac];
// USA pause Options [C b71 M: 0xbaa before Quit Game]: Help Desk, Save, Load, Controls, Sound, Camera, Subtitles, Quit Game.
const USA_PAUSE: [u32; 8] = [ID_HELP_DESK, 0xba5, 0xba6, ID_CONTROLS, 0xba8, 0xba9, ID_SUBTITLES, 0xbac];
const PAL_TITLE: [u32; 4] = [ID_LANGUAGE, ID_WIDE, ID_ADJUST, ID_VIBRATION];

fn hows(id: u32, kind: Kind, usa: bool) -> Vec<How> {
	sets(id, kind, usa).iter().map(|s| s.how).collect()
}

#[test]
fn the_table_per_disc_and_list() {
	for usa in [false, true] {
		assert_eq!(hows(ID_VIBRATION, Kind::Title, usa), [How::Byte(VIBRATION)]);
		assert_eq!(hows(ID_WIDE, Kind::Title, usa), [How::Byte(crate::addrs::WIDE)]);
		assert_eq!(hows(ID_ADJUST, Kind::Title, usa), [How::Door(Pc::Display)]);
		assert_eq!(hows(ID_PROGRESSIVE, Kind::Title, usa), [How::Door(Pc::Display)]);
		assert_eq!(hows(ID_CONTROLS, Kind::Pause, usa), [How::Byte(VIBRATION), How::Byte(QS_PAUSE)]);
		assert_eq!(hows(ID_HELP_DESK, Kind::Pause, usa), [How::Byte(HELP_TEXT), How::Byte(HELP_VOICE)], "retail's order: Text, Voice");
		for own in [0xba5, 0xba6, 0xba8, 0xba9, 0xbac] {
			assert!(sets(own, Kind::Pause, usa).is_empty(), "Save, Load, Sound, Camera, Quit Game keep their (modern) pages: {own:x}");
		}
		assert!(sets(ID_CONTROLS, Kind::Title, usa).is_empty() && sets(ID_HELP_DESK, Kind::Title, usa).is_empty());
	}
	assert_eq!(hows(ID_LANGUAGE, Kind::Title, false), [How::Lang]);
	assert!(sets(ID_LANGUAGE, Kind::Title, true).is_empty(), "USA has no language");
	assert_eq!(hows(ID_SUBTITLES, Kind::Pause, true), [How::Byte(crate::addrs::SUBS_ON)]);
	assert_eq!(hows(ID_SUBTITLES, Kind::Title, true), [How::Byte(crate::addrs::SUBS_ON)]);
	assert!(sets(ID_SUBTITLES, Kind::Pause, false).is_empty(), "PAL: inert even if a table carried the id");
	assert_eq!(S_CONTROLS.map(|s| s.label), [Some(ID_VIBRATION), Some(ID_QS_PAUSE)]);
	assert_eq!(S_HELP.map(|s| (s.label, s.with_row)), [(Some(ID_TEXT), true), (Some(ID_VOICE), true)]);
}

#[test]
fn two_setting_pages_add_a_toggle_row_after_their_retail_row() {
	assert_eq!(extra(ID_CONTROLS, Kind::Pause).collect::<Vec<_>>(), [Pc::Toggle(QS_PAUSE, ID_QS_PAUSE)]);
	assert_eq!(extra(ID_HELP_DESK, Kind::Pause).collect::<Vec<_>>(), [Pc::Toggle(HELP_VOICE, ID_VOICE)]);
	assert_eq!(extra(ID_VIBRATION, Kind::Title).count(), 0);
	let r = layout(&PAL_PAUSE, Kind::Pause);
	let hd = Row::Pc(Pc::Toggle(HELP_VOICE, ID_VOICE));
	let qs = Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE));
	assert_eq!(&r[..6], &[Row::Retail(0), hd, Row::Retail(1), Row::Retail(2), Row::Retail(3), qs]);
	let u = layout(&USA_PAUSE, Kind::Pause);
	let at = |x: Row| u.iter().position(|r| *r == x);
	assert_eq!((at(Row::Retail(5)), at(Row::Retail(6)), at(Row::Retail(7))), (Some(9), Some(10), Some(11)), "USA: Camera, Subtitles, Quit Game");
	assert_eq!(layout(&PAL_TITLE, Kind::Title).len(), 7, "the title list has no two-setting page");
}

#[test]
fn the_usa_options_block_is_pal_minus_0x80() {
	for a in [VIBRATION, QS_PAUSE, HELP_TEXT, HELP_VOICE, crate::addrs::WIDE, crate::addrs::LANG, crate::addrs::SUBS_ON] {
		assert_eq!(crate::disc_usa::lookup(crate::disc_usa::SCOPE_BOOT, a), (a - 0x80, true), "{a:x}");
	}
}

#[test]
fn byte_flip_and_language_math() {
	// PAL title RAM 0x1a7c38.. = 0, 1 (16:9), 1 (Vibration), 1 (Quick Select Pause) [C tour/find_title ram00700].
	let w = 0x0101_0100;
	assert_eq!(with_byte(w, VIBRATION, 0), 0x0100_0100);
	assert_eq!(with_byte(w, QS_PAUSE, 0), 0x0001_0100);
	assert_eq!(with_byte(w, crate::addrs::WIDE, 0), 0x0101_0000);
	assert_eq!(with_byte(0, crate::addrs::LANG, 5), 5);
	assert_eq!(with_byte(0xffff_ffff, HELP_TEXT, 0), 0xffff_00ff);
	let mut c = 0;
	let mut seen = vec![c];
	for _ in 0..5 {
		c = next_lang(c);
		seen.push(c);
	}
	assert_eq!(seen, [0, 2, 3, 4, 5, 0], "retail's list order: English, French, German, Spanish, Italian");
	assert_eq!(next_lang(1), 0, "an unknown code goes to the first row");
	assert_eq!([0, 2, 3, 4, 5, 1].map(lang_text), [Some(0xbb2), Some(0xbb3), Some(0xbb5), Some(0xbb4), Some(0xbb6), None]);
}

#[test]
fn clicks_walk_without_the_cross_and_act() {
	let rows = layout(&PAL_PAUSE, Kind::Pause);
	let ins = [Row::Retail(0), Row::Retail(3)];
	let qs = rows.iter().position(|r| *r == Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE))).unwrap();
	assert_eq!(click(Req::Row(4, true), &rows, &ins, false), (Req::Row(4, false), Some(Row::Retail(3))), "Controls (Vibration)");
	assert_eq!(click(Req::Row(4, false), &rows, &ins, false), (Req::Row(4, false), None), "a hover only walks");
	assert_eq!(click(Req::Row(2, true), &rows, &ins, false), (Req::Row(2, true), None), "Save keeps its page");
	assert_eq!(click(Req::Row(qs, true), &rows, &ins, false), (Req::Row(qs, true), None), "the toggle row acts through `apply`");
	assert_eq!(click(Req::Row(4, true), &rows, &ins, true), (Req::Row(4, true), None), "under the question");
	assert_eq!(click(Req::Back, &rows, &ins, false), (Req::Back, None));
}

// REVIEW_A m2: a Cross held into an in-place row (the end of a walk, a key step that landed) never reaches retail as a late edge.
#[test]
fn cross_on_an_in_place_row_is_kept_and_a_held_one_too() {
	let x = BIT[CROSS];
	let mut n = Nav::default();
	assert!(n.set_cross(true, x, x, 0), "a new Cross acts");
	let rows = layout(&PAL_PAUSE, Kind::Pause);
	assert_eq!(n.keys(&rows, 3, x, x).pad, 0, "and never reaches retail");
	assert!(!n.set_cross(true, x, 0, 0), "held: no second act");
	assert_eq!(n.keys(&rows, 3, x, 0).pad, 0, "still held: no late edge");
	let mut n = Nav::default();
	assert!(!n.set_cross(true, x, 0, 0), "held into the row (the game got no Cross last field): kept, no act");
	assert_eq!(n.keys(&rows, 3, x, 0).pad, 0);
	let mut n = Nav::default();
	assert!(!n.set_cross(true, x, 0, x), "the game had it already (held since the list opened): no new edge, passes");
	assert_eq!(n.keys(&rows, 3, x, 0).pad, x);
	let mut n = Nav::default();
	assert!(!n.set_cross(false, x, x, 0), "not an in-place row: retail's Cross");
	assert_eq!(n.keys(&rows, 2, x, x).pad, x);
	let mut n = Nav { focus: Some(1), ..Nav::default() };
	assert!(!n.set_cross(true, x, x, 0), "a PC row focused: its own Cross");
	let mut n = Nav { ask: true, ..Nav::default() };
	assert!(!n.set_cross(true, x, x, 0), "under the question");
}

#[test]
fn a_focused_toggle_row_acts_on_cross() {
	let rows = layout(&PAL_PAUSE, Kind::Pause);
	let qs = rows.iter().position(|r| *r == Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE))).unwrap();
	let mut n = Nav::default();
	let o = n.keys(&rows, 3, crate::modern_screen::DOWN, crate::modern_screen::DOWN);
	assert_eq!((n.focus, o.pad), (Some(qs), 0), "Down from Controls lands on Quick Select Pause, kept from the game");
	n.keys(&rows, 3, 0, 0);
	let o = n.keys(&rows, 3, BIT[CROSS], BIT[CROSS]);
	assert_eq!((o.act, o.pad), (Some(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE)), 0));
	assert_eq!(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE).tab(), None, "no page opens");
}

#[test]
fn values_and_doors() {
	assert_eq!((Val::OnOff(true).words(0), Val::OnOff(false).words(0), Val::None.words(0)), ("On".into(), "Off".into(), String::new()));
	assert_eq!(Val::Text("Deutsch".into()).words(0), "Deutsch");
	let mut s = vec![Shown { row: Row::Retail(2), how: How::Door(Pc::Display), label: None, val: Val::None }];
	let mut w = Writes::default();
	assert_eq!(act(&[], &mut s, Row::Retail(2), &mut w), Some(Pc::Display), "Adjust screen opens the PC Display tab");
	assert_eq!(act(&[], &mut s, Row::Retail(1), &mut w), None, "not an in-place row");
	assert!(w.0.is_empty(), "no write");
	assert_eq!(retail_rows(&s), [Row::Retail(2)]);
	let f = crate::modern_optlist::Facts {
		rows: layout(&PAL_PAUSE, Kind::Pause),
		retail: vec!["HelpDesk".into(), "Save".into(), "Load".into(), "Controls".into()],
		sets: vec![
			Shown { row: Row::Retail(3), how: How::Byte(VIBRATION), label: Some("Vibration".into()), val: Val::OnOff(true) },
			Shown { row: Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE)), how: How::Byte(QS_PAUSE), label: Some("Quick Select Pause".into()), val: Val::OnOff(false) },
		],
		..Default::default()
	};
	let p = |r| (crate::modern_optlist_page::label(&f, r, 0), crate::modern_optlist_page::value(&f, r, 0));
	assert_eq!(p(Row::Retail(3)), ("Vibration".into(), "On".into()), "the Controls row shows its first setting");
	assert_eq!(p(Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE))), ("Quick Select Pause".into(), "Off".into()));
	assert_eq!(p(Row::Retail(1)), ("Save".into(), String::new()));
}

/// PAL RAM with the Options words: 0x1a7c38 = 0, 16:9 1, Vibration 1, Quick Select Pause 1 [C tour/find_title ram00700]; 0x1a7c1c =
/// Help Desk Voice 1, Text 1.
fn options_ram() -> Vec<u8> {
	let mut ram = vec![0u8; 0x1a_8000];
	ram[0x1a7c38..0x1a7c3c].copy_from_slice(&0x0101_0100u32.to_le_bytes());
	ram[0x1a7c1c..0x1a7c20].copy_from_slice(&0x0000_0101u32.to_le_bytes());
	ram
}

fn shown_pause() -> Vec<Shown> {
	let b = |row, a| Shown { row, how: How::Byte(a), label: None, val: Val::OnOff(true) };
	vec![
		b(Row::Retail(0), HELP_TEXT),
		b(Row::Pc(Pc::Toggle(HELP_VOICE, ID_VOICE)), HELP_VOICE),
		b(Row::Retail(3), VIBRATION),
		b(Row::Pc(Pc::Toggle(QS_PAUSE, ID_QS_PAUSE)), QS_PAUSE),
	]
}

// [b75 O] REVIEW_A O-m1: two acts on bytes of one aligned word in one field (two clicks in one field's requests: Controls and its
// Quick Select Pause row; Help Desk Text and Voice) give ONE write of that word with BOTH bytes flipped.
#[test]
fn two_acts_on_one_word_in_one_field_keep_both() {
	use crate::modern_optlist::field_acts;
	let ram = options_ram();
	let qs = Pc::Toggle(QS_PAUSE, ID_QS_PAUSE);
	let mut s = shown_pause();
	let (w, tab) = field_acts(&ram, &mut s, &[qs], &[Row::Retail(3)]);
	assert_eq!(w.0, [(0x1a7c38, 0x0000_0100)], "Vibration and Quick Select Pause both 0, 16:9 kept");
	assert_eq!(tab, None);
	assert_eq!((s[2].val.clone(), s[3].val.clone()), (Val::OnOff(false), Val::OnOff(false)), "both rows show the flip");
	let mut s = shown_pause();
	let (w, _) = field_acts(&ram, &mut s, &[Pc::Toggle(HELP_VOICE, ID_VOICE)], &[Row::Retail(0)]);
	assert_eq!(w.0, [(0x1a7c1c, 0)], "Help Desk Text and Voice both 0");
	// Two words in one field: one write each.
	let mut s = shown_pause();
	let (w, _) = field_acts(&ram, &mut s, &[qs], &[Row::Retail(0)]);
	assert_eq!(w.0, [(0x1a7c1c, 0x0000_0001), (0x1a7c38, 0x0001_0100)]);
	// The same row twice in one field (a click and its Cross): one flip.
	let mut s = shown_pause();
	let (w, _) = field_acts(&ram, &mut s, &[qs, qs], &[]);
	assert_eq!(w.0, [(0x1a7c38, 0x0001_0100)]);
}

#[test]
fn writes_fold_per_word() {
	let ram = options_ram();
	let mut w = Writes::default();
	assert_eq!(w.byte(&ram, VIBRATION), 1);
	w.set(&ram, VIBRATION, 0);
	assert_eq!((w.byte(&ram, VIBRATION), w.byte(&ram, QS_PAUSE), w.byte(&ram, crate::addrs::WIDE)), (0, 1, 1), "reads see the write");
	w.set(&ram, crate::addrs::WIDE, 0);
	assert_eq!(w.0, [(0x1a7c38, 0x0100_0000)]);
	w.set(&ram, crate::addrs::LANG, 3);
	assert_eq!(w.0, [(0x1a7c38, 0x0100_0000), (0x1a7c3c, 3)]);
}

// [b75 O] REVIEW_A O-n4: every PC row chosen in one field counts; the tab = the first chosen row with one.
#[test]
fn a_toggle_after_a_tab_click_in_one_field_is_kept() {
	use crate::modern_optlist::field_acts;
	let ram = options_ram();
	let qs = Pc::Toggle(QS_PAUSE, ID_QS_PAUSE);
	let mut s = shown_pause();
	let (w, tab) = field_acts(&ram, &mut s, &[Pc::Display, qs], &[]);
	assert_eq!((w.0, tab), (vec![(0x1a7c38, 0x0001_0100)], Some("display")), "the toggle after a Display click flips");
	let mut s = shown_pause();
	let (w, tab) = field_acts(&ram, &mut s, &[qs, Pc::Graphics, Pc::Display], &[]);
	assert_eq!((w.0.len(), tab), (1, Some("graphics")), "the first tab row wins");
	let mut s = vec![Shown { row: Row::Retail(2), how: How::Door(Pc::Display), label: None, val: Val::None }];
	let (w, tab) = field_acts(&ram, &mut s, &[Pc::Graphics], &[Row::Retail(2)]);
	assert_eq!((w.0.len(), tab), (0, Some("graphics")), "a chosen PC row before a door");
	let (_, tab) = field_acts(&ram, &mut s, &[], &[Row::Retail(2)]);
	assert_eq!(tab, Some("display"), "the door alone");
}

#[test]
fn language_acts_cycle_through_the_writes() {
	let ram = options_ram();
	let mut s = vec![Shown { row: Row::Retail(0), how: How::Lang, label: None, val: Val::Text(String::new()) }];
	let mut w = Writes::default();
	assert_eq!(act(&ram, &mut s, Row::Retail(0), &mut w), None);
	assert_eq!(w.0, [(0x1a7c3c, 2)], "English -> French");
	act(&ram, &mut s, Row::Retail(0), &mut w);
	assert_eq!(w.0, [(0x1a7c3c, 3)], "a second act in the same field goes on from the first (French -> German)");
}
