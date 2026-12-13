use super::*;
use crate::modern_help_page as page;
use rac_engine::ui::{font::FontMeasure, skin};

#[test]
fn special_rows_scroll_and_hit_their_real_indices_in_both_skins() {
	for skin in [skin::Skin::V1, skin::Skin::V2] {
		for cur in [0, 5, 15, 29] {
			let f = Facts {
				kind: Kind::Skills,
				caption: "Skills".to_owned(),
				cur,
				rows: (0..30).map(|i| format!("Row {i}")).collect(),
				..Facts::default()
			};
			let b = skin::scoped(skin, || page::build(&f, &FontMeasure, 16.0 / 9.0));
			assert_eq!(b.rows.len(), 9);
			assert_eq!(b.hole.w, 0.0);
			assert_eq!(f.kind.tab(), 6);
			let r = b.rows[cur - b.first];
			assert_eq!(b.row_at(r.cx(), r.cy()), Some(cur));
			assert!(b.rows.last().unwrap().bottom() <= 640.0);
		}
	}
}

fn store(ram: &mut [u8], a: usize, v: u32) {
	ram[a..a + 4].copy_from_slice(&v.to_le_bytes());
}

#[test]
fn special_distinguishes_shared_ids_and_rejects_stale_links() {
	let mut r = vec![0; 0x11_0000];
	const ROOT: usize = 0x10_3000;
	const CHILD: usize = 0x10_4000;
	const TABLE: usize = 0x10_1000;
	store(&mut r, TABLE + 12, CHILD as u32);
	store(&mut r, CHILD + 0xe0, ROOT as u32);
	store(&mut r, ROOT + 0xe0, 0x10_2000);
	store(&mut r, ROOT + 0xe4, PAGE);
	store(&mut r, 0x10_20e4, 2);
	let classify = |r: &[u8], page| tree(r, &Snap { page, page_id: PAGE, ..Snap::default() }, TABLE as u32).map(|x| x.1);
	assert_eq!(classify(&r, ROOT as u32), Some(Kind::Special));
	assert_eq!(classify(&r, CHILD as u32), Some(Kind::Cheats));
	assert_eq!(classify(&r, 0x10_6000), None);
	store(&mut r, ROOT + 0xe0, 0);
	assert_eq!(classify(&r, CHILD as u32), None);
}

// Local-only disc data. Reuse the level's actual linked page records, text,
// handler operands and flags. The snapshot is on Gadgets so only initialize
// the list widget and point the local Snap at each of its linked page records.
#[test]
#[ignore = "requires local PAL fg1/0279"]
fn special_pal_level6_all_lists() {
	let mut r = std::fs::read("./rac2/states/fg1/0279/eeMemory.bin").expect("PAL level 6 state");
	for page in [0x28bb48, 0x28bc78, 0x28bf88, 0x28c0b8] {
		assert_eq!(crate::modern_screen::planet_chooser(&r, page), page < 0x28bf88);
	}
	let texts = Texts::find(&r).expect("live level 6 text table");
	let mut s = Snap { page_id: 9, depth: 2, base: 0x1a90cc, manager: 0x1fb8000, ..Snap::default() };
	store(&mut r, 0x1ff4528, 0x294138);
	store(&mut r, 0x1ff43d0, 0);
	for (page, kind, n) in [
		(0x28e8d8, Kind::Special, 6), (0x28ea60, Kind::Cheats, 9), (0x28eb90, Kind::Skills, 30),
		(0x28ed80, Kind::Movies, 4), (0x28ef18, Kind::Cinematics, 33), (0x28f0b0, Kind::Shortcuts, 8),
		(0x28f248, Kind::Random, 5), (0x28f958, Kind::FirstPerson, 1),
	] {
		s.page = page;
		let f = read(&r, &s, texts).unwrap_or_else(|| panic!("missing {kind:?}"));
		assert_eq!((f.kind, f.rows.len()), (kind, n));
		assert_eq!(f.descs.len(), n);
	}
	for (page, slot, count) in [(0x28f3e0, 0xf4, 18), (0x28f5d0, 0xf4, 6), (0x28f7c0, 0xf0, 7)] {
		s.page = page;
		let image = rd(&r, page + slot) as usize;
		assert!(read(&r, &s, texts).is_none());
		for (i, v) in [120, 45, 256, 256].into_iter().enumerate() {
			store(&mut r, image + 0x18 + 4 * i, v);
		}
		let f = read(&r, &s, texts).unwrap_or_else(|| panic!("gallery {page:x}"));
		assert_eq!((f.kind, f.rows.len()), (Kind::Gallery, count));
		assert_eq!(f.preview, Some([120, 45, 256, 256]));
	}
	for i in 3..6 {
		store(&mut r, 0x29413c + i * 20, LOCK);
		store(&mut r, 0x294144 + i * 20, 0);
	}
	s.page = 0x28e8d8;
	let f = read(&r, &s, texts).unwrap();
	assert!(f.rows[3..].iter().all(|s| s == "????"));
	assert!(f.descs[3..].iter().all(String::is_empty));
	s.page = 0x28f248;
	assert!(read(&r, &s, texts).is_none());
}

