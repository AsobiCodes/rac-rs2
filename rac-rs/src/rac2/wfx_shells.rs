//! [PC] [b133 WA] R&C2's explosives for the weapon-effect kit (engine viewer/wfx, looks in viewer/wfx/look_blast.rs): one point per
//! live shot record (bomb, rocket, missile, mine) and one one-field point per bounce, joined with every explosive's rows
//! (`wfx_<weapon>.rs`). The walk goes over the moby table's spawned records itself (as wfx_lancer.rs), so a shot the game did not draw
//! last frame (out of view, faded) does not "die" early: a point's Death = the record going = the blast [C fx_shots.rs: the shot's
//! record goes the field its blast's pool sprites appear]. Nothing retail is taken out (every row `hide` false); the fire burst of
//! fx_shots.rs zones and the rocket lights stay (no kit fireball / rocket light where those exist: look_blast.rs).
//! Point tags 0x40..0x4f (wfx_meteor 0x10..0x1f, wfx_lancer 0x30..0x31).
//! [b134 SC] One row does hide: the retail blast smoke the kit's own cloud doubles (wfx_hide.rs, type `hide::TY_BLAST_SMOKE`, given
//! by host/ov_fire.rs `step` only to smoke born near a blast this walk saw: an explosive's record that went, `hide::blast`).
#[path = "wfx_hide.rs"]
pub mod hide;

use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::rows::{Hue, Look, Src, WfxRow};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// A bounce's point tag (wfx_bouncer.rs row).
pub const T_BOUNCE: u8 = 0x48;

/// (moby class, point tag) of every explosive shot (`wfx_<weapon>.rs` `SHOTS`).
fn shots() -> impl Iterator<Item = (u16, u8)> {
	[crate::wfx_gbomb::SHOTS, crate::wfx_rocket::SHOTS, crate::wfx_seeker::SHOTS, crate::wfx_hover::SHOTS, crate::wfx_bglove::SHOTS, crate::wfx_bouncer::SHOTS, crate::wfx_ryno::SHOTS]
		.into_iter()
		.flatten()
		.copied()
}

/// Every explosive's rows (wfx_rows.rs joins them with the others').
pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		let mut v = Vec::new();
		for r in [crate::wfx_gbomb::rows(), crate::wfx_rocket::rows(), crate::wfx_seeker::rows(), crate::wfx_hover::rows(), crate::wfx_bglove::rows(), crate::wfx_bouncer::rows(), crate::wfx_ryno::rows()] {
			v.extend_from_slice(r);
		}
		// [b134 SC] The retail blast smoke handed as `hide::TY_BLAST_SMOKE` (wfx_hide.rs): taken out, nothing drawn in its place (the
		// blast's own look draws the cloud).
		static HIDDEN: Look = Look { name: "blast smoke (hidden)", parts: &[] };
		v.push(WfxRow { src: Src::Sprite { ty: hide::TY_BLAST_SMOKE, tex: None, hue: Hue::Any }, look: &HIDDEN, hide: true });
		v
	})
}

