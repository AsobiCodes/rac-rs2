//! Tests of R&C2's modern menu table (modern_menu.rs): the table is valid, every row reads and writes its pc_options key, the presets
//! name only rows.
use super::*;

#[test]
fn the_table_is_valid() {
	assert_eq!(menu().validate(), Vec::<String>::new());
	assert_eq!(TABS.iter().map(|t| t.id).collect::<Vec<_>>(), ["display", "graphics", "camera", "controls"]);
}

#[test]
fn game_and_mods_tabs_exist_and_fast_travel_is_off_by_default() { // [b56 R]
	let m = menu();
	assert_eq!(m.tabs.iter().map(|t| t.id).collect::<Vec<_>>()[..6], ["display", "graphics", "camera", "controls", "game", "mods"]);
	let ft = m.find("fasttravel").expect("the Fast travel row");
	assert_eq!((ft.kind, ft.def), (rac_engine::ui::RowKind::Toggle, 0), "retail's whole flight by default");
	assert_eq!(m.tabs[4].sections[0].rows[0].id, "fasttravel");
	assert!(m.find("mods_load").is_some());
	assert!(m.presets.iter().all(|p| p.sets.iter().all(|(id, _)| *id != "fasttravel" && !id.starts_with("mod"))), "not Graphics rows");
}

#[test]
fn every_row_has_a_value_and_its_default_on_a_new_file() {
	let o = PcOptions::new();
	for (_, _, r) in menu().rows() {
		// aspect: an engine static other tests move (aspect_box::current).
		// upscaler / upscale_q: engine statics too (upscale_choice; modern_rows_upscale.rs and the engine's own tests).
		if r.kind == rac_engine::ui::RowKind::Preset || r.kind == rac_engine::ui::RowKind::Bind || engine_static(r.id) || host_view(r.id) {
			continue;
		}
		assert_eq!(value(&o, r.id), Some(r.def), "row {} on an empty file", r.id);
	}
	assert_eq!(value(&o, "fog"), Some(3), "the fog row (wave 4.1), High by default as R&C1");
	assert_eq!(value(&o, "particles"), Some(3), "the particles row (wave 4.2), High by default as R&C1");
	assert_eq!(value(&o, "clouds"), Some(0), "the clouds row (b45): Classic on a new file, the sky stays retail's");
	assert_eq!(value(&o, "no_such_row"), None, "rows R&C2 does not show are unknown");
}

/// Rows whose value lives in an engine static that other tests move while these run (aspect_box, upscale_choice, resolution,
/// picture_adjust, fgen_follow): checked by their own tests (modern_rows_display.rs, modern_rows_upscale.rs, the engine's).
fn engine_static(id: &str) -> bool {
	// [b58 M5] leftright / updown: the statics PENDING / MIRROR of modern_rows_input.rs (the round-trip test below sets them); their
	// default is checked by `modern_rows_input` tests.
	matches!(id, "aspect" | "resolution" | "brightness" | "contrast" | "framegen" | "leftright" | "updown") || id.starts_with("upscale")
}

/// Rows that are no setting: the Controls tab's Show row (b45 P6, keyboard / controller view) is a switch of the page kept in a host
/// static, read and set through `pc_controls::value` / `act` (the `Pack::ui` hooks), never through the options file.
fn host_view(id: &str) -> bool {
	id == "bind_view" || mods_tab(id) // [b56 R] the Mods tab: the launcher's active.txt, not the options file
}

/// The Mods tab's rows: script mods ([b56 R]) and texture packs ([b63]), all in the launcher's active.txt.
fn mods_tab(id: &str) -> bool {
	id == "mods_load" || id.starts_with("mod_") || id == "texpacks_load" || id.starts_with("texpack_")
}

