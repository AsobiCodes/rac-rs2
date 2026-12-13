//! [PC] "Modern 2.0" skin of R&C2's Weapons and Gadgets pages (build 100, package R2a): the same `Built` contract as
//! `modern_grid_page::build_look` (Modern 1.0 untouched; `build_look` branches once on `skin::v2()`), drawn with the Arsenal
//! Mastery 2016 kit: a section line (label + owned count) over honeycomb hex plates (or chamfered cards with the launcher key
//! `menugrid=cards`), the gold cursor ring on the selection, and the 9-slice side panel with the art box (the retail 3D preview
//! shows through a hole in it), the name in gold, the ammo bar, the weapon's XP bar, the mod badge / rows and the Equip button.
//! Child module of `modern_grid_page` (`pub(crate)`: the Items page's 2.0 skin shares its helpers).
use super::*;
use rac_engine::ui::kit::skin2 as k;
use rac_engine::ui::kit::skin2::{col, grid};
use rac_engine::ui::skin;

#[path = "modern2_lead.rs"]
pub(crate) mod lead;

const SIDE: Rect = grid::SIDE_PANEL;
/// The panel's content inset (its 9-slice border is 43..56 wide).
const INSET: f32 = 40.0;
/// The panel's content column.
pub(crate) const COL_X: f32 = SIDE.x + INSET;
pub(crate) const COL_W: f32 = SIDE.w - 2.0 * INSET;
/// The art box (the hole for the retail preview lies inside it).
pub(crate) const ART: Rect = Rect::new(COL_X, SIDE.y + 30.0, COL_W, grid::ART_BOX_H);
const NAME_Y: f32 = ART.y + grid::ART_BOX_H + 30.0;
const AMMO_Y: f32 = NAME_Y + 30.0;
const XP_Y: f32 = AMMO_Y + 24.0;
const MODS_Y: f32 = XP_Y + 18.0;
/// The Equip button (Upgrade, when a mod asks for it, sits right of it: `modern_grid_upgrade::UP2`).
pub(crate) const EQUIP2: Rect = Rect::new(COL_X, SIDE.y + SIDE.h - 74.0, (COL_W - 12.0) * 0.5, 36.0);

/// `f` drawn in `outer` minus `hole` (four clipped strips); plain when there is no hole.
pub(crate) fn around(out: &mut Vec<Prim>, outer: Rect, hole: Option<Rect>, f: impl Fn(&mut Vec<Prim>)) {
	let Some(h) = hole else { return f(out) };
	let strips = [
		Rect::new(outer.x, outer.y, outer.w, h.y - outer.y),
		Rect::new(outer.x, h.bottom(), outer.w, outer.bottom() - h.bottom()),
		Rect::new(outer.x, h.y, h.x - outer.x, h.h),
		Rect::new(h.right(), h.y, outer.right() - h.right(), h.h),
	];
	for s in strips.into_iter().filter(|r| r.w > 0.0 && r.h > 0.0) {
		out.push(Prim::ClipPush { rect: s, radius: 0.0 });
		f(out);
		out.push(Prim::ClipPop);
	}
}

/// The hole for a retail preview of aspect `w : h` (design units after `aspect`) inside the art box.
pub(crate) fn hole_in_art(src_w: f32, src_h: f32, aspect: f32) -> Rect {
	contain(ART.inset(6.0), src_w * aspect, src_h * OV_W / super::ov_rows())
}

/// The side panel with the art box, both cut open at `hole`.
pub(crate) fn panel(out: &mut Vec<Prim>, hole: Rect) {
	around(out, SIDE, Some(hole), |o| k::side_panel(o, SIDE));
	around(out, ART, Some(hole), |o| k::art_box(o, ART));
}

fn look_of(owned: bool, selected: bool) -> k::Look {
	if selected {
		k::Look::Selected
	} else if owned {
		k::Look::Owned
	} else {
		k::Look::Empty
	}
}

/// The plate / card of one cell (without its content).
pub(crate) fn base(out: &mut Vec<Prim>, r: Rect, owned: bool, selected: bool) {
	if skin::cards() {
		k::boxed(out, r, look_of(owned, selected));
	} else {
		k::plate(out, r.cx(), r.cy(), r.w, look_of(owned, selected));
	}
}

/// The item's icon in `bx`, tinted `ink`; a ring until the level's icons are registered.
pub(crate) fn pic(out: &mut Vec<Prim>, icon: u32, bx: Rect, ink: Rgba) {
	match crate::modern_grid_icons::icon_for(icon) {
		Some(i) => out.push(Prim::Image { rect: bx, id: i.0, radius: 0.0, tint: ink }),
		None => {
			fill(out, bx, bx.w / 2.0, ink.tint(0.16), Some((1.5, ink.tint(0.55))));
			let s = bx.w * 0.42;
			fill(out, Rect::new(bx.cx() - s / 2.0, bx.cy() - s / 2.0, s, s), s * 0.28, ink.tint(0.9), None);
		}
	}
}