#[test]
fn gallery_only_hit_tests_valid_neighbors_and_uses_left_right() {
	use crate::modern_screen::{DOWN, LEFT, RIGHT, UP};
	let f = Facts {
		kind: Kind::Gallery, preview: Some([120, 45, 256, 256]),
		rows: vec!["Picture".to_owned(); 6], ..Facts::default()
	};
	for skin in [skin::Skin::V1, skin::Skin::V2] {
		let b = skin::scoped(skin, || page::build(&f, &FontMeasure, 16.0 / 9.0));
		assert!(b.gallery && b.hole.w > 0.0 && b.hole.h > 0.0);
		assert_eq!(b.row_at(b.hole.cx(), b.hole.cy()), None);
		assert_eq!(b.row_at(b.rows[1].cx(), b.rows[1].cy()), Some(1));
		assert_eq!(b.rows.iter().filter(|r| r.w > 0.0).count(), 1);
	}
	assert_eq!(Kind::Gallery.pulse(UP), LEFT);
	assert_eq!(Kind::Gallery.pulse(DOWN), RIGHT);
	assert_eq!(Kind::Gallery.pulse(0x10), 0x10);
	assert_eq!(Kind::Special.pulse(DOWN), DOWN);
}

#[test]
#[ignore = "requires local PAL B139 pause captures"]
fn b140_help_and_special_live_pages() {
	use crate::modern_open::{snap, Locs};
	use std::path::Path;
	let root = Path::new("./scratch_rc2_b42");
	let locs = Locs { base: 0x1a90cc, g: 0x1ff740, at: 0, base_from: 0 };
	for (field, kind, n, image) in [
		(160, Kind::Special, 6, false), (260, Kind::Skills, 30, false),
		(230, Kind::Monsterpedia, 0, true), (300, Kind::Log, 36, false),
		(370, Kind::Controls, 1, false), (440, Kind::Moves, 15, true),
		(510, Kind::Weapons, 10, true), (580, Kind::Gadgets, 4, true), (650, Kind::Ship, 1, false),
	] {
		let dir = if kind.tab() == TAB { "special-table" } else { "help-table" };
		let filename = format!("ram{field:05}.bin");
		let r = std::fs::read(root.join("b141/ship/private").join(&filename))
			.or_else(|_| std::fs::read(root.join("b140").join(dir).join(&filename)))
			.or_else(|_| std::fs::read(root.join(&filename))).unwrap_or_else(|_| panic!("missing local {dir}/{filename}"));
		let s = snap(&r, &locs).unwrap();
		let texts = Texts::find(&r).unwrap();
		let f = if kind.tab() == TAB { read(&r, &s, texts) } else { guide(&r, &s, texts) }
			.unwrap_or_else(|| panic!("missing {kind:?} for {field}"));
		assert_eq!(f.kind, kind);
		if n != 0 { assert_eq!(f.rows.len(), n, "{kind:?}"); }
		assert_eq!(f.preview.is_some(), image);
		assert!(!f.rows[f.cur].is_empty());
		if kind == Kind::Special { assert!(f.rows[3..].iter().all(|s| s == "????")); }
		if kind == Kind::Skills { assert_eq!(f.cur, 1); }
		if kind == Kind::Controls {
			let options = Snap { page: 0x28e2c0, ..s };
			assert!(guide(&r, &options, texts).is_none());
		}
		for skin in [skin::Skin::V1, skin::Skin::V2] {
			let b = skin::scoped(skin, || page::build(&f, &FontMeasure, 16.0 / 9.0));
			assert_eq!(b.hole.w > 0.0, image);
			if kind == Kind::Controls {
				assert!(b.rows.is_empty());
				assert_eq!(b.uv, [0.0; 4]);
				assert!(b.prims.iter().any(|p| matches!(p, rac_engine::ui::prim::Prim::Text(t) if t.text == "Quick Select")));
			}
			assert!(!b.prims.is_empty());
		}
	}
}

