//! Ship Help draws a list of menu mobies. Share one immutable mesh between
//! fields while reading the rotation that retail applied with the right stick.
//! The reader runs only after guide() validated the active Help child.
use super::{addr, entry, ptr, rd};
use rac_formats::mesh::Mesh;
use rac_formats::mobies::{GADGET_TEXTURE_BASE, KEY_MASK};
use std::sync::Arc;

const HULL: u32 = 0xd54;
const MAX_PARTS: usize = 24;
const MAX_WORDS: usize = 16;
// Separate from the pack's per-level GS words at 0x20_0000..=0x20_ffff.
pub(crate) const TEX: u32 = 0x2f_0000;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
	header: u32,
	class: u32,
	scale: u32,
	mirror: bool,
}

pub(crate) struct Model {
	parts: Vec<Part>,
	pub(crate) mesh: Mesh,
	pub(crate) words: Vec<u64>,
}

#[derive(Clone)]
pub(crate) struct View {
	pub(crate) model: Arc<Model>,
	basis: [[u32; 3]; 3],
}

impl std::fmt::Debug for View {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Ship").field("parts", &self.model.parts).field("basis", &self.basis).finish()
	}
}

impl PartialEq for View {
	fn eq(&self, other: &Self) -> bool {
		Arc::ptr_eq(&self.model, &other.model) && self.basis == other.basis
	}
}
impl Eq for View {}

/// The draw handler sets s0 from the current overlay, loads a1=count,
/// then calls the menu renderer with a0=array in the delay slot.
fn source(r: &[u8], page: u32) -> Option<u32> {
	let draw = entry(r, page, 4)?;
	if rd(r, draw + 0x5e0) != 0x8e05_01d0 || rd(r, draw + 0x5e4) >> 26 != 3 || rd(r, draw + 0x5e8) != 0x8e04_01cc {
		return None;
	}
	addr(r, draw + 0x5b0, 0x3c10, 0x2610, 0x1c)
}

fn rows(r: &[u8], a: u32) -> [[f32; 3]; 3] {
	[0xc0, 0xd0, 0xe0].map(|off| [0, 4, 8].map(|k| f32::from_bits(rd(r, a + off + k))))
}

fn valid(rows: [[f32; 3]; 3]) -> bool {
	let [a, b, c] = rows;
	let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
	(det - 1.0).abs() < 0.01 && rows.iter().all(|v| (v.iter().map(|x| x*x).sum::<f32>() - 1.0).abs() < 0.01)
}

pub(crate) fn read(r: &[u8], page: u32, previous: Option<&View>) -> Option<View> {
	let menu = source(r, page)?;
	let first = ptr(r, menu + 0x1cc)? & 0x1ff_ffff;
	let n = rd(r, menu + 0x1d0) as usize;
	if !(1..=MAX_PARTS).contains(&n) || first as usize + n * 0x100 > r.len() || rd(r, first + 0xa8) >> 16 != HULL { return None }
	let basis = rows(r, first);
	if !valid(basis) { return None }
	let mut parts = Vec::with_capacity(n);
	for i in 0..n as u32 {
		let a = first + i * 0x100;
		let header = ptr(r, a + 0x24)? & 0x1ff_ffff;
		let class = rd(r, a + 0xa8) >> 16;
		let scale = rd(r, a + 0x2c);
		let mirror = rd(r, a + 0x34) & 0x8000 != 0;
		// In the four mirrored pairs the retail basis already negates Y.
		// Bake this once with the face winding, then rotate the whole ship.
		let mut rot = rows(r, a);
		if mirror { rot[1] = rot[1].map(|v| -v); }
		if rot != basis || class == 0 || !matches!(f32::from_bits(scale), s if s.is_finite() && s > 0.0)
			|| [0x10,0x14,0x18].into_iter().any(|k| rd(r, a+k) != rd(r, first+k)) { return None }
		parts.push(Part { header, class, scale, mirror });
	}
	let model = match previous.filter(|v| v.model.parts == parts) {
		Some(view) => view.model.clone(),
		None => Arc::new(decode(r, parts)?),
	};
	Some(View { model, basis: basis.map(|row| row.map(f32::to_bits)) })
}

/// The RAM decoder already applies the class scale. Keep attachment offsets
/// in hull space, including the opposite wing's normals and triangle winding.
fn decode(r: &[u8], parts: Vec<Part>) -> Option<Model> {
	let mut mesh = Mesh::new("Ship Help".into());
	let mut words = Vec::new();
	let mut decoded = std::collections::HashMap::new();
	for part in &parts {
		let hdr = part.header as usize;
		let slice = r.get(..r.len().min(hdr + 0x4_0000))?;
		let (class, textures) = decoded.entry((hdr, part.class)).or_insert_with(|| {
			rac_formats::rc2::mobies::moby_class_ram(slice, hdr, part.class).ok()
		}).as_ref()?;
		let scale = f32::from_bits(part.scale) / class.scale;
		let src = &class.mesh;
		let count = src.positions.len();
		if count == 0 || count != src.normals.len() || count != src.uvs.len() || !scale.is_finite() { return None }
		let base = mesh.positions.len() as u32;
		let reflect = |[x, y, z]: [f32; 3]| [x, if part.mirror { -y } else { y }, z];
		mesh.positions.extend(src.positions.iter().map(|&v| reflect(v).map(|p| p * scale)));
		mesh.normals.extend(src.normals.iter().copied().map(reflect));
		mesh.uvs.extend_from_slice(&src.uvs);
		for &(key, mut face) in &src.faces {
			let slot = (key & 0xffff).checked_sub(GADGET_TEXTURE_BASE)? as usize;
			let word = *textures.get(slot)?;
			if word == 0 || face.iter().any(|&v| v as usize >= count) { return None }
			let i = match words.iter().position(|&w| w == word) {
				Some(i) => i,
				None if words.len() < MAX_WORDS => { words.push(word); words.len() - 1 }
				None => return None,
			};
			if part.mirror { face.swap(1, 2); }
			mesh.faces.push(((key & !KEY_MASK) | (TEX + i as u32), face.map(|idx| base + idx)));
		}
	}
	if mesh.faces.is_empty() || mesh.positions.iter().chain(&mesh.normals).flatten().any(|v| !v.is_finite()) { return None }
	// Fit once, independent of rotation. The viewport replaces the original
	// off-centre menu camera projection while preserving its +X/+Z axes.
	let centre = [0, 1, 2].map(|k| {
		let lo = mesh.positions.iter().map(|p| p[k]).fold(f32::INFINITY, f32::min);
		let hi = mesh.positions.iter().map(|p| p[k]).fold(f32::NEG_INFINITY, f32::max);
		(lo + hi) * 0.5
	});
	for p in &mut mesh.positions { *p = [0,1,2].map(|k| p[k] - centre[k]); }
	Some(Model { parts, mesh, words })
}

impl View {
	pub(crate) fn pose(&self, positions: &mut Vec<[f32; 3]>, normals: &mut Vec<[f32; 3]>) {
		let [a,b,c] = self.basis.map(|row| row.map(f32::from_bits));
		let rotate = |&[x,y,z]: &[f32; 3]| [0,1,2].map(|k| x*a[k] + y*b[k] + z*c[k]);
		positions.clear();
		positions.extend(self.model.mesh.positions.iter().map(rotate));
		normals.clear();
		normals.extend(self.model.mesh.normals.iter().map(rotate));
	}
}

#[cfg(test)]
#[path = "modern_ship_model_tests.rs"]
mod tests;
