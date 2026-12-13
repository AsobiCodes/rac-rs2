use super::*;
use crate::modern_help_page as page;
use crate::modern_optlist::linked::tests::{captures, put};
use crate::modern_screen::{DOWN, LEFT, RIGHT, UP};
use rac_engine::input::binds::{BIT, CIRCLE, CROSS};
use rac_engine::ui::{font::FontMeasure, skin};

#[test]
fn extra_ui_click_stays_with_the_displayed_record() {
	let mut f = Facts { record: 1, kind: Kind::Special, rows: vec!["a".into(), "b".into()], ..Default::default() };
	let mut click = crate::modern_help::Click { record: 1, row: 1, pick: true, back: false };
	assert!(click.applies(&f));
	f.record = 2;
	f.kind = Kind::Movies;
	assert!(!click.applies(&f));
	click.record = 2;
	f.rows.pop();
	assert!(!click.applies(&f));
	click.back = true;
	assert!(click.applies(&f));
	f.record = 1;
	assert!(!click.applies(&f));
}

#[test]
fn extra_ui_album_edges_wrap_once_with_retail_buttons() {
	for (kind, n, prev, next) in [(Kind::Sketchbook, 30, BIT[CIRCLE], BIT[CROSS]), (Kind::Epilogue, 12, LEFT, RIGHT)] {
		assert!(!kind.selects());
		assert_eq!(kind.pulse(UP), prev);
		assert_eq!(kind.pulse(DOWN), next);
		for (cur, target, key) in [(0, n - 1, prev), (n - 1, 0, next)] {
			let f = Facts { kind, cur, rows: vec!["Picture".into(); n], preview: Some([24, 28, 240, 340]), ..Default::default() };
			let mut walk = None;
			crate::modern_help::request_row(&mut walk, &f, target, false);
			let mut walk = walk.unwrap();
			assert_eq!(kind.pulse(walk.step(cur, n, true)), key);
			assert_eq!(walk.target(), None);
			for style in [skin::Skin::V1, skin::Skin::V2] {
				let b = skin::scoped(style, || page::build(&f, &FontMeasure, 16.0 / 9.0));
				let hit = b.rows[target];
				assert!(b.gallery && hit.w > 0.0);
				assert_eq!(b.row_at(hit.cx(), hit.cy()), Some(target));
				assert_eq!(b.rows.iter().filter(|r| r.w > 0.0).count(), 2);
			}
		}
	}
}

#[test]
fn extra_ui_goodies_rejects_stale_image_and_wrong_parent() {
	let mut r = vec![0; 0x11_0000];
	let p = 0x10_0000;
	let art = p + 0x400;
	put(&mut r, p + 0xf0, art);
	put(&mut r, art + 0x10, 8);
	put(&mut r, art + 0x20, 280);
	put(&mut r, art + 0x24, 350);
	put(&mut r, art + 0x34, 0x1220);
	put(&mut r, art + 0x44, 4);
	put(&mut r, art + 0x50, 5);
	put(&mut r, art + 0x54, 18);
	assert!(picture(&r, p, 0xf0, 0x1220, 5).is_none());
	assert_eq!(picture(&r, p, 0xf0, 0x1220, 18), Some([0, 0, 280, 350]));
	put(&mut r, art + 0x10, 4);
	assert!(picture(&r, p, 0xf0, 0x1220, 18).is_none());
	put(&mut r, art + 0x10, 0);
	assert_eq!(picture(&r, p, 0xf0, 0x1220, 18), Some([0, 0, 280, 350]));
	put(&mut r, art + 0x44, 1);
	assert!(picture(&r, p, 0xf0, 0x1220, 18).is_none());
	assert!(crate::modern_help::nested_page(42, PAGE));
	assert!(!crate::modern_help::nested_page(42, 2));
	assert!(!crate::modern_help::nested_page(32, PAGE));
}

#[test]
#[ignore = "local PAL, USA and Japanese linked menu records"]
fn extra_ui_goodies_records_three_discs() {
	captures(|r, t, p| {
		let get = |r: &[u8], page| read(r, &Snap { page, page_id: rd(r, page + 0xe4), ..Default::default() }, t);
		let root = get(r, p[2]).expect("Goodies");
		assert_eq!(root.kind, Kind::Goodies);
		assert_eq!(root.rows.len(), if crate::disc_usa::jp() { 8 } else { 9 });
		let lock = t.get(r, LOCK).unwrap();
		assert!(root.rows[5..].iter().all(|s| s == &lock));
		assert!(root.descs[5..].iter().all(String::is_empty));
		for (i, kind, n) in [(3, Kind::Skills, 30), (6, Kind::Movies, 3), (7, Kind::Notice, 1), (8, Kind::Cinematics, 29)] {
			let f = get(r, p[i]).unwrap_or_else(|| panic!("missing {kind:?}"));
			assert_eq!((f.kind, f.rows.len()), (kind, n));
			assert!(f.rows.iter().all(|s| !s.is_empty()));
			if n > 1 { assert_ne!(f.rows[0], f.rows[1]); }
		}
		let w = rd(r, p[7] + 0xe8);
		let table = rd(r, w + 0x34);
		let value = table + 0xc1;
		for (i, v) in [tid(0xc76), value, tid(0xbd7), tid(0xbd8), 0].into_iter().enumerate() {
			put(r, table + i as u32 * 4, v);
		}
		r[value as usize] = 1;
		let cheats = get(r, p[7]).unwrap();
		assert_eq!(cheats.kind, Kind::Cheats);
		assert!(cheats.rows[0].ends_with(&t.get(r, 0xbd7).unwrap()));
		assert!(get(r, p[9]).is_none());
		let w = rd(r, p[9] + 0xe8);
		for (i, n) in [3, 6, 4, 7, 2, 5, 2, 3, 7, 0, 2, 6, 4, 4, 5, 5, 3, 0, 5].into_iter().enumerate() {
			let list = rd(r, w - 0x50 + i as u32 * 4);
			put(r, w + 0x34, list);
			let f = get(r, p[9]).unwrap_or_else(|| panic!("movie list {i}"));
			assert_eq!(f.rows.len(), n.max(1));
			assert_eq!(f.kind == Kind::Notice, n == 0);
		}
		for (i, kind, n, off) in [(4, Kind::Epilogue, 12, 0x54), (5, Kind::Sketchbook, 30, 0x40)] {
			let image = rd(r, p[i] + 0xf0);
			let w = rd(r, p[i] + 0xe8);
			assert!(get(r, p[i]).is_none(), "inactive image");
			put(r, image + 0x44, 2);
			put(r, image + 0x50, n - 1);
			put(r, w + off, n - 1);
			for (k, v) in [25, 30, 240, 340].into_iter().enumerate() { put(r, image + 0x18 + k as u32 * 4, v); }
			let f = get(r, p[i]).unwrap();
			assert_eq!((f.kind, f.rows.len(), f.cur), (kind, n as usize, n as usize - 1));
			put(r, image + 0x50, 0);
			assert!(get(r, p[i]).is_none(), "stale image");
		}
		put(r, p[3] + 0xe0, p[10]);
		assert!(get(r, p[3]).is_none(), "wrong parent");
	});
}
