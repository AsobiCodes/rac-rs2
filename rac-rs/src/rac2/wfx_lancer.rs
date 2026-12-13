//! [PC] b126 L2: the Lancer / Heavy Lancer weapon-effect rows (engine wfx kit, look `wfx::look_bolt`) and the bolts' point feed.
//! Facts [C unless marked]: Lancer bolt = moby class 0xbfe (scene.rs `retail_unseen`: retail draws it with alpha 0), Heavy Lancer bolt =
//! class 0xc89 (b59\handoff_R.md hl_b58; zero basis rows, so neither is in `Scene::mobies`: `points` walks the moby table's spawned
//! records itself); the visible yellow streak is drawn by the weapon code (no pool slot, cannot be hidden: the new streak draws over
//! it); hit flash = type 44 tex 0x32 yellow 0x80 0x70 0x20 (fx_rows.rs `wanted_slot`); wall hit = type 85 tex 0x30 rgb/32 4 1 1, life
//! 23..29, seen only in the Lancer run (wfx\INVENTORY_RC2.md, valid run in slot 29). NOT rows [C b126 B1a census of 25 weapon runs]:
//! type 89 tex 0x41 (14 scene glows cycling 7 0 0 -> 7 7 0 plus the held weapon's own glow, in every run: no per-shot muzzle flash; the
//! bolt's birth flash stands in for it), type 85 tex 0x32 rgb 4 1 1 (the Blitz Gun's and the Minirocket's explosion flash too). The
//! Heavy Lancer's own hit is not measured yet (build 127 inventory): it gets the bolt only.

use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_bolt::{self, BoltTint};
use rac_engine::viewer::wfx::rows::{Hue, Src, WfxRow};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const LANCER_BOLT: u16 = 0xbfe;
pub const HEAVY_BOLT: u16 = 0xc89;
/// Point tags of the two bolts (`Src::Point`).
pub const TAG_LANCER: u8 = 0x30;
pub const TAG_HEAVY: u8 = 0x31;

const LANCER: BoltTint = BoltTint { core: [1.0, 0.95, 0.7], glow: [1.0, 0.78, 0.2], spark: [1.0, 0.7, 0.25] };
/// [I] The Heavy Lancer's impact adds orange type 2 and grey type 85: a warmer glow.
const HEAVY: BoltTint = BoltTint { core: [1.0, 0.9, 0.6], glow: [1.0, 0.6, 0.12], spark: [1.0, 0.55, 0.15] };

