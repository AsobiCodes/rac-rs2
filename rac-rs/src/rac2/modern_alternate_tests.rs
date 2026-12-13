use super::*;
use crate::modern_optlist::linked::tests::{captures, put};
use rac_engine::ui::{font::FontMeasure, kit::page::PageHit, kit::page_draw, skin};

#[test]
fn extra_ui_picker_focus_follows_links_not_row_zero() {
	let mut r = vec![0; 0x11_0000];
	let p = 0x10_0000;
	put(&mut r, p + 0xe4, 2);
	for i in 0..5 {
		let w = p + 0x200 + i * 0x100;
		put(&mut r, p + 0xec + 4 * i, w);
		put(&mut r, w, p + 0x900);
		put(&mut r, w + 4, p + 0x910);
		put(&mut r, w + 0x30, 0x84);
		put(&mut r, w + 0x34, w + 0x50);
		put(&mut r, w + 0x38, p + 0x200 + ((i + 4) % 5) * 0x100);
		put(&mut r, w + 0x3c, p + 0x200 + ((i + 1) % 5) * 0x100);
		put(&mut r, w + 0x50, PLANETS[i as usize]);
	}
	put(&mut r, p + 0xe8, p + 0x600);
	assert!(scr::planet_chooser(&r, p), "init can disable the first action");
	assert_eq!(ring(&r, p, 0xec, 0x84, 5).unwrap().1, 4);
	put(&mut r, p + 0x63c, p + 0x300);
	assert!(ring(&r, p, 0xec, 0x84, 5).is_none());
	put(&mut r, p + 0x230, 0x80);
	assert!(!scr::planet_chooser(&r, p));
}

fn check_panel(f: &Facts, n: usize) {
	assert_eq!(f.kind, Kind::Title);
	for style in [skin::Skin::V1, skin::Skin::V2] {
		skin::scoped(style, || {
			let page = crate::modern_optlist_page::build(f, Default::default());
			let (layout, prims) = page_draw::frame(&page, &FontMeasure);
			assert!(page.shell.is_none() && !prims.is_empty());
			if f.title_menu {
				assert_eq!(layout.menu.len(), n);
				let b = layout.menu[f.sel].rect;
				assert_eq!(layout.hit(&page, b.cx(), b.cy()), PageHit::Menu(f.sel));
			} else {
				let rows = &layout.panel.as_ref().unwrap().items;
				assert_eq!(rows.len(), n);
				let b = rows[f.sel].rect;
				assert_eq!(layout.hit(&page, b.cx(), b.cy()), PageHit::Item(f.sel));
			}
		});
	}
}

#[test]
#[ignore = "local PAL, USA and Japanese linked menu records"]
fn extra_ui_alternate_records_three_discs() {
	captures(|r, t, p| {
		let get = |r: &[u8], page| read(r, &Snap { page, page_id: rd(r, page + 0xe4), ..Default::default() }, t);
		for (page, slot, n) in [(p[0], 0xec, 1), (p[1], 0xec, 5), (p[10], 0xf4, 3)] {
			for i in 0..n {
				let w = rd(r, page + slot + i * 4);
				put(r, page + 0xe8, w);
				let (f, cur) = get(r, page).unwrap_or_else(|| panic!("missing {page:x}"));
				assert_eq!(cur, i as usize);
				assert_eq!(f.retail.len(), n as usize);
				assert_eq!(f.title_menu, page == p[10]);
				check_panel(&f, n as usize);
			}
		}
		let w = rd(r, p[11] + 0xe8);
		let title_first = rd(r, p[10] + 0xf4);
		let base = rd(r, title_first + 0x34) + 0x48;
		assert!(get(r, p[11]).is_none(), "await the init callback");
		for (off, n) in [(0x30, 2), (0, 3)] {
			put(r, w + 0x34, base + off);
			let (opts, _) = get(r, p[11]).unwrap();
			check_panel(&opts, n);
			assert_eq!(get(r, p[13]).is_some(), n == 3);
		}
		let (video, _) = get(r, p[13]).unwrap();
		check_panel(&video, 1);
		let toggle = rd(r, p[13] + 0xe8);
		put(r, toggle + 0x3c, 13);
		assert!(get(r, p[13]).is_none(), "yield to the retail switch");
		let sound_widget = rd(r, p[12] + 0xe8);
		for cur in 0..3 {
			put(r, sound_widget + 0x40, cur);
			let (sound, row) = get(r, p[12]).unwrap();
			assert_eq!(row, cur as usize);
			assert_eq!(sound.sound.as_ref().unwrap().cursor, row);
			check_panel(&sound, 3);
		}
		put(r, sound_widget + 0x40, 3);
		assert!(get(r, p[12]).is_none());
		put(r, p[1] + 0xe8, title_first);
		assert!(get(r, p[1]).is_none(), "no focus outside the ring");
	});
}
