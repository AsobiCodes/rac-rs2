//! Flight challenges run over a live view of the ship. Keep it visible
//! around the card and retain retail's previous/select/exit/next order.
use super::*;
use crate::modern_help::challenge;
use rac_engine::ui::kit::{skin2 as k, text::wrap};
use k::col;

pub(crate) struct Built {
	pub key: (u32, u32),
	pub buttons: [Option<Rect>; 4],
}

impl Built {
	pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
		self.buttons.iter().position(|r| r.is_some_and(|r| r.contains(x, y)))
	}
}

pub(crate) fn build(f: &challenge::Facts, m: &dyn TextMeasure) -> (Built, Vec<Prim>) {
	let mut out = Vec::new();
	let v2 = rac_engine::ui::skin::v2();
	let panel = Rect::new(260.0, 136.0, 760.0, 406.0);
	let body = panel.inset(34.0);
	let ink = if v2 { col::GOLD } else { ACCENT };
	let dim = if v2 { col::BODY } else { TEXT_BODY };
	if v2 {
		k::side_panel(&mut out, panel);
		k::section_m(&mut out, m, body.x, body.y + 4.0, body.w, &f.header, "");
	} else {
		fill(&mut out, panel, 18.0, PANEL, Some((1.0, HAIRLINE)));
		text(&mut out, body.cx(), body.y + 4.0, FontRole::Medium, 20.0, ink, Align::Center, body.w, &f.header);
	}
	let mut y = body.y + 57.0;
	for line in wrap(m, FontRole::Condensed, 31.0, &f.name, body.w).iter().take(2) {
		text(&mut out, body.cx(), y, FontRole::Condensed, 31.0, WHITE, Align::Center, body.w, line);
		y += 36.0;
	}
	if v2 { k::fade_line(&mut out, body.x, body.right(), y - 10.0); }
	y += 19.0;
	let bottom = body.bottom() - if f.reward.is_empty() { 12.0 } else { 60.0 };
	for px in [21.0, 19.0, 17.0, 15.0] {
		let lines = wrap(m, FontRole::Regular, px, &f.desc, body.w);
		if px > 15.0 && y + lines.len().saturating_sub(1) as f32 * (px + 6.0) > bottom { continue }
		for line in lines {
			if y > bottom { break }
			text(&mut out, body.x, y, FontRole::Regular, px, dim, Align::Left, body.w, &line);
			y += px + 6.0;
		}
		break;
	}
	if !f.reward.is_empty() {
		text(&mut out, body.cx(), body.bottom() - 3.0, FontRole::Medium, 24.0, ink, Align::Center, body.w, &f.reward);
	}
	let buttons = std::array::from_fn(|i| {
		if i == 1 && f.locked { return None }
		let r = Rect::new(panel.x + i as f32 * 192.0, panel.bottom() + 16.0, 184.0, 50.0);
		let colour = if v2 {
			k::row_box(&mut out, r, k::CUT_ROW, i == 1, false);
			k::row_colours(i == 1, false).0
		} else {
			fill(&mut out, r, 12.0, PANEL, Some((1.0, if i == 1 { ACCENT } else { HAIRLINE })));
			WHITE
		};
		text(&mut out, r.cx(), r.cy(), FontRole::Medium, 18.0, colour, Align::Center, r.w - 20.0, &f.labels[i]);
		Some(r)
	});
	(Built { key: f.key, buttons }, out)
}