/// The rows (built once; every look number is a `RAC_TUNE` knob `lancer_*` / `hlancer_*`).
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		vec![
			WfxRow { src: Src::Point(TAG_LANCER), look: look_bolt::bolt("lancer", "lancer bolt", LANCER), hide: false },
			WfxRow { src: Src::Point(TAG_HEAVY), look: look_bolt::bolt("hlancer", "heavy lancer bolt", HEAVY), hide: false },
			// The hit flash (type 44 tex 0x32) reaches the kit as `fx_rows::LANCER_HIT` (as type 44 the fire's Flame row would take it).
			WfxRow { src: Src::Sprite { ty: crate::fx_rows::LANCER_HIT, tex: Some(0x32), hue: Hue::Box { lo: [0.7, 0.6, 0.0], hi: [1.3, 1.2, 0.5] } }, look: look_bolt::impact("lancer", "lancer hit", LANCER), hide: false },
			// The wall hit (type 85 tex 0x30, the Lancer's own [C b126 B1a]); fx_rows.rs hands type 85 only while the weapon effects are on.
			WfxRow { src: Src::Sprite { ty: 85, tex: Some(0x30), hue: Hue::Any }, look: look_bolt::impact("lancer", "lancer wall hit", LANCER), hide: false },
		]
	})
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	ram.get(a as usize..a as usize + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn rdv(ram: &[u8], a: u32) -> Option<[f32; 3]> {
	Some([f32::from_bits(rd32(ram, a)?), f32::from_bits(rd32(ram, a + 4)?), f32::from_bits(rd32(ram, a + 8)?)])
}

/// The tail of a bolt at `head` that was first seen at `birth`: `len` m back along its flight (not behind where it was born); None
/// while it has not moved.
pub fn tail(birth: [f32; 3], head: [f32; 3], len: f32) -> Option<[f32; 3]> {
	let d: [f32; 3] = std::array::from_fn(|k| head[k] - birth[k]);
	let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
	(l > 0.05).then(|| {
		let s = len.min(l) / l;
		std::array::from_fn(|k| head[k] - d[k] * s)
	})
}

/// Where each live bolt record was first seen (record address -> place).
static BIRTH: Mutex<Option<HashMap<u32, [f32; 3]>>> = Mutex::new(None);

/// Game thread, once a field: the live bolts of the moby table's spawned records (start, end, spawned end = `omni_dyn::pool_cells`)
/// appended to `out`. The caller pushes all packs' points of the field in ONE `wfx::feed::push` (a second push replaces the first).
pub fn points(ram: &[u8], out: &mut Vec<WfxPoint>) {
	let mut g = BIRTH.lock().unwrap_or_else(|e| e.into_inner());
	let birth = g.get_or_insert_with(HashMap::new);
	let walk = crate::omni_dyn::pool_cells(ram).and_then(|c| Some((rd32(ram, c + 4)? & 0x01ff_ffff, rd32(ram, c + 8)? & 0x01ff_ffff)));
	let Some((own_end, end)) = walk.filter(|(a, e)| e >= a && e - a <= 0x20_0000) else {
		birth.clear();
		return;
	};
	let lens = [rac_engine::devtune::f32("lancer_len", 2.6), rac_engine::devtune::f32("hlancer_len", 3.2)];
	let mut live = Vec::new();
	let mut a = own_end;
	while a < end {
		let slot = ram.get(a as usize + 0x20).copied().unwrap_or(0xff);
		if slot == 0xff {
			break;
		}
		let class = ram.get(a as usize + 0xaa..a as usize + 0xac).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
		if slot < 0xfd && (class == LANCER_BOLT || class == HEAVY_BOLT) {
			if let Some(pos) = rdv(ram, a + 0x10).filter(|p| p.iter().all(|x| x.is_finite() && x.abs() < 1.0e6)) {
				let heavy = class == HEAVY_BOLT;
				let b = *birth.entry(a).or_insert(pos);
				live.push(a);
				out.push(WfxPoint { tag: if heavy { TAG_HEAVY } else { TAG_LANCER }, id: a, pos, to: tail(b, pos, lens[heavy as usize]), rgb: None, normal: None });
			}
		}
		a += crate::addrs::MOBY_SIZE;
	}
	birth.retain(|k, _| live.contains(k));
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tail_grows_from_the_birth_place_up_to_the_length() {
		assert_eq!(tail([0.0; 3], [0.01, 0.0, 0.0], 2.0), None);
		assert_eq!(tail([0.0; 3], [1.0, 0.0, 0.0], 2.0), Some([0.0, 0.0, 0.0]));
		assert_eq!(tail([0.0; 3], [5.0, 0.0, 0.0], 2.0), Some([3.0, 0.0, 0.0]));
	}

	#[test]
	fn rows_name_both_bolts_and_keep_the_shared_sprites_out() {
		let r = rows();
		assert!(rac_engine::viewer::wfx::rows::find_point(r, TAG_LANCER).is_some() && rac_engine::viewer::wfx::rows::find_point(r, TAG_HEAVY).is_some());
		let find = |ty, tex, rgb| rac_engine::viewer::wfx::rows::find_sprite(r, ty, Some(tex), rgb);
		assert!(find(crate::fx_rows::LANCER_HIT, 0x32, [1.0, 0.875, 0.25]).is_some(), "hit flash 0x80 0x70 0x20");
		assert!(find(44, 0x32, [1.0, 0.875, 0.25]).is_none(), "as type 44 it would be the fire's");
		assert!(find(85, 0x30, [1.0, 0.25, 0.25]).is_some(), "wall hit 4 1 1");
		assert!(find(89, 0x41, [1.75, 1.40, 0.0]).is_none() && find(89, 0x41, [1.75, 0.5, 0.0]).is_none(), "type 89 = the scene glows + held glow of every weapon");
		assert!(find(85, 0x32, [1.0, 0.25, 0.25]).is_none(), "the Blitz / Minirocket explosion flash");
		assert!(r.iter().all(|w| !w.hide), "nothing retail is taken out for the Lancer");
	}
}