fn rd32(ram: &[u8], a: u32) -> Option<u32> {
	ram.get(a as usize..a as usize + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn rdv(ram: &[u8], a: u32) -> Option<[f32; 3]> {
	Some([f32::from_bits(rd32(ram, a)?), f32::from_bits(rd32(ram, a + 4)?), f32::from_bits(rd32(ram, a + 8)?)])
}

/// What the walk keeps of a bouncing shot: last height, last height step (m per field).
#[derive(Clone, Copy, Default)]
struct Fall {
	z: f32,
	dz: f32,
}

#[derive(Default)]
struct State {
	falls: HashMap<u32, Fall>,
	bounces: u32,
	/// [b134 SC] The explosives live at the last walk: record -> (class, place).
	last: HashMap<u32, (u16, [f32; 3])>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// A bounce: the shot fell at least `DROP` m in the last field and rises or rests now.
const DROP: f32 = 0.03;

/// Is (`was`, `dz`) a bounce, and the new state.
fn bounced(was: Option<Fall>, z: f32) -> (bool, Fall) {
	match was {
		Some(f) => {
			let dz = z - f.z;
			(f.dz < -DROP && dz >= 0.0, Fall { z, dz })
		}
		None => (false, Fall { z, dz: 0.0 }),
	}
}

/// Game thread, once a field (wfx_meteor.rs `gather`): the explosives' points of the moby table's spawned records.
pub fn points(ram: &[u8], out: &mut Vec<WfxPoint>) {
	let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
	let st = g.get_or_insert_with(State::default);
	let walk = crate::omni_dyn::pool_cells(ram).and_then(|c| Some((rd32(ram, c + 4)? & 0x01ff_ffff, rd32(ram, c + 8)? & 0x01ff_ffff)));
	let Some((own_end, end)) = walk.filter(|(a, e)| e >= a && e - a <= 0x20_0000) else {
		st.falls.clear();
		st.last.clear();
		return;
	};
	let table: Vec<(u16, u8)> = shots().collect();
	let mut live = Vec::new();
	let mut now: HashMap<u32, (u16, [f32; 3])> = HashMap::new();
	let mut a = own_end;
	while a < end {
		let slot = ram.get(a as usize + 0x20).copied().unwrap_or(0xff);
		if slot == 0xff {
			break;
		}
		let class = ram.get(a as usize + 0xaa..a as usize + 0xac).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
		if let Some(&(_, tag)) = table.iter().find(|s| s.0 == class).filter(|_| slot < 0xfd) {
			if let Some(pos) = rdv(ram, a + 0x10).filter(|p| p.iter().all(|x| x.is_finite() && x.abs() < 1.0e6)) {
				out.push(WfxPoint { tag, id: a, pos, to: None, rgb: None, normal: None });
				now.insert(a, (class, pos));
				if crate::wfx_bouncer::bounces(class) {
					live.push(a);
					let (b, f) = bounced(st.falls.get(&a).copied(), pos[2]);
					st.falls.insert(a, f);
					if b {
						st.bounces = st.bounces.wrapping_add(1);
						out.push(WfxPoint { tag: T_BOUNCE, id: st.bounces, pos, to: None, rgb: None, normal: None });
					}
				}
			}
		}
		a += crate::addrs::MOBY_SIZE;
	}
	st.falls.retain(|k, _| live.contains(k));
	gone(&st.last, &now, hide::blast);
	st.last = now;
}

/// [b134 SC] Every explosive of `last` not live `now` (its record went, or holds another class now): its blast at its last place.
fn gone(last: &HashMap<u32, (u16, [f32; 3])>, now: &HashMap<u32, (u16, [f32; 3])>, mut blast: impl FnMut(u16, [f32; 3])) {
	for (a, &(class, pos)) in last {
		if now.get(a).is_none_or(|n| n.0 != class) {
			blast(class, pos);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::find_point;

	/// [b133 WA] Every explosive class has one tag, every tag a row, and nothing retail is taken out.
	#[test]
	fn every_shot_class_has_a_tag_and_a_row() {
		let all: Vec<(u16, u8)> = shots().collect();
		for (i, (c, t)) in all.iter().enumerate() {
			assert!(all[i + 1..].iter().all(|o| o.0 != *c), "class {c:#x} twice");
			assert!((0x40..0x50).contains(t), "tag {t:#x} in WA's range");
			assert!(find_point(rows(), *t).is_some(), "row for tag {t:#x}");
		}
		assert!(find_point(rows(), T_BOUNCE).is_some());
		// [b134 SC] Every point row draws over retail; exactly one row hides: the blast smoke (wfx_hide.rs).
		assert!(rows().iter().filter(|r| matches!(r.src, Src::Point(_))).all(|r| !r.hide));
		let hid: Vec<_> = rows().iter().filter(|r| r.hide).collect();
		assert_eq!(hid.len(), 1);
		assert!(matches!(hid[0].src, Src::Sprite { ty: hide::TY_BLAST_SMOKE, tex: None, hue: Hue::Any }) && hid[0].look.parts.is_empty());
		for c in [0xce4u16, 0xc07, 0x5da, 0xd01, 0x5d8, 0x79, 0xe64, 0xed7] {
			assert!(all.iter().any(|s| s.0 == c), "class {c:#x} [C fx_shots.rs / INVENTORY_RC2.md]");
		}
	}

	/// [b133 WA] A bounce = falling by more than DROP last field, rising or resting now; rolling or resting is none.
	#[test]
	fn bounce_needs_a_fall_then_a_rise() {
		let (b, f) = bounced(None, 5.0);
		assert!(!b);
		let (b, f) = bounced(Some(f), 4.5);
		assert!(!b && f.dz < 0.0);
		let (b, f) = bounced(Some(f), 4.6);
		assert!(b, "fell 0.5, now rises");
		let (b, f) = bounced(Some(f), 4.6);
		assert!(!b);
		let (b, _) = bounced(Some(Fall { z: f.z, dz: -0.01 }), 4.6);
		assert!(!b, "a tiny settle is no bounce");
	}

	/// [b134 SC] A record that went, or that holds another class now, is a blast at its last place; one still there is none.
	#[test]
	fn a_record_going_is_a_blast() {
		let last: HashMap<u32, (u16, [f32; 3])> = [(1, (0xce4, [1.0, 2.0, 3.0])), (2, (0xc07, [4.0; 3])), (3, (0x5da, [5.0; 3]))].into_iter().collect();
		let now: HashMap<u32, (u16, [f32; 3])> = [(2, (0xc07, [4.5; 3])), (3, (0xd01, [5.0; 3]))].into_iter().collect();
		let mut got = Vec::new();
		gone(&last, &now, |c, p| got.push((c, p)));
		got.sort_by_key(|g| g.0);
		assert_eq!(got, vec![(0x5da, [5.0; 3]), (0xce4, [1.0, 2.0, 3.0])]);
	}

	/// [b133 WA] The walk reads spawned records by class and stops at the free slot; a moby table that is not there gives nothing.
	#[test]
	fn no_table_no_points() {
		let mut out = Vec::new();
		points(&[0u8; 0x100], &mut out);
		assert!(out.is_empty());
	}
}

/// [b135 W2] The kit is not fed (Original / Lighting Classic): forget the last walk, so a later switch to Enhanced does not report every
/// explosive that went meanwhile as a blast (wfx_meteor.rs `note`).
pub fn forget() {
	if let Some(st) = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
		st.last.clear();
	}
}
