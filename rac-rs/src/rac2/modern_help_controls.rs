//! Gameplay reference on Help > Controls. The original widget's action
//! descriptions are pixels. Use the same named actions as PC Options and
//! keep gameplay aliases separate from the pause shell's Back action.
use super::*;
use crate::{kbm_table::TABLE, pc_controls as pc};
use rac_engine::input::kbm::Binds;
use rac_engine::ui::{input::Device, kit::{binding_guide::{self, Bindings, Button, Line}, skin2 as k}, T5};

const MOVE: T5 = ["Walk / run", "Marcher / courir", "Gehen / rennen", "Andar / correr", "Cammina / corri"];
const LOOK: T5 = ["Look around", "Regarder autour", "Umsehen", "Mirar alrededor", "Guarda intorno"];
const FIRST: T5 = ["First-person aiming", "Visée subjective", "Ego-Perspektive", "Apuntar en primera persona", "Mira in prima persona"];
const CROUCH: T5 = ["Crouch", "S'accroupir", "Ducken", "Agacharse", "Accovacciati"];
const STRAFE: T5 = ["Strafe", "Pas de côté", "Seitwärts gehen", "Paso lateral", "Spostamento laterale"];
const JUMP: T5 = ["Jump / glide", "Sauter / planer", "Springen / gleiten", "Saltar / planear", "Salta / plana"];
const FIRE: T5 = ["Fire / use gadget", "Tirer / utiliser un gadget", "Feuern / Gadget benutzen", "Disparar / usar artilugio", "Spara / usa gadget"];
const MAP: T5 = ["Map", "Carte", "Karte", "Mapa", "Mappa"];
const MOUSE: T5 = ["Mouse", "Souris", "Maus", "Ratón", "Mouse"];

fn lines(look: Look, slots: &Binds) -> [Vec<Line<'static>>; 2] {
	let keys = Bindings { table: &TABLE, slots, device: look.device, glyphs: look.glyphs };
	let lang = look.lang.min(4);
	let action = |name| pc::LABELS[TABLE.index(name).expect("controls action")][lang];
	let bind = |label, id| Line::Binding(label, keys.buttons(&[id]));
	let mut movement = vec![Line::Heading(pc::S_MOVE[lang], "")];
	let mut actions = vec![
		Line::Heading(pc::S_ACTIONS[lang], ""),
		bind(JUMP[lang], "jump"),
		bind(action("wrench"), "wrench"),
		bind(FIRE[lang], "fire"),
		bind(action("quick_select"), "quick_select"),
	];
	let aim = [
		bind(FIRST[lang], "l1"),
		bind(CROUCH[lang], "r1"),
		bind(STRAFE[lang], "l2"),
		Line::Binding(crate::modern_rows_input::AIMING[0].label[lang], keys.buttons(&["r2", "aim"])),
	];
	match look.device {
		Device::Pad => {
			let (left, right) = look.glyphs.sticks();
			movement.push(Line::Binding(MOVE[lang], vec![Button::Stick(left)]));
			movement.push(Line::Binding(LOOK[lang], vec![Button::Stick(right)]));
			movement.extend(aim);
		}
		Device::Keyboard => {
			for id in ["forward", "back", "strafe_left", "strafe_right"] { movement.push(bind(action(id), id)); }
			movement.push(Line::Heading(pc::S_CAMERA[lang], MOUSE[lang]));
			for id in ["camera_up", "camera_down", "camera_left", "camera_right"] { movement.push(bind(action(id), id)); }
			actions.extend(aim);
		}
	}
	actions.push(bind(MAP[lang], "select"));
	actions.push(bind(action("pause"), "pause"));
	[movement, actions]
}

pub(super) fn build(f: &Facts, m: &dyn TextMeasure, look: Look, slots: &Binds) -> Built {
	use k::grid::{GRID_AREA, SECTION_Y, SIDE_PANEL};
	let mut out = Vec::new();
	let device = &crate::pad_binds::VIEW_ROWS[0].values[usize::from(look.device == Device::Pad)];
	let name = modern_pages::word(device, look.lang);
	let area = if rac_engine::ui::skin::v2() {
		let width = SIDE_PANEL.right() - GRID_AREA.x;
		k::section_m(&mut out, m, GRID_AREA.x, SECTION_Y, width, &f.caption, name);
		Rect::new(GRID_AREA.x, SECTION_Y + 18.0, width, GRID_AREA.bottom() - SECTION_Y - 24.0)
	} else {
		let width = DETAIL_PANEL.right() - GRID_PANEL.x;
		let y = GRID_PANEL.y + 16.0;
		text(&mut out, GRID_PANEL.x, y, FontRole::Condensed, 20.0, TEXT_SECTION, Align::Left, width * 0.6, &f.caption);
		text(&mut out, DETAIL_PANEL.right(), y, FontRole::Medium, 17.0, TEXT_BODY, Align::Right, width * 0.4, name);
		Rect::new(GRID_PANEL.x, GRID_PANEL.y + 40.0, width, GRID_PANEL.h - 40.0)
	};
	let [movement, actions] = lines(look, slots);
	binding_guide::draw(&mut out, m, area, [&movement, &actions], look.glyphs);
	Built { prims: out, ..Built::default() }
}

#[cfg(test)]
#[path = "modern_help_controls_tests.rs"]
mod tests;
