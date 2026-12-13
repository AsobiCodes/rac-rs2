use super::*;
use crate::modern_help_page as page;
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::prim::Prim;

fn facts(cur: usize) -> Facts {
	Facts {
		rows: (0..7).map(|k| format!("Row {k}")).collect(),
		descs: (0..7).map(|k| format!("Description of row {k}. It is long enough to need a second line in the panel, maybe more.")).collect(),
		cur,
		tabs: (0..7).map(|k| format!("t{k}")).collect(),
		..Default::default()
	}
}

#[test]
fn gate_page_7_under_the_root() {
	assert!(gate(7, 2, 0x1fb8000));
	assert!(!gate(7, 2, 0) && !gate(7, 3, 1) && !gate(5, 2, 1) && !gate(52, 7, 1));
}

#[test]
fn rows_and_descriptions_line_up() {
	assert_eq!(NAMES.len(), DESCS.len());
	assert_eq!(NAMES[2], 0xb72); // Controls
	assert_eq!(DESCS[1], NAMES[1] + 1); // Help Log
}

#[test]
fn hit_rects_and_crop() {
	let b = page::build(&facts(2), &FontMeasure, 16.0 / 9.0);
	assert_eq!(b.rows.len(), 7);
	for (i, r) in b.rows.iter().enumerate() {
		assert_eq!(b.row_at(r.cx(), r.cy()), Some(i));
	}
	assert_eq!(b.row_at(5.0, 5.0), None);
	// the crop is inside the 512 x 448 overlay for every row and the hole inside the detail panel
	for k in 0..7 {
		let s = page::icon_src(k);
		assert!(s[0] + s[2] <= 512.0 && s[1] + s[3] <= 448.0, "row {k}");
	}
	assert!(b.uv.iter().all(|v| (0.0..=1.0).contains(v)));
	assert!(b.hole.w > 0.0 && b.hole.x >= 648.0 && b.hole.right() <= 1232.0);
	assert!(b.prims.iter().any(|p| matches!(p, Prim::Text(t) if t.text == "Row 2" && t.px > 30.0)));
}

#[test]
fn list_drive_is_the_roots() {
	let mut d = Drive::default();
	(d.target, d.confirm) = (Some(2), true);
	let seq: Vec<u16> = (0..12).map(|_| d.step(0, 7)).collect();
	assert_eq!(&seq[..2], &[crate::modern_screen::DOWN; 2]);
}

#[test]
fn v2_keeps_the_rows_and_the_hole() {
	let f = facts(2);
	let one = page::build(&f, &FontMeasure, 16.0 / 9.0);
	let two = rac_engine::ui::skin::scoped(rac_engine::ui::skin::Skin::V2, || page::build(&f, &FontMeasure, 16.0 / 9.0));
	// [b102 H4] 2.0 sits in the kit's body area (under the header bar), so the rects differ; rows, picture crop stay.
	assert_eq!(one.rows.len(), two.rows.len());
	assert_eq!(one.uv, two.uv);
	assert!(two.rows.len() == 7);
	assert!(two.rows.iter().all(|r| r.y >= 187.0 && r.bottom() <= 640.0), "rows between the header and the footer");
	assert!(two.hole.y >= 187.0 && two.hole.bottom() <= 640.0);
}

// [b126 Q2d] rac-rs2#28 "Help page icons wrong": the overlay holds retail's draw frame, 416 rows on the NTSC discs; a row's icon crop
// keeps its frame rows, so its v grows by 448 / 416 there (USA b125: row 7 showed the Gadgets plate), on PAL it is unchanged.
#[test]
fn help_icon_crop_follows_the_discs_frame_rows() {
	use crate::modern_grid_page::{ov_rows, uv_of};
	let s = page::icon_src(6);
	assert_eq!(ov_rows(), 448.0);
	let pal = uv_of(s);
	assert_eq!(pal[1], s[1] / 448.0);
	let ntsc = || {
		let u = uv_of(s);
		[ov_rows(), u[1], u[3], u[0], u[2]]
	};
	for [rows, v0, v1, u0, u1] in [crate::disc_usa::tests::as_usa(ntsc), crate::disc_usa::tests::as_jp(ntsc)] {
		assert_eq!(rows, 416.0);
		assert_eq!((v0, v1), (s[1] / 416.0, (s[1] + s[3]) / 416.0));
		assert_eq!((u0, u1), (pal[0], pal[2]), "x is the same 512 columns");
		assert!(v1 <= 1.0);
	}
}
