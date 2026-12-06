//! [PC] "Modern 2.0" overlay of R&C2's achievements list (build 100, package R2b): over the kit's chamfer cards (drawn by the
//! engine page) it puts the banner, per card the grade strip, the icon, the name in gold (unlocked) or dimmed (locked), the
//! description and a progress bar for counters, and the scroll bar. Same card rects as Modern 1.0 (`with_ach`). Child of `modern_ach`.
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::col;

pub(super) fn with_ach(mut prims: Vec<Prim>, panel: &PanelBox, a: &AchBuilt) -> Vec<Prim> {
	if let (Some(words), Some(item)) = (&a.banner, panel.items.first()) {
		let r = item.rect;
		k::chamfer(&mut prims, r, k::CUT_CARD, col::CARD_TOP, col::CARD_BOTTOM, Some((k::LINE_SEL, col::GOLD)), None);
		k::text(&mut prims, r.x + PANEL_PAD, r.cy(), FontRole::SemiBold, 17.0, col::GOLD, Align::Left, r.w - 2.0 * PANEL_PAD, 0.0, words);
	}
	for c in &a.cards {
		let Some(item) = a.item_of(c.index).and_then(|i| panel.items.get(i)) else { continue };
		let r = item.rect;
		let (name, desc) = if c.unlocked { (col::GOLD, col::BODY) } else { (col::LABEL, col::LABEL.tint(0.7)) };
		let alpha = if c.unlocked { 1.0 } else { 0.4 };
		prims.push(Prim::RRect { rect: Rect::new(r.x + 10.0, r.y + 14.0, 4.0, r.h - 28.0), radius: 2.0, fill: rgba(c.grade, alpha), border: None });
		let (mut x, mut w) = (r.x + PANEL_PAD + 8.0, r.w - 2.0 * PANEL_PAD - 8.0 - STAT_W);
		let pic = crate::modern_ach_icons::id(c.index);
		if rac_engine::ui::images::has(pic) {
			let side = r.h - 24.0;
			prims.push(Prim::Image { rect: Rect::new(x, r.y + 12.0, side, side), id: pic, radius: side, tint: WHITE.tint(if c.unlocked { 1.0 } else { 0.4 }) });
			(x, w) = (x + side + 14.0, w - side - 14.0);
		}
		let top = if c.progress.is_some() { 16.0 } else { 12.0 };
		k::text(&mut prims, x, r.cy() - top, FontRole::Condensed, 22.0, name, Align::Left, w, 0.0, &c.name);
		k::text(&mut prims, x, r.cy() + 10.0, FontRole::Regular, 14.0, desc, Align::Left, w, 0.0, &c.desc);
		if let Some(f) = c.progress {
			k::bar(&mut prims, Rect::new(x, r.bottom() - 13.0, w.min(260.0), 5.0), f, false);
		}
	}
	scroll_bar2(&mut prims, panel, a);
	prims
}

fn scroll_bar2(prims: &mut Vec<Prim>, panel: &PanelBox, a: &AchBuilt) {
	if a.n <= a.page {
		return;
	}
	let skip = usize::from(a.banner.is_some());
	let (Some(top), Some(last)) = (panel.items.get(skip), panel.items.last()) else { return };
	let (x, y0) = (top.rect.right() + 6.0, top.rect.y);
	let track = last.rect.bottom() - y0;
	let thumb = (track * a.page as f32 / a.n as f32).max(24.0).min(track);
	let y = y0 + (track - thumb) * a.first as f32 / (a.n - a.page) as f32;
	prims.push(Prim::RRect { rect: Rect::new(x, y0, 4.0, track), radius: 2.0, fill: col::TRACK, border: None });
	prims.push(Prim::RRect { rect: Rect::new(x, y, 4.0, thumb), radius: 2.0, fill: col::GOLD_DIM, border: None });
}