/// The ammo bar of a hex plate, raised so it sits inside the hexagon's lower part (build 102 H1; the kit's own bar is at 122 / 136).
pub(crate) fn hex_ammo_bar(out: &mut Vec<Prim>, plate: Rect, frac: f32) {
	let k_ = plate.w / 136.0;
	let r = Rect::new(plate.x + 40.0 * k_, plate.y + 105.0 * k_, 56.0 * k_, (5.0 * k_).max(2.0));
	out.push(Prim::RRect { rect: r, radius: 0.0, fill: col::AMMO_BACK, border: None });
	let w = r.w * frac.clamp(0.0, 1.0);
	if w > 0.0 {
		out.push(Prim::RRect { rect: Rect::new(r.x, r.y, w, r.h), radius: 0.0, fill: col::AMMO, border: None });
	}
}

/// One weapon / gadget cell: the plate or card, the icon (tier tint, red when out of ammo, gold when selected), the ammo bar under
/// it, the XP bar and the mod badge.
fn cell(out: &mut Vec<Prim>, r: Rect, c: &Cell, selected: bool) {
	base(out, r, c.owned, selected);
	if !c.owned {
		return;
	}
	let hex = !skin::cards();
	let d = if hex { r.w * 0.46 } else { (r.h * 0.55).min(r.w * 0.5) };
	let ink = match c.extra.tint.filter(|_| c.extra.tier > 0) {
		Some([rr, g, b]) if !selected => Rgba::rgb(((rr as u32) << 16) | ((g as u32) << 8) | b as u32),
		_ if c.extra.empty => Rgba::rgba(255, 106, 90, 1.0),
		_ if selected => col::GOLD_LIGHT,
		_ => col::CYAN,
	};
	let cy = if hex { r.cy() - r.h * 0.06 } else { r.cy() - 4.0 };
	pic(out, c.icon, Rect::new(r.cx() - d / 2.0, cy - d / 2.0, d, d), ink);
	if let Some((n, max)) = c.ammo {
		if hex {
			hex_ammo_bar(out, r, n as f32 / max.max(1) as f32);
		} else {
			k::bar(out, Rect::new(r.x + 14.0, r.bottom() - 9.0, r.w - 28.0, 3.0), n as f32 / max.max(1) as f32, true);
		}
	}
	if let Some(b) = c.extra.bar {
		let k_ = r.w / 136.0;
		let xr = if hex { Rect::new(r.x + 40.0 * k_, r.y + 97.0 * k_, 56.0 * k_, (4.0 * k_).max(2.0)) } else { Rect::new(r.x + 14.0, r.bottom() - 15.0, r.w - 28.0, 3.0) };
		k::bar(out, xr, b.permille as f32 / 1000.0, !b.magenta);
	}
	if c.extra.badge > 0 {
		let tag = crate::modern_grid_badge::label(c.extra.badge);
		let (x, y) = if hex { (r.x + r.w * 0.78, r.y + r.h * 0.22) } else { (r.right() - 14.0, r.y + 14.0) };
		k::text(out, x, y, FontRole::SemiBold, 11.0, if selected { col::GOLD } else { col::CYAN }, Align::Center, 0.0, 0.0, &tag);
	}
}

/// A mod row's extra description line's height ([JP] only: PAL / USA keep one line).
const MOD_LH: f32 = 15.0;

/// The description lines a mod row shows: one (PAL / USA: the English fits), or [JP] every wrapped line that ends above `floor`
/// for a row at `y` (the disc's Japanese description runs to 2-3 lines; one line cut it mid-sentence, tour b14 fault E).
fn mod_desc_lines(mut lines: Vec<String>, jp: bool, y: f32, floor: f32) -> Vec<String> {
	let fit = if jp { (((floor - (y + 25.0)) / MOD_LH).floor() as usize + 1).max(1) } else { 1 };
	lines.truncate(fit);
	lines
}

/// [JP] The floor of a mod row with `after` more rows below it: each of them needs one name row and one description line (46 px),
/// so a later row never reaches the Equip button (review JP4 #10). PAL / USA show one line a row: unchanged.
fn row_floor(floor: f32, after: usize, jp: bool) -> f32 {
	if jp { floor - 46.0 * after as f32 } else { floor }
}