#[test]
fn every_value_of_every_row_round_trips_through_the_file() {
	for (_, _, r) in menu().rows() {
		let vals: Vec<i32> = match r.kind {
			rac_engine::ui::RowKind::Choice => (0..r.values.len() as i32).collect(),
			rac_engine::ui::RowKind::Toggle => vec![0, 1],
			rac_engine::ui::RowKind::Slider { min, max, step, .. } => (min..=max).step_by(step as usize).collect(),
			rac_engine::ui::RowKind::Preset | rac_engine::ui::RowKind::Bind => continue,
		};
		if mods_tab(r.id) {
			continue; // [b56 R] the launcher's active.txt (modern_rows_game.rs tests), not the options file
		}
		if host_view(r.id) {
			assert!(crate::pc_controls::value(r.id).is_some(), "row {}: the page's own switch", r.id);
			continue;
		}
		for v in vals {
			let mut o = PcOptions::new();
			assert!(apply(&mut o, r.id, v), "row {}", r.id);
			// Through the file text, as `options::change` saves it and the next start reads it.
			let o = PcOptions::parse(&o.to_text());
			if engine_static(r.id) {
				continue; // these values live in engine statics, checked by their own tests
			}
			assert_eq!(value(&o, r.id), Some(v), "row {} value {v}", r.id);
		}
	}
}

#[test]
fn shadows_read_high_on_a_new_file_and_the_verdict_needs_enhanced() {
	let mut o = PcOptions::new();
	assert_eq!(value(&o, "shadows"), Some(3), "a new file shows High (inert with Classic)");
	assert!(!crate::options::verdict(&o).shadows, "Classic lighting: no sun pass");
	apply(&mut o, "lighting", 1);
	assert_eq!(value(&o, "shadows"), Some(3), "Enhanced: High");
	assert_eq!(crate::options::verdict(&o).shadows_q, 3, "Enhanced: the verdict is High too");
	apply(&mut o, "shadows", 0);
	assert_eq!(value(&o, "shadows"), Some(0), "an explicit Off stays");
}

/// [b56 Q3] Rows where a new file deliberately sits below the High preset (their defaults keep retail's look or the cheap path).
/// Every other High value must equal the default: a new row's default that differs from High has to be listed here on purpose.
const NEW_FILE_BELOW_HIGH: [&str; 7] = ["clouds", "lighting", "gi", "draw", "vegetation", "furstyle", "metal"];

#[test]
fn a_new_file_matches_high_except_the_listed_rows() {
	let o = PcOptions::new();
	let mut differ: Vec<&str> = HIGH.into_iter().filter(|(id, v)| value(&o, id) != Some(*v)).map(|(id, _)| id).collect();
	differ.sort();
	let mut want = NEW_FILE_BELOW_HIGH.to_vec();
	want.push("metal_reflect");
	want.sort();
	assert_eq!(differ, want, "the rows where a new file differs from High");
}

/// The Graphics rows no preset sets: the upscaler choice, its quality and Frame generation are hardware / taste, not a quality level.
// [b133 WD] weaponfx is back in the presets (Low Original, Medium / High Enhanced; out since b126 while its looks waited).
const NOT_IN_PRESETS: [&str; 3] = ["upscaler", "upscale_q", "framegen"];

#[test]
fn presets_cover_every_graphics_row() { // [b56 Q3] "preset high means everything on high": no row may be left out of a preset
	let m = menu();
	let tab = m.tabs.iter().position(|t| t.id == "graphics").unwrap();
	for (t, _, r) in m.rows() {
		if t != tab || r.kind == rac_engine::ui::RowKind::Preset || NOT_IN_PRESETS.contains(&r.id) {
			continue;
		}
		let top = match r.kind {
			rac_engine::ui::RowKind::Choice => r.values.len() as i32 - 1,
			rac_engine::ui::RowKind::Toggle => 1,
			rac_engine::ui::RowKind::Slider { max, .. } => max,
			_ => panic!("row {} has a kind the presets do not know", r.id),
		};
		for (n, p) in m.presets.iter().enumerate() {
			let v = p.sets.iter().find(|(id, _)| *id == r.id).unwrap_or_else(|| panic!("row {} is missing from preset {n}", r.id)).1;
			assert!((0..=top).contains(&v), "row {} preset {n} value {v}", r.id);
		}
		let high = m.presets[2].sets.iter().find(|(id, _)| *id == r.id).unwrap().1;
		assert_eq!(high, top, "row {}: High must be the row's highest value", r.id);
	}
	assert!(NOT_IN_PRESETS.iter().all(|id| m.find(id).is_some()), "NOT_IN_PRESETS names a row that no longer exists");
}

