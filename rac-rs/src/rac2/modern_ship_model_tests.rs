use super::*;
use crate::modern_optlist::linked::tests::{captures, put};

#[test]
fn rejects_singular_reflected_and_invalid_hull_frames() {
	let mut rows = [[1.,0.,0.], [0.,1.,0.], [0.,0.,1.]];
	assert!(valid(rows));
	for x in [0., -1., 0.9, f32::NAN, f32::INFINITY] {
		rows[0][0] = x;
		assert!(!valid(rows));
	}
	assert!(read(&[], 0x10_0000, None).is_none());
}

#[test]
#[ignore = "requires local PAL, US and JP menu record captures"]
fn all_disc_draw_handlers_are_resolved_without_regional_addresses() {
	captures(|r, t, _| {
		let page = (0x25_0000..0x31_0000).step_by(4).find(|&p| {
			rd(r, p+0xe4) == 51 && ptr(r, p+0xe0).is_some_and(|parent| rd(r, parent+0xe4) == 7) && source(r,p).is_some()
		}).expect("Ship Help draw handler");
		let draw = entry(r,page,4).unwrap();
		assert!(t.get(r,0x13db).is_some_and(|s| !s.is_empty()));
		assert!(read(r,page,None).is_none());
		put(r,draw+0x5e4,0);
		assert!(source(r,page).is_none());
	});
}

#[test]
#[ignore = "requires local PAL Ship Help capture"]
fn live_parts_turn_as_one_and_reject_incomplete_transitions() {
	let mut r = std::fs::read("./scratch_rc2_b42/b141/ship/private/ram00650.bin").unwrap();
	let page = 0x28ffa8;
	let menu = source(&r, page).unwrap();
	let first = ptr(&r,menu+0x1cc).unwrap();
	let view = read(&r,page,None).expect("live menu model");
	let model = &view.model;
	assert_eq!(model.parts.len(),10);
	assert_eq!(model.parts.iter().filter(|p| p.mirror).count(),4);
	assert_eq!(model.words,[0x8005_8286_21b1_0700]);
	let (mut ps,mut ns) = (Vec::new(),Vec::new());
	view.pose(&mut ps,&mut ns);
	assert_eq!(ps.len(),ns.len());
	assert!(ps.len() > 100 && model.mesh.faces.len() > 100);
	let p0 = ps.clone();
	for i in 0..10 {
		let a = first + i*0x100;
		for row in [0xc0,0xd0,0xe0] {
			let x = rd(&r, a+row);
			let y = rd(&r, a+row+4);
			put(&mut r, a+row, y ^ 0x8000_0000);
			put(&mut r, a+row+4, x);
		}
	}
	let turn = read(&r,page,Some(&view)).unwrap();
	assert!(Arc::ptr_eq(&turn.model,model));
	turn.pose(&mut ps,&mut ns);
	for (p,q) in p0.iter().zip(ps) { assert_eq!(q,[-p[1],p[0],p[2]]); }
	put(&mut r,first+0x200+0xd0,0);
	assert!(read(&r,page,Some(&turn)).is_none());
	put(&mut r,menu+0x1d0,u32::MAX);
	assert!(read(&r,page,None).is_none());
}