#[test]
fn child_clicks_reach_clamped_lists_and_never_confirm_in_transit() {
	use crate::modern_screen::{DOWN, RIGHT};
	use rac_engine::input::binds::{BIT, CROSS};
	let mut child = None;
	super::super::child_request(&mut child, Kind::Cinematics, 32, true);
	let mut w = child.unwrap();
	for cur in 0..32 {
		assert_eq!(std::array::from_fn(|_| w.step(cur, 33, true)), [DOWN, DOWN, 0, 0]);
	}
	assert_eq!(w.step(32, 33, true), BIT[CROSS]);
	for kind in [Kind::Skills, Kind::Gallery, Kind::Monsterpedia, Kind::Ship, Kind::Log] {
		let mut child = None;
		super::super::child_request(&mut child, kind, 2, true);
		let mut w = child.unwrap();
		assert_eq!(w.then(), 0);
		assert_eq!(kind.pulse(w.step(0, 3, true)), if kind.arrows() { RIGHT } else { DOWN });
	}
}

#[test]
#[ignore = "local PAL, USA and Japanese linked menu records"]
fn extra_ui_special_live_tables_three_discs() {
	use crate::modern_optlist::linked::tests::{captures, put};
	captures(|r, texts, p| {
		// In the local records the two code layouts select four or five
		// movie names. Supply only the missing depth-two list state.
		let (table, pages, movies) = match p[0] {
			0x28bb48 => (0x294138, [0x28e8d8, 0x28ea60, 0x28eb90, 0x28ed80, 0x28ef18, 0x28f0b0, 0x28f248, 0x28f3e0, 0x28f5d0, 0x28f7c0, 0x28f958], 4),
			0x281908 => (0x28a170, [0x284698, 0x284820, 0x284950, 0x284b40, 0x284cd8, 0x284e70, 0x285008, 0x2851a0, 0x285390, 0x285580, 0x285718], 5),
			0x2858a8 => (0x28e110, [0x288638, 0x2887c0, 0x2888f0, 0x288ae0, 0x288c78, 0x288e10, 0x288fa8, 0x289140, 0x289330, 0x289520, 0x2896b8], 5),
			_ => unreachable!(),
		};
		let locs = crate::modern_open::find(r).expect("live menu locations");
		let base = locs.base;
		let manager = rd(r, base);
		assert_eq!(manager, 0x1fb8000);
		let list = manager + mgr_off(LIST_OFF);
		put(r, list + 0x318, table);
		put(r, list + 0x31c, 2);
		put(r, list + 0x1c0, 0);
		let get = |r: &mut [u8], page| {
			put(r, locs.g + 0x14, page);
			read(r, &crate::modern_open::snap(r, &locs)?, texts)
		};
		for (i, (kind, n)) in [
			(Kind::Special, 6), (Kind::Cheats, 9), (Kind::Skills, 30), (Kind::Movies, movies), (Kind::Cinematics, 33),
			(Kind::Shortcuts, 8), (Kind::Random, 5), (Kind::Gallery, 18), (Kind::Gallery, 6), (Kind::Gallery, 7), (Kind::FirstPerson, 1),
		].into_iter().enumerate() {
			let page = pages[i];
			if kind == Kind::Gallery {
				let image = rd(r, page + if i == 9 { 0xf0 } else { 0xf4 });
				for (j, v) in [120, 45, 256, 256].into_iter().enumerate() { put(r, image + 0x18 + 4 * j as u32, v); }
			}
			let f = get(r, page).unwrap_or_else(|| panic!("missing {kind:?} for {page:x}"));
			assert_eq!((f.kind, f.rows.len()), (kind, n), "{page:x}");
			assert_eq!(f.kind.tab(), 6);
		}
		let operand = rd(r, entry(r, pages[0], 0).unwrap() + 0x84);
		let gp = base.wrapping_sub((operand as i16 as i32) as u32);
		let draw = entry(r, pages[3], 4).unwrap();
		let flags = if movies == 4 { rel(r, draw + 0x40, 0x2797, gp) } else { rel(r, draw + 0x24, 0x2794, gp) }.unwrap();
		for i in 0..movies { put(r, flags + i as u32 * 4, 1); }
		put(r, flags - 4, movies as u32 - 1);
		let f = get(r, pages[3]).unwrap();
		assert_eq!(f.cur, movies - 1);
		assert_eq!(f.rows[f.cur], texts.get(r, 0xc25).unwrap());
		if movies == 5 { assert_eq!(f.rows[2], texts.get(r, 0xc27).unwrap()); }
		put(r, flags, 2);
		assert!(get(r, pages[3]).is_none());
	});
}
