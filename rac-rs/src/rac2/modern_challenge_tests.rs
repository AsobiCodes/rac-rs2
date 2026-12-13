use super::*;
use crate::modern_help_page::challenge as page;
use rac_engine::ui::{font::FontMeasure, skin};

fn model() -> Facts {
	Facts {
		key: (123, 1), header: "Challenge 2".into(), name: "Challenge".into(),
		desc: "A brief description".into(), reward: "100".into(), locked: false,
		labels: ["Prev", "Select", "Exit", "Next"].map(String::from),
	}
}

#[test]
fn flight_panel_matches_current_choice_and_never_queues_stale_confirm() {
	for skin in [skin::Skin::V1, skin::Skin::V2] {
		let mut f = model();
		let (panel, prims) = skin::scoped(skin, || page::build(&f, &FontMeasure));
		assert!(!prims.is_empty());
		for (i, bit) in [LEFT, BIT[CROSS], BIT[TRIANGLE], RIGHT].into_iter().enumerate() {
			let mut view = View::new(f.clone());
			let r = panel.buttons[i].unwrap();
			view.click(panel.key, panel.hit(r.cx(), r.cy()).unwrap());
			assert_eq!(view.field(f.clone(), 0), bit);
		}
		let mut v = View::new(f.clone());
		v.click(f.key, 1);
		f.key.1 += 1;
		assert_eq!(v.field(f.clone(), 0), 0);
		v.click(panel.key, 1);
		assert_eq!(v.field(f.clone(), 0), 0);
		v.click(f.key, 1);
		assert_eq!(v.field(f.clone(), LEFT), LEFT);
		assert_eq!(v.field(f.clone(), 0), 0);
		f.locked = true;
		v.field(f.clone(), 0);
		v.click(f.key, 1);
		assert_eq!(v.field(f.clone(), 0), 0);
		let (panel, _) = skin::scoped(skin, || page::build(&f, &FontMeasure));
		assert!(panel.buttons[1].is_none());
	}
}

fn read(n: usize) -> Vec<u8> {
	std::fs::read(format!("./rac2/states/fg1/{n:04}/eeMemory.bin")).expect("local PAL fixture")
}

fn write(r: &mut [u8], at: usize, v: u32) {
	r[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

#[test]
#[ignore = "requires local PAL fg1/0453 and 0454"]
fn flight_picker_live_state_followed_by_gameplay() {
	let mut r = read(453);
	let t = Texts::find(&r).unwrap();
	let f = picker(&r).unwrap().read(&r, t).unwrap();
	assert_eq!(f.name, "Disable Disposal Facility's Defenses");
	assert_eq!(f.header, "CHALLENGE 1");
	assert!(f.desc.contains("before they destroy you"));
	assert!(f.reward.is_empty());
	assert!(!f.locked);
	assert!(picker(&read(454)).is_none());
	// Perturb only our copy of the active menu.
	for (i, reward) in [2900, 9000, 10000, 11000].into_iter().enumerate() {
		write(&mut r, 0x1b144c, i as u32);
		if i == 0 { write(&mut r, 0x1b13a0, 1); }
		else if i > 1 {
			assert!(picker(&r).unwrap().read(&r, t).unwrap().locked);
			write(&mut r, 0x1b13a0 + (i - 1) * 4, 1);
		}
		let f = picker(&r).unwrap().read(&r, t).unwrap();
		assert!(!f.locked);
		assert_eq!(f.reward, format!("Reward: {reward}"));
	}
	r[0x1a7a92] = 1;
	assert_eq!(picker(&r).unwrap().read(&r, t).unwrap().reward, "Reward: 110000");
	write(&mut r, 0x1b1448, 0);
	assert!(picker(&r).is_none());
}

#[test]
#[ignore = "requires local PAL fg1/0224"]
fn other_flight_overlay_has_nonsequential_titles() {
	let mut r = read(224);
	assert!(picker(&r).is_none());
	let t = Texts::find(&r).unwrap();
	// This snapshot is in combat. Register its own challenge handler on
	// a private copy and compare the two middle entries in retail order.
	let at = manager_word(&r) as usize + 0x3faa4;
	write(&mut r, at, 0x423c50);
	write(&mut r, 0x1b13bc, 1);
	write(&mut r, 0x1b13f8, 1);
	write(&mut r, 0x1b1360, 1);
	write(&mut r, 0x1b1364, 1);
	write(&mut r, 0x1b1368, 1);
	for (i, title) in ["Defeat the Thug ships", "Destroy 30 Space Wasps in 2 Minutes", "Fight the Ace Thug ships", "Race Through the Asteroids"].iter().enumerate() {
		write(&mut r, 0x1b13fc, i as u32);
		let f = picker(&r).unwrap().read(&r, t).unwrap();
		assert_eq!(f.name, *title);
	}
}
