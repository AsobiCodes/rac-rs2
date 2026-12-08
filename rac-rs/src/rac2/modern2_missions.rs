//! R&C2 in-level Missions page, Modern 2.0 [b102 M3/M4, ledger R36]: a pure builder (list of missions left, the retail mission video
//! in a hole top right, the selected mission's text below it). Display only; helpers shared with `modern2_area_map.rs`.
use crate::modern2_area_map::{around_all, header2, hints, Btn, Built, Facts, Hole, BOTTOM, TOP};
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;
use rac_engine::ui::kit::text::{upper, wrap};
use rac_engine::ui::kit::TextMeasure;
use rac_engine::ui::prim::{Align, FontRole, Prim, Rect, Rgba, Symbol};

/// Crop of the retail mission video (fractions of the overlay quad's uv) [C: handoff_M2].
pub const VIDEO_SRC: [f32; 4] = [0.428, 0.174, 0.470, 0.440];
const VISIBLE: usize = 7;
const ROW_H: f32 = 50.0;
const ROW_GAP: f32 = 8.0;

/// The list's first visible row keeping the cursor on screen.
pub fn first_row(cur: Option<usize>, total: usize) -> usize {
	let c = cur.unwrap_or(0);
	c.saturating_sub(VISIBLE - 1).min(total.saturating_sub(VISIBLE))
}

pub fn build(f: &Facts, m: &dyn TextMeasure) -> Built {
	let a = f.area;
	let mut b = Built::default();
	let list = Rect::new(48.0, TOP, 452.0, BOTTOM - TOP);
	let vbox = Rect::new(524.0, TOP, 708.0, 352.0);
	let dbox = Rect::new(524.0, TOP + 366.0, 708.0, BOTTOM - TOP - 366.0);
	let video = f.hole_in(vbox.inset(14.0), VIDEO_SRC);
	b.holes.push(Hole { ..video });
	let rects = [video.rect];
	let out = &mut b.prims;
	around_all(out, k::PLANE, &rects, k::scrim);
	k::frame_window(out);
	header2(out, m, a, &a.words.missions);
	k::side_panel(out, list);
	around_all(out, vbox, &rects, |o| k::chamfer(o, vbox, k::CUT_ROW, col::CARD_TOP, col::CARD_BOTTOM, Some((1.0, col::CYAN.tint(0.4))), None));
	k::chamfer(out, video.rect.inset(-2.0), 0.0, Rgba::rgba(0, 0, 0, 0.0), Rgba::rgba(0, 0, 0, 0.0), Some((1.0, col::CYAN.tint(0.5))), None);
	k::chamfer(out, dbox, k::CUT_ROW, col::CARD_TOP, col::CARD_BOTTOM, Some((1.0, col::CYAN.tint(0.4))), None);
	let done = a.rows.iter().filter(|r| r.done).count();
	k::section_m(out, m, list.x + 24.0, list.y + 30.0, list.w - 48.0, &a.words.missions, &format!("{done}/{}", a.rows.len()));
	let first = first_row(a.cur, a.rows.len());
	for (i, row) in a.rows.iter().enumerate().skip(first).take(VISIBLE) {
		let r = Rect::new(list.x + 24.0, list.y + 52.0 + (i - first) as f32 * (ROW_H + ROW_GAP), list.w - 48.0, ROW_H);
		let sel = a.cur == Some(i);
		k::row_box(out, r, k::CUT_ROW, sel, false);
		let (label, _) = k::row_colours(sel, false);
		let bx = Rect::new(r.x + 16.0, r.cy() - 9.0, 18.0, 18.0);
		let fill = if row.done { col::GOLD } else { Rgba::rgba(0, 0, 0, 0.0) };
		out.push(Prim::RRect { rect: bx, radius: 3.0, fill, border: Some(rac_engine::ui::prim::Border { width: 1.5, colour: col::GOLD }) });
		k::text(out, bx.right() + 14.0, r.cy(), FontRole::SemiBold, 17.0, label, Align::Left, r.w - 70.0, 0.0, &row.name);
	}
	if let Some(sel) = a.cur.and_then(|c| a.rows.get(c)) {
		let (x, w) = (dbox.x + 28.0, dbox.w - 56.0);
		k::text(out, x, dbox.y + 34.0, FontRole::Condensed, 22.0, col::GOLD, Align::Left, w, 0.0, &upper(&sel.name));
		k::fade_line(out, x, x + w, dbox.y + 54.0);
		let text = if a.done_desc && a.desc.is_empty() { "Mission Completed.".to_string() } else { a.desc.clone() }; // [b102 review n1] the localised 0x112d
		let colour = if a.done_desc { col::GOLD } else { col::BODY };
		for (n, line) in wrap(m, FontRole::Regular, 16.0, &text, w).into_iter().take(5).enumerate() {
			k::text(out, x, dbox.y + 80.0 + n as f32 * 22.0, FontRole::Regular, 16.0, colour, Align::Left, w, 0.0, &line);
		}
	}
	hints(out, m, f, &[(Btn::Face(Symbol::Triangle), a.words.exit.as_str())]);
	b
}

#[cfg(test)]
#[path = "modern2_missions_tests.rs"]
mod tests;
