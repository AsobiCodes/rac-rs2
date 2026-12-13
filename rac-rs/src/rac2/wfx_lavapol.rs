//! [PC] b134 W3: Lava Gun polish on top of build 126's stream look (wfx_meteor.rs `T_STREAM` / `T_STREAM_END`, engine look_meteor.rs):
//! a scrolling molten ribbon over the stream, embers dripping off it and splashes at its end (engine looks viewer/wfx/look_unit.rs
//! `flow` / `drip` / `splash`). Source: the same streams (ground_src.rs `lava_streams`: held class 0x5c9, the stream end in its record
//! [C]). Drops and splashes are one-field points with new ids (each makes its Birth parts once). Nothing retail is hidden.
use crate::scene::Moby;
use crate::wfx_guns::{hash01, knob};
use rac_engine::viewer::wfx::feed::WfxPoint;
use rac_engine::viewer::wfx::look_energy::EnergyTint;
use rac_engine::viewer::wfx::look_unit;
use rac_engine::viewer::wfx::rows::{Src, WfxRow};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

pub const T_FLOW: u8 = 0x68;
pub const T_DRIP: u8 = 0x69;
pub const T_SPLASH: u8 = 0x6a;

const LAVA: EnergyTint = EnergyTint { core: [1.0, 0.8, 0.45], glow: [1.0, 0.38, 0.06], spark: [1.0, 0.6, 0.2] };

pub fn rows() -> &'static [WfxRow] {
	static ROWS: OnceLock<Vec<WfxRow>> = OnceLock::new();
	ROWS.get_or_init(|| {
		if knob("lavapol_on", 1.0) == 0.0 || knob("wfx_lava_on", 1.0) == 0.0 {
			return Vec::new();
		}
		vec![
			WfxRow { src: Src::Point(T_FLOW), look: look_unit::flow("lavapol", "lava gun flow", LAVA), hide: false },
			WfxRow { src: Src::Point(T_DRIP), look: look_unit::drip("lavapol_drip", "lava gun drip", LAVA), hide: false },
			WfxRow { src: Src::Point(T_SPLASH), look: look_unit::splash("lavapol_splash", "lava gun splash", LAVA), hide: false },
		]
	})
}

static IDS: AtomicU32 = AtomicU32::new(0);

/// The places of `n` drops along the stream `gun` -> `end` in field `field` (between 20 % and 95 % of its length).
pub fn drops(gun: [f32; 3], end: [f32; 3], field: u64, n: u32) -> Vec<[f32; 3]> {
	(0..n)
		.map(|i| {
			let t = 0.2 + 0.75 * hash01(field as u32 ^ 0x1a7a, i);
			std::array::from_fn(|k| gun[k] + (end[k] - gun[k]) * t)
		})
		.collect()
}

/// Game thread, once a field: the ribbon of each stream, this field's drops, a splash every `lavapol_every` fields.
pub fn points(field: u64, ram: &[u8], mobies: &[Moby], out: &mut Vec<WfxPoint>) {
	if rows().is_empty() {
		return;
	}
	let streams = crate::ground_src::lava_streams(ram, mobies.iter().map(|m| (m.addr, crate::wfx_guns::class_of(ram, m.addr), m.pos)));
	let n = knob("lavapol_drops", 1.0).clamp(0.0, 4.0) as u32;
	let every = knob("lavapol_every", 3.0).clamp(1.0, 30.0) as u64;
	for (i, (gun, end)) in streams.into_iter().enumerate() {
		out.push(WfxPoint { tag: T_FLOW, id: i as u32, pos: gun, to: Some(end), rgb: None, normal: None });
		for p in drops(gun, end, field.wrapping_add(i as u64 * 7), n) {
			out.push(WfxPoint { tag: T_DRIP, id: IDS.fetch_add(1, Ordering::Relaxed), pos: p, to: None, rgb: None, normal: None });
		}
		if field % every == 0 {
			out.push(WfxPoint { tag: T_SPLASH, id: IDS.fetch_add(1, Ordering::Relaxed), pos: end, to: None, rgb: None, normal: None });
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::viewer::wfx::rows::find_point;

	/// [b134 W3] Drops lie on the stream between 20 % and 95 % of its length and move from field to field.
	#[test]
	fn lava_drops_lie_on_the_stream() {
		let d = drops([0.0; 3], [10.0, 0.0, 0.0], 5, 4);
		assert_eq!(d.len(), 4);
		assert!(d.iter().all(|p| (2.0..=9.5).contains(&p[0]) && p[1] == 0.0 && p[2] == 0.0));
		assert_ne!(drops([0.0; 3], [10.0, 0.0, 0.0], 6, 1)[0], d[0]);
		let r = rows();
		assert!([T_FLOW, T_DRIP, T_SPLASH].iter().all(|t| find_point(r, *t).is_some()));
		let mut out = Vec::new();
		points(3, &[0u8; 0x100], &[], &mut out);
		assert!(out.is_empty(), "no stream: nothing");
	}
}
