use super::*;
use rac_engine::input::kbm::{Input, Mouse, Wheel};
use rac_engine::ui::{font::FontMeasure, input::GlyphSet, ja, prim::{GlyphKind, Symbol}, skin};

fn facts() -> Facts {
	Facts {
		kind: crate::modern_help::Kind::Controls, caption: "Controls".into(), rows: vec!["Controls".into()],
		// Even a stale picture from another page cannot turn into a cutout.
		preview: Some([10, 20, 200, 80]), ..Facts::default()
	}
}

fn labels(page: &Built) -> Vec<&str> {
	page.prims.iter().filter_map(|p| match p { Prim::Text(t) => Some(t.text.as_str()), _ => None }).collect()
}

#[test]
fn gamepad_remaps_include_a_second_face_button_and_follow_the_shell() {
	let mut b = Binds::defaults(&TABLE);
	let jump = TABLE.index("jump").unwrap();
	b.1[jump] = [Some(3), Some(1)];
	for glyphs in [GlyphSet::PlayStation, GlyphSet::Letters, GlyphSet::Switch] {
		let look = Look { device: Device::Pad, glyphs, lang: 0 };
		let page = build(&facts(), &FontMeasure, look, &b);
		let seen = |kind: GlyphKind| page.prims.iter().filter(|p| matches!(p, Prim::Glyph { kind: g, .. } if *g == kind)).count();
		assert_eq!(seen(glyphs.glyph(Symbol::Cross)), 0);
		assert_eq!(seen(glyphs.glyph(Symbol::Triangle)), 2);
		assert_eq!(seen(glyphs.glyph(Symbol::Circle)), 2);
		let names = labels(&page);
		for key in ["LS", "RS", glyphs.triggers().0, glyphs.triggers().1, glyphs.shoulders().0, glyphs.shoulders().1, glyphs.select()] {
			assert!(names.contains(&key), "{key} absent in {glyphs:?}");
		}
		assert!(!names.contains(&"RMB"));
		assert_eq!(super::super::shell(&facts(), look).hints.len(), 1);
	}
}

#[test]
fn keyboard_includes_both_slots_and_aliases_without_inventing_cleared_keys() {
	let mut b = Binds::defaults(&TABLE);
	let look = Look::default();
	let guide = |b: &Binds| build(&facts(), &FontMeasure, look, b);
	let normal = guide(&b);
	let normal = labels(&normal);
	for name in ["Keyboard + mouse", "LMB", "RMB", "MMB", "Move forward", "Camera right"] {
		assert!(normal.contains(&name), "{name}");
	}
	b.0[TABLE.index("fire").unwrap()] = [None, None];
	b.0[TABLE.index("r2").unwrap()] = [Some(Input::Mouse(Mouse::Right)), Some(Input::Wheel(Wheel::Down))];
	b.0[TABLE.index("aim").unwrap()] = [Some(Input::Mouse(Mouse::Right)), Some(Input::Mouse(Mouse::Back))];
	let changed = guide(&b);
	let names = labels(&changed);
	assert!(names.contains(&"-") && !names.contains(&"LMB"));
	assert_eq!(names.iter().filter(|s| **s == "RMB").count(), 1);
	assert!(names.contains(&"Wheel down") && names.contains(&"Mouse 4"));
	assert!(!changed.prims.iter().any(|p| matches!(p, Prim::Glyph { .. })));
}

#[test]
fn both_skins_keep_a_read_only_guide_under_the_header_and_above_the_hints() {
	let b = Binds::defaults(&TABLE);
	for style in [skin::Skin::V1, skin::Skin::V2] {
		for lang in 0..5 {
			for device in [Device::Keyboard, Device::Pad] {
				let look = Look { device, lang, ..Look::default() };
				let page = skin::scoped(style, || build(&facts(), &FontMeasure, look, &b));
				assert_eq!(page.hole, Rect::default());
				assert_eq!(page.uv, [0.0; 4]);
				assert!(page.rows.is_empty() && page.row_at(640.0, 360.0).is_none());
				let titles = labels(&page);
				for label in [FIRST[lang], CROUCH[lang], STRAFE[lang], JUMP[lang], FIRE[lang], MAP[lang]] {
					assert!(titles.contains(&label), "{label}");
				}
				for p in &page.prims {
					match p {
						Prim::Text(t) => {
							assert!((116.0..656.0).contains(&t.y));
							assert!((0.0..1280.0).contains(&t.x));
						}
						Prim::Image { .. } | Prim::Art { .. } => panic!("Controls needs no texture"),
						Prim::Glyph { rect, .. } | Prim::RRect { rect, .. } | Prim::Chamfer { rect, .. } => {
							assert!(rect.y >= 116.0 && rect.bottom() <= 656.0);
							assert!(rect.x >= 0.0 && rect.right() <= 1280.0);
						}
						_ => {}
					}
				}
			}
		}
	}
}

#[test]
fn japanese_action_captions_translate_while_key_names_stay_literal() {
	let table = std::sync::Arc::new(ja::Table::from_tsvs(&[ja::ENGINE_TSV, include_str!("ja_ui.tsv")]));
	ja::scoped_table(table, || {
		for device in [Device::Keyboard, Device::Pad] {
			let look = Look { device, ..Look::default() };
			let b = Binds::defaults(&TABLE);
			for section in lines(look, &b) {
				for line in section {
					let name = match line { Line::Heading(s, _) | Line::Binding(s, _) => s };
					assert_ne!(ja::tr(name).as_ref(), name, "{name}");
				}
			}
			let body = build(&facts(), &FontMeasure, look, &b);
			let expected = if device == Device::Pad { "LS" } else { "LMB" };
			assert!(labels(&body).contains(&ja::keep_str(expected).as_ref()));
		}
	});
}