/// The retail MOD rows under the XP bar: icon, name, the description (one line; [JP] all that fit above Equip).
fn mod_rows(out: &mut Vec<Prim>, m: &dyn TextMeasure, c: &Cell, mut y: f32) {
	let jp = crate::disc_usa::jp();
	let n = c.extra.mods.len().min(2);
	for (ri, md) in c.extra.mods.iter().take(2).enumerate() {
		let bx = Rect::new(COL_X, y, 26.0, 26.0);
		match crate::modern_grid_icons::mod_icon(md.frame) {
			Some(i) => out.push(Prim::Image { rect: bx, id: i.0, radius: 0.0, tint: col::CYAN }),
			None => fill(out, bx, 13.0, col::CYAN.tint(0.2), Some((1.5, col::CYAN.tint(0.6)))),
		}
		k::text(out, COL_X + 36.0, y + 8.0, FontRole::SemiBold, 14.0, col::TEXT, Align::Left, COL_W - 36.0, 0.0, &md.name);
		let lines = mod_desc_lines(wrap(m, FontRole::Regular, 12.0, &md.desc, COL_W - 36.0), jp, y, row_floor(EQUIP2.y - 14.0, n - 1 - ri, jp));
		for (i, line) in lines.iter().enumerate() {
			k::text(out, COL_X + 36.0, y + 25.0 + i as f32 * MOD_LH, FontRole::Regular, 12.0, col::LABEL, Align::Left, COL_W - 36.0, 0.0, line);
		}
		y += 46.0 + lines.len().saturating_sub(1) as f32 * MOD_LH;
	}
}

/// The side panel's text and bars for the selected cell `c` (weapons also its ammo, XP and mods).
fn detail(out: &mut Vec<Prim>, m: &dyn TextMeasure, f: &Facts, c: &Cell) {
	let name = if c.owned { c.name.as_str() } else { "?" };
	k::text(out, COL_X, NAME_Y, FontRole::Condensed, 28.0, if c.owned { col::GOLD } else { col::LABEL }, Align::Left, COL_W - 70.0, 0.02, name);
	if f.page != Page::Weapons || !c.owned {
		return;
	}
	if c.extra.badge > 0 {
		k::text(out, COL_X + COL_W, NAME_Y, FontRole::Condensed, 24.0, col::CYAN, Align::Right, 0.0, 0.0, &crate::modern_grid_badge::label(c.extra.badge));
	}
	match c.ammo {
		Some((n, max)) => {
			k::text(out, COL_X + COL_W, AMMO_Y - 9.0, FontRole::SemiBold, 14.0, col::BODY, Align::Right, 0.0, 0.0, &format!("{n} / {max}"));
			k::bar(out, Rect::new(COL_X, AMMO_Y, COL_W, 8.0), n as f32 / max.max(1) as f32, false);
		}
		None => k::text(out, COL_X, AMMO_Y, FontRole::Regular, 14.0, col::LABEL, Align::Left, COL_W, 0.0, if f.no_ammo.is_empty() { NO_AMMO[0] } else { &f.no_ammo }),
	}
	if let Some(b) = c.extra.bar {
		k::bar(out, Rect::new(COL_X, XP_Y, COL_W, 5.0), b.permille as f32 / 1000.0, !b.magenta);
	}
	mod_rows(out, m, c, MODS_Y + 6.0);
}

/// Where the cells go and which of them are hexes: (group, cell, rect) in draw order.
struct Plan {
	cells: Vec<((usize, usize), Rect)>,
	/// Per group: its label and the label's place (Gadgets).
	labels: Vec<(String, f32, f32)>,
}

fn area() -> Rect {
	let y = grid::SECTION_Y + 22.0;
	Rect::new(grid::GRID_AREA.x, y, grid::GRID_AREA.w, grid::GRID_AREA.bottom() - y)
}

/// The pitch of a group in a column grid: honeycomb or card (card height from `h`).
fn pitch(cols: usize, k_: f32) -> grid::Pitch {
	if skin::cards() {
		let w = (grid::GRID_AREA.w - 110.0 * (cols < 4) as u8 as f32 - (cols as f32 - 1.0) * grid::CARD_GAP) / cols as f32;
		let w = w.min(150.0);
		grid::Pitch { w, h: 62.0 * k_, step_x: w + grid::CARD_GAP, step_y: 62.0 * k_ + 7.0, odd: 0.0 }
	} else {
		grid::HEX_PITCH.scaled(k_)
	}
}

/// The Gadgets scale: 0.78, smaller when `rows` rows and `gaps` of gap would not fit `avail` tall (the row step is linear in it,
/// card mode adds a constant 7 per row).
pub(crate) fn gadget_scale(rows: usize, gaps: f32, avail: f32) -> f32 {
	let kk = 0.78_f32;
	// per row: the row step; the last row also stands out by (cell height - step) in honeycomb mode.
	let (per, add, tail) = if skin::cards() { (62.0, 7.0, 0.0) } else { (grid::HEX_STEP_Y, 0.0, grid::HEX_SIZE - grid::HEX_STEP_Y) };
	if rows == 0 || rows as f32 * (per * kk + add) + tail * kk + gaps <= avail {
		return kk;
	}
	(((avail - gaps - rows as f32 * add) / (rows as f32 * per + tail)).clamp(0.2, kk)).min(kk)
}