#[test]
fn presets_name_only_rows_and_send_the_texture_filter() {
	let ids: Vec<&str> = menu().rows().map(|(_, _, r)| r.id).collect();
	for p in menu().presets {
		for (id, _) in p.sets {
			assert!(ids.contains(id), "preset row {id}");
		}
	}
	assert!(menu().presets.iter().all(|p| p.sets.contains(&("texfilter", 1))));
}

#[test]
fn the_camera_row_says_classic_needs_a_restart() {
	let cam = menu().rows().find(|(_, _, r)| r.id == "camera").unwrap().2;
	assert!(cam.note.is_some());
}

#[test]
fn presets_cover_clouds_like_r_and_c_one() { // [b55 N4]
	let c: Vec<i32> = menu().presets.iter().map(|p| p.sets.iter().find(|(id, _)| *id == "clouds").unwrap().1).collect();
	assert_eq!(c, [0, 1, 3]);
	let mut o = PcOptions::new();
	assert!(apply(&mut o, "clouds", 3));
	assert_eq!(value(&o, "clouds"), Some(3));
}

/// [b23 F] Every drawn Options text fits its box and every detail panel (stacked upscaler chips included) ends above its meter /
/// footer, in all five languages and both skins (1.0 and 2.0).
#[test]
fn every_text_fits_and_every_detail_panel_ends_above_its_footer() {
	let make = || -> Box<dyn rac_engine::ui::kit::TextMeasure + Send> { Box::new(rac_engine::ui::font::FontMeasure) };
	// A text the renderer only squeezes (scale >= 0.8) is allowed in both skins; one it would cut with an ellipsis is a hit.
	let min = |_| rac_engine::ui::fit::RENDER_MIN_SHRINK;
	assert_eq!(rac_engine::ui::fit::overflows_at(menu(), &make, min), Vec::<String>::new(), "no text is cut in its box");
	assert_eq!(rac_engine::ui::fit::detail_cuts(menu(), &make), Vec::<String>::new(), "every detail text fits above its meter / footer");
}

/// [b21 M] Every row of every Options tab can be shown fully by the scroll the game sets (the last row of the longest tab included),
/// and the list ends above the hint bar. Layout is in design units: the window scale is uniform, so this holds at 1920x1080,
/// 1024x768 and 2560x1080 alike.
#[test]
fn every_options_row_can_be_shown_above_the_hint_bar() {
	let bad = rac_engine::ui::fit::list_cuts(menu(), &|| Box::new(rac_engine::ui::font::FontMeasure));
	assert!(bad.is_empty(), "{} rows cut, first: {:?}", bad.len(), bad.first());
}

/// [b22 B2] The same on the Japan disc: no translated Options text is cut (the renderer squeezes a run down to 0.8 of its size, then
/// ends it with an ellipsis; `fit::overflows_ja` reports the texts that would need more), in both skins. The texts that are only
/// squeezed (0.8..1.0) are printed for information, not failed.
#[test]
fn every_japanese_options_text_fits_its_box() {
	let table = std::sync::Arc::new(rac_engine::ui::ja::Table::from_tsvs(&[rac_engine::ui::ja::ENGINE_TSV, crate::ja_ui::TSV]));
	let make = || -> Box<dyn rac_engine::ui::kit::TextMeasure + Send> { Box::new(rac_engine::ui::font::FontMeasure) };
	let bad = rac_engine::ui::fit::overflows_ja(menu(), &make, &table);
	let squeezed = rac_engine::ui::fit::overflows_ja_at(menu(), &make, &table, 1.0);
	eprintln!("{} Japanese texts squeezed or cut:\n{}", squeezed.len(), squeezed.join("\n"));
	assert!(bad.is_empty(), "{} Japanese texts cut by the renderer: {:#?}", bad.len(), bad);
}
