//! [PC] F10 split view (engine splitview.rs, Debug mode; user 2026-11-28: "make F10 split view work exactly like in rac rs 1"), R&C2's
//! side of it, as R&C1's handler/frame_split.rs. The keys, the divider, the labels, Hide HUD and the drawing of both halves are the
//! engine's (`splitview::key` via host/debug_route.rs, `Gpu::split_classic`, `Gpu::draw`); R&C2 never called `split_classic`, so F10
//! drew the divider only. The props hand-over (`Gpu::set_props` under the clip view) picks with the player's draw distance; the
//! Classic half must pick with the Classic one, so it is re-run around the Classic pass (`split_classic` calls the closure with the
//! Classic flag up, then once more for the real pick). The input is this field's props (`Stage::split`, kept only while the split
//! view is on, so a normal game pays nothing).

use super::*;

/// The Classic half of this frame (nothing when the split view is off, there is no world, or both halves would be equal: the engine
/// decides in `split_classic`). `f`: what `Stage::field` handed to `set_props` this field.
pub(super) fn run(g: &mut Gpu, f: Option<crate::props::Frame>, cam: &Camera) {
	let Some(f) = f else { return };
	g.split_classic(cam, &mut |g: &mut Gpu| redo(g, &f, cam));
}

/// One re-run of the props pick: the clip view under the running pass's draw distance, then the same call `Stage::field` made.
fn redo(g: &mut Gpu, f: &crate::props::Frame, cam: &Camera) {
	g.redo_clip_view(cam);
	g.set_props(Some(&f.props), &HashMap::new(), &f.fx_posed, &(), &[], &[], &[], &f.centres, &f.radii);
}

/// The props are kept only while the split view is on.
pub(super) fn keep(f: crate::props::Frame) -> Option<crate::props::Frame> {
	rac_engine::splitview::active().then_some(f)
}

#[cfg(test)]
mod tests {
	/// The class of the build 68 bug (F10 drew the divider only): the redraw keeps the props after the props hand-over and draws the
	/// Classic half before the real frame.
	#[test]
	fn the_redraw_draws_the_classic_half_before_the_real_frame() {
		let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/rac2/host/frame.rs")).unwrap();
		let at = |s: &str| src.find(s).unwrap_or_else(|| panic!("frame.rs lost `{s}`"));
		assert!(at("g.set_props(Some(&f.props)") < at("self.split = split::keep(f)"));
		assert!(at("draw_marked(g, cam.as_ref(), self.stage.split.take()") < at("fn draw_marked("));
		assert!(at("split::run(g, keep, c)") < at("let img = g.draw(cam"));
	}

	/// Off the split view nothing is kept (a normal game pays nothing).
	#[test]
	fn props_are_kept_only_with_the_split_view_on() {
		let f = crate::props::Frame { props: Vec::new(), fx_posed: Default::default(), centres: Vec::new(), radii: Vec::new(), late: Vec::new(), tints: Vec::new(), tint_ends: Vec::new() };
		assert_eq!(super::keep(f).is_some(), rac_engine::splitview::active());
	}
}
