//! Modern 2.0 Ship Shack page tests (build 100, R2d): same contract as 1.0 (rows, buy button, prompt, fixed ship window).
use super::*;
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::skin::{scoped, Skin};

fn shack(rar: u32, stage: u32, cur: usize) -> Shack {
	let entries = (0..4).map(|i| Entry { pick: Pick::Part(i), name: PART_NAMES[i].to_string(), cost: 10 + i as u32, desc: "A part for the ship that does things.".into() }).collect();
	Shack { entries, cur, stage, rar, walk: None }
}

fn b(s: &Shack, v2: bool) -> Built {
	let f = Facts { shop: s, focus: None, scroll: 0, lang: 0, device: Device::Keyboard, glyphs: GlyphSet::from_index(0) };
	scoped(if v2 { Skin::V2 } else { Skin::V1 }, || build(&f, &FontMeasure)).expect("page")
}

#[test]
fn v2_keeps_rows_and_buy() {
	let s = shack(30, 0, 1);
	let (a, c) = (b(&s, false), b(&s, true));
	assert_ne!(a.prims, c.prims);
	assert_eq!(c.rows.len(), 4);
	assert_eq!((c.rows[0].1.x, c.rows[0].1.w), (a.rows[0].1.x, a.rows[0].1.w));
	assert_eq!(c.sel, 1);
	let buy = c.buy.unwrap();
	assert_eq!(c.hit(buy.cx(), buy.cy()), Hit::Buy);
	assert!(b(&shack(1, 0, 0), true).buy.is_none(), "no buy without Raritanium");
}

#[test]
fn v2_prompt_buttons_and_the_ship_window() {
	let c = b(&shack(30, 2, 0), true);
	let (ok, no) = (c.confirm.unwrap(), c.cancel.unwrap());
	assert_eq!(c.hit(ok.cx(), ok.cy()), Hit::Confirm);
	assert_eq!(c.hit(no.cx(), no.cy()), Hit::Cancel);
	let h = hole();
	assert!(ok.bottom() < 720.0 && ok.y > h.bottom(), "the dialog stands below the ship window");
	let plain = b(&shack(30, 0, 0), true);
	assert!(plain.prims.iter().any(|p| matches!(p, Prim::ClipPush { .. })), "scrim is cut around the ship window");
}

/// A fixed-advance measure: a Japanese character is one em wide, any other 0.55 em.
struct Em;
impl TextMeasure for Em {
	fn width(&self, _: FontRole, px: f32, t: &str) -> f32 {
		t.chars().map(|c| if (c as u32) >= 0x3000 { px } else { px * 0.55 }).sum()
	}
}

#[test]
fn v2_long_names_go_over_two_lines_clear_of_the_status_word() {
	// [jp F4] "Triple turbo engine" in Japanese touched "Need Raritanium"; longer names were squeezed and cut with an ellipsis.
	let cw = run_width(&Em, FontRole::SemiBold, 12.0, NEED[0], 0.1);
	let room = (LIST.w - 24.0) - 16.0 - 70.0 - cw - 16.0;
	let jp = "\u{30c8}\u{30ea}\u{30d7}\u{30eb}\u{30bf}\u{30fc}\u{30dc}\u{30fb}\u{30a8}\u{30f3}\u{30b8}\u{30f3}";
	let lay = v2::name_lay(jp, room, &Em);
	assert_eq!(lay.lines.len(), 2, "{lay:?}");
	assert!(lay.lines[0].ends_with('\u{30fb}'), "breaks after the middle dot: {lay:?}");
	assert_eq!(lay.lines.concat(), jp);
	for l in &lay.lines {
		assert!(run_width(&Em, FontRole::SemiBold, lay.px, l, 0.0) <= room, "{l} fits uncut");
	}
	let half = |px: f32| px * 0.5;
	assert!(lay.ys[0] - half(lay.px) >= 0.0 && lay.ys[0] + half(lay.px) <= lay.ys[1] - half(lay.px));
	assert!(lay.ys[1] + half(lay.px) <= lay.cost_dy - 7.0 && lay.cost_dy + 7.0 <= ROW_H, "cost line under the name, inside the row");
	let short = v2::name_lay("Triple Boost", room, &Em);
	assert_eq!((short.lines.len(), short.px, short.ys[0], short.cost_dy), (1, 18.0, 20.0, 41.0), "a name that fits keeps the old row");
	let unbroken = v2::name_lay("Hyperspacewarpsystemnumbertwo", room, &Em);
	assert_eq!((unbroken.lines.len(), unbroken.px), (1, 18.0), "no break point: one squeezed line as before");
}

#[test]
fn v2_row_names_leave_a_gap_to_the_status_word() {
	let mut s = shack(1, 0, 0);
	s.entries[1].name = "Nuclear Detonation Device Mk II".into();
	let c = b(&s, true);
	let texts: Vec<_> = c.prims.iter().filter_map(|p| match p { Prim::Text(t) => Some(t), _ => None }).collect();
	for (i, r) in &c.rows {
		let chip = texts.iter().find(|t| t.text == NEED[0] && t.y > r.y && t.y < r.bottom()).expect("status word");
		let chip_left = chip.x - (chip.max_w - 4.0);
		let names: Vec<_> = texts.iter().filter(|t| t.x == r.x + 70.0 && t.role == FontRole::SemiBold && t.y > r.y && t.y < r.bottom()).collect();
		assert!(!names.is_empty(), "row {i} has a name");
		for t in &names {
			assert!(t.x + t.max_w + 16.0 <= chip_left + 1e-3, "row {i}: name room ends 16 before the status word");
			assert!(run_width(&FontMeasure, t.role, t.px, &t.text, 0.0) * 0.8 <= t.max_w, "row {i}: '{}' is not cut", t.text);
		}
	}
}
