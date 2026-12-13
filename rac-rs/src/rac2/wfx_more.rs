//! [PC] b134 W3: the rows and points of the R&C2 weapons that build 133 left on the retail look (engine looks viewer/wfx/look_unit.rs):
//! the units (wfx_units.rs: Visibomb, Decoy, Spiderbot, Miniturret, Zodiac), the Blitz Gun's volley (wfx_blitzgun.rs) and the Lava Gun's
//! extras (wfx_lavapol.rs). `rows` is joined once in wfx_rows.rs; `points` runs on the game thread once a field from wfx_meteor.rs
//! `note` (after the gun points, so every point of a field still goes out in ONE push). Point tags 0x60..0x6f (meteor 0x10..0x1f,
//! lancer 0x30..0x31, shells 0x40..0x4f, guns 0x50..0x5f; b134 W4 wfx_units2.rs 0x70..0x7f). Only RAM reads; nothing retail is hidden (every row `hide` false).
use crate::scene::Moby;
use crate::wfx_guns::Ages;
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::rows::WfxRow;
use std::sync::{Mutex, OnceLock};

/// Every W3 row (built once).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v: Vec<WfxRow> = Vec::new();
		v.extend_from_slice(crate::wfx_units::rows());
		v.extend_from_slice(crate::wfx_units2::rows()); // [b134 W4] Chopper, Synthenoid, Shield Charger, Clank Zapper, Walloper
		v.extend_from_slice(crate::wfx_blitzgun::rows());
		v.extend_from_slice(crate::wfx_lavapol::rows());
		v
	})
}

/// This file's own pool slot ages (the guns' are wfx_guns.rs's; two readers of one field agree, the copies are cheap).
static AGES: Mutex<Option<Ages>> = Mutex::new(None);

/// A swapped world (F9, death respawn, level change): the slot ages and the per-weapon counters start over.
pub fn reset() {
	*AGES.lock().unwrap_or_else(|e| e.into_inner()) = None;
	crate::wfx_blitzgun::reset();
	crate::wfx_units2::reset(); // [b134 W4]
}

/// Game thread, once a field (wfx_meteor.rs `note`, after fx_pool.rs `note` of the same field): the W3 points of this field.
pub fn points(field: u64, ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	crate::wfx_units::points(ram, mobies, out);
	crate::wfx_units2::points(field, ram, mobies, out); // [b134 W4]
	crate::wfx_lavapol::points(field, ram, mobies, out);
	let slots = crate::fx_pool::of_field(field).unwrap_or_default();
	let mut g = AGES.lock().unwrap_or_else(|e| e.into_inner());
	let ages = g.get_or_insert_with(Ages::default);
	ages.update(field, &slots);
	crate::wfx_blitzgun::points(field, ram, mobies, &slots, ages, out);
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::{find_point, Src};

	/// [b134 W3] Every W3 row is a point row in this file's tag range or a sprite row, each point tag once, nothing hidden.
	#[test]
	fn w3_rows_keep_their_tags_and_hide_nothing() {
		let r = rows();
		assert!(!r.is_empty());
		assert!(r.iter().all(|w| !w.hide));
		let mut seen = Vec::new();
		for w in r {
			if let Src::Point(t) = w.src {
				assert!((0x60..0x80).contains(&t), "tag {t:#x} outside W3's (0x60..0x6f) / W4's (0x70..0x7f) range");
				assert!(!seen.contains(&t), "tag {t:#x} twice");
				seen.push(t);
				assert_eq!(find_point(r, t).map(|i| r[i].look.name), Some(w.look.name));
			}
		}
	}

	/// [b134 W3] No moby table, no pool: no points (and no panic).
	#[test]
	fn nothing_to_read_no_points() {
		let mut out = Vec::new();
		points(1, &[0u8; 0x100], &[], &mut out);
		assert!(out.is_empty());
	}
}