fn plan(f: &Facts) -> Plan {
	let a = area();
	let mut cells = Vec::new();
	let mut labels = Vec::new();
	if f.page == Page::Gadgets {
		let rows: usize = f.groups.iter().map(|g| g.rows()).sum();
		let gap = 12.0;
		let gaps = gap * f.groups.len().saturating_sub(1) as f32;
		// [b101 R2a] (REVIEW_E) Scale the groups down to fit the area (1.0 shrinks its cell height the same way): more rows than
		// fit would run into the hints footer, hit rects with them.
		let kk = gadget_scale(rows, gaps, a.h);
		let p0 = pitch(3, kk);
		let total = rows as f32 * p0.step_y + gaps + (p0.h - p0.step_y).max(0.0);
		let mut y = a.y + ((a.h - total).max(0.0)) * 0.5;
		let x0 = a.x + 118.0;
		for (gi, g) in f.groups.iter().enumerate() {
			let cols = g.cols.max(1);
			let p = pitch(cols, kk);
			let rs = g.rows();
			let rects = grid::cells_with(cols, rs.max(1), (x0, y), p, g.cells.len());
			for (ki, r) in rects.into_iter().enumerate() {
				if g.cells[ki].item != 0 {
					cells.push(((gi, ki), r));
				}
			}
			labels.push((g.label.clone(), a.x, y + (rs as f32 * p.step_y) * 0.5));
			y += rs as f32 * p.step_y + gap;
		}
	} else {
		for (gi, g) in f.groups.iter().enumerate() {
			let cols = g.cols.max(1);
			let rs = g.rows().max(1);
			let p = if skin::cards() { pitch(cols, 1.0) } else { grid::HEX_PITCH.scaled(0.88) };
			let origin = grid::centred(cols, rs, p, a);
			for (ki, r) in grid::cells_with(cols, rs, origin, p, g.cells.len()).into_iter().enumerate() {
				if g.cells[ki].item != 0 {
					cells.push(((gi, ki), r));
				}
			}
		}
	}
	Plan { cells, labels }
}

/// The page body, Modern 2.0 (`modern_grid_page::build_look`'s contract).
pub(crate) fn build(f: &Facts, m: &dyn TextMeasure, aspect: f32, look: &Look) -> Built {
	let lang = look.lang;
	let pl = plan(f);
	let mut out = Vec::new();
	let title = f.tabs.get(f.page.tab()).cloned().unwrap_or_default().to_uppercase();
	let (owned, total) = f.groups.iter().flat_map(|g| g.cells.iter()).filter(|c| c.item != 0).fold((0, 0), |(o, t), c| (o + c.owned as usize, t + 1));
	k::section_m(&mut out, m, grid::GRID_AREA.x, grid::SECTION_Y, grid::GRID_AREA.w, &title, &format!("{owned} / {total}"));
	for (label, x, y) in &pl.labels {
		k::text(&mut out, *x, *y, FontRole::Condensed, 14.0, col::LABEL, Align::Left, 108.0, 0.1, &label.to_uppercase());
	}
	let mut hits = Vec::new();
	let mut hex = Vec::new();
	let mut sel = None;
	for (at, r) in &pl.cells {
		let Some(c) = f.cell(at.0, at.1) else { continue };
		if *at == f.sel {
			sel = Some((*r, c));
		} else {
			cell(&mut out, *r, c, false);
		}
		if c.owned {
			hits.push((*at, *r));
			if !skin::cards() {
				hex.push(*at);
			}
		}
	}
	if let Some((r, c)) = sel {
		cell(&mut out, r, c, true); // last: the ring lies over its neighbours
	}
	let h = hero(f.page);
	let hole = hole_in_art(h[2], h[3], aspect);
	panel(&mut out, hole);
	let chosen = f.cell(f.sel.0, f.sel.1);
	if let Some(c) = chosen {
		detail(&mut out, m, f, c);
	}
	let button = chosen.is_some_and(|c| c.owned).then(|| {
		let label = if f.equip.is_empty() { word(&EQUIP, lang).to_string() } else { f.equip.clone() };
		lead::button(&mut out, m, EQUIP2, true, look.device, look.glyphs, rac_engine::ui::prim::Symbol::Cross, &label);
		EQUIP2
	});
	Built { prims: out, cells: hits, button, hole, uv: uv_of(h), hex }
}

#[cfg(test)]
#[path = "modern2_grid_tests.rs"]
mod tests;
