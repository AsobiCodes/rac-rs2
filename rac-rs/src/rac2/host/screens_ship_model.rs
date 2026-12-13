//! Upload a Ship Help mesh once per equipment set. Only the vertices move
//! with the real menu pose. The scene owns the GPU buffers through unload.
use crate::modern_help::ship_model::{Model, View, TEX};
use rac_engine::viewer::Gpu;
use rac_formats::level::Texture;
use std::cell::RefCell;
use std::sync::{Arc, Weak};

#[derive(Default)]
struct Upload {
	model: Weak<Model>,
	versions: Vec<Option<u32>>,
	positions: Vec<[f32; 3]>,
	normals: Vec<[f32; 3]>,
}

thread_local! {
	static CACHE: RefCell<Upload> = RefCell::new(Upload::default());
}

pub(super) fn prepare(g: &mut Gpu, view: &View) -> Option<u32> {
	CACHE.with(|cache| cache.borrow_mut().prepare(g, view))
}

impl Upload {
	fn prepare(&mut self, g: &mut Gpu, view: &View) -> Option<u32> {
		let model = &view.model;
		let textures: Vec<_> = model.words.iter().map(|&word| {
			let have = crate::gsfull::texreq::get_versioned(word);
			if have.is_none() { crate::gsfull::texreq::want(word); }
			have
		}).collect();
		let versions: Vec<_> = textures.iter().map(|v| v.as_ref().map(|p| p.1)).collect();
		let replace = !self.model.ptr_eq(&Arc::downgrade(model)) || self.versions != versions;
		let key = g.ensure_posed_preview(0xd54, replace, || {
			// While the GS is loading the atlas, use neutral lit surfaces.
			// Never retain a previous level's texels or read the framebuffer.
			let slots = textures.into_iter().enumerate().map(|(i, texture)| {
				let tex = match texture {
					Some((tex, _)) => Texture { w: tex.w, h: tex.h, rgba: tex.rgba.clone() },
					None => Texture { w: 1, h: 1, rgba: vec![[160, 170, 180, 255]] },
				};
				(TEX + i as u32, tex)
			}).collect();
			Some((model.mesh.clone(), slots))
		})?;
		self.model = Arc::downgrade(model);
		self.versions = versions;
		view.pose(&mut self.positions, &mut self.normals);
		g.set_preview_pose(key, &self.positions, &self.normals);
		Some(key)
	}
}
