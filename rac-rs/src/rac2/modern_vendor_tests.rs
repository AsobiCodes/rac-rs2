use super::*;
use crate::modern_vendor_hand as hand;
use crate::modern_vendor_page::{self as page, Facts, Hit};
use rac_engine::ui::font::FontMeasure;
use rac_engine::ui::input::{Device, GlyphSet};
use rac_engine::ui::prim::Symbol;

fn put(ram: &mut [u8], a: u32, v: u32) {
	ram[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

fn put16(ram: &mut [u8], a: u32, v: u16) {
	ram[a as usize..a as usize + 2].copy_from_slice(&v.to_le_bytes());
}

/// A made-up level-2 RAM laid out like bank state 0125's vendor (runs/vendmap/r0125 ram00100: rows 30a 42a 22 26a).
fn level2(stage: u32, cur: u32) -> Vec<u8> {
	let mut ram = vec![0u8; 0x200_0000];
	let w = L2;
	put(&mut ram, crate::modern_screen::LEVEL, 2);
	put(&mut ram, MODE, VENDOR_MODE);
	put(&mut ram, crate::modern_screen::BOLTS, 26399);
	put(&mut ram, w.cur, cur);
	put(&mut ram, w.stage, stage);
	put(&mut ram, w.qty, 22);
	for (k, &(slot, kind, text)) in [(30u32, 1u32, 0xc05u32), (42, 1, 0xce3), (22, 0, 0x879), (26, 1, 0x5d1)].iter().enumerate() {
		let a = w.rows + k as u32 * ROW_STRIDE;
		(put(&mut ram, a, slot), put(&mut ram, a + 4, kind), put(&mut ram, a + 8, text), put(&mut ram, a + 0xc, ROW_MARK));
	}
	put(&mut ram, w.rows + COUNT_OFF, 4);
	for s in 0..64u32 {
		ram[(SLOT_MAP + s) as usize] = s as u8;
	}
	ram[(SLOT_MAP + 30) as usize] = 60; // the Lancer's upgrade
	for (id, price, unit, max) in [(60u32, 1000u32, 1u16, 300u16), (42, 1000, 50, 8), (22, 5000, 4, 35), (26, 15000, 5, 40)] {
		let r = w.table + id * REC_SIZE;
		(put(&mut ram, r + 0x80, price), put16(&mut ram, r + 0x88, unit), put16(&mut ram, r + 0x8e, max), put16(&mut ram, r + 8, 0xa00 + id as u16));
	}
	(put(&mut ram, AMMO + 4 * 30, 128), put(&mut ram, AMMO + 4 * 42, 8), put(&mut ram, AMMO + 4 * 26, 18));
	ram
}

fn names(id: u32) -> Option<String> {
	Some(format!("t{id:x}"))
}

#[test]
fn reads_the_level_2_shop_through_the_slot_map() {
	let ram = level2(0, 2);
	let s = read_with(&ram, &L2, &names).expect("shop up");
	assert_eq!((s.cur, s.stage, s.bolts, s.rows.len()), (2, 0, 26399, 4));
	assert_eq!(s.rows[0], Row { slot: 30, ammo: true, name: "ta3c".into(), price: 1, owned: 128, max: 300 }, "slot 30 reads record 60");
	assert_eq!((s.rows[2].ammo, s.rows[2].price), (false, 5000));
	assert!(s.rows[1].full() && !s.rows[1].can_buy(s.bolts));
	assert_eq!(s.rows[3].most(26399), 22);
	assert!(!s.prompt());
}

#[test]
fn no_shop_no_page() {
	let mut ram = level2(0, 2);
	put(&mut ram, MODE, 3);
	assert!(read(&ram, &names).is_none(), "pause menu, not a shop");
	let mut ram = level2(0, 2);
	put(&mut ram, crate::modern_screen::LEVEL, 24);
	assert!(read(&ram, &names).is_none(), "the ship shop / a level without the quantity prompt keeps the retail shop");
	let ram = level2(0, 9);
	assert!(read_with(&ram, &L2, &names).is_none(), "cursor past the list");
	let mut ram = level2(0, 2);
	put(&mut ram, L2.table + 22 * REC_SIZE + 0x80, 1);
	assert!(read_with(&ram, &L2, &names).is_none(), "the table check holds");
}

#[test]
fn browse_pad_turns_up_down_into_the_strip_and_keeps_the_prompt() {
	assert_eq!(browse_pad(UP | CROSS_B, false), LEFT | CROSS_B);
	assert_eq!(browse_pad(DOWN, false), RIGHT);
	assert_eq!(browse_pad(UP | LEFT, true), UP | LEFT);
}

#[test]
fn pulse_walks_the_short_way_and_buys() {
	let mut p = Pulse::new(Ask::Row(0, true));
	let seq: Vec<u16> = (0..4).map(|_| p.step(3, 4)).collect();
	assert_eq!(seq, vec![LEFT, LEFT, 0, 0], "3 -> 0 walks back: the strip does not wrap");
	let seq: Vec<u16> = (0..4).map(|_| p.step(0, 4)).collect();
	assert_eq!(seq, vec![CROSS_B, CROSS_B, 0, 0]);
	assert!(!p.busy());
	// 0 -> 3 walks forward; a cursor that never moves gives the walk up after n + 2 presses, with no Cross.
	let mut p = Pulse::new(Ask::Row(3, true));
	assert_eq!(p.step(0, 4), RIGHT);
	let seq: Vec<u16> = (0..40).map(|_| p.step(0, 4)).collect();
	assert_eq!(seq.iter().filter(|&&b| b == RIGHT).count(), 2 * 6 - 1, "6 walk presses of 2 fields");
	assert!(!seq.contains(&CROSS_B) && !p.busy());
	let mut p = Pulse::new(Ask::Press(TRIANGLE_B));
	let seq: Vec<u16> = (0..5).map(|_| p.step(1, 4)).collect();
	assert_eq!(seq, vec![TRIANGLE_B, TRIANGLE_B, 0, 0, 0]);
}

fn facts(s: &Shop) -> Facts<'_> {
	Facts { shop: s, focus: None, scroll: 0, lang: 0, device: Device::Keyboard, glyphs: GlyphSet::PlayStation, model: None }
}

#[test]
fn page_lists_the_rows_and_the_prompt_takes_the_clicks() {
	let s = read_with(&level2(0, 2), &L2, &names).unwrap();
	let b = page::build(&facts(&s), &FontMeasure).expect("page");
	assert_eq!((b.rows.len(), b.sel, b.prompt), (4, 2, false));
	assert!(b.buy.is_some(), "26399 bolts buy the 5000-bolt weapon");
	let (r, rect) = b.rows[1];
	assert_eq!(b.hit(rect.cx(), rect.cy()), Hit::Row(r));
	let s = read_with(&level2(2, 3), &L2, &names).unwrap();
	let b = page::build(&facts(&s), &FontMeasure).unwrap();
	assert!(b.prompt && b.less.is_some() && b.confirm.is_some());
	let c = b.confirm.unwrap();
	assert_eq!(b.hit(c.cx(), c.cy()), Hit::Confirm);
	let (_, rect) = b.rows[0];
	assert_ne!(b.hit(rect.cx(), rect.cy()), Hit::Row(0), "rows are under the prompt");
	assert_eq!(page::first_row(0, 9, 14), 3);
	assert_eq!(page::commas(1_000_000), "1,000,000");
}

/// The real replay dump, when this PC has it: bank state 0125 with the Blitz Gun ammo prompt up (field 100).
#[test]
fn bank_vendor_dump_reads() {
	let Ok(ram) = std::fs::read("./rac2/runs/vendmap/r0125/ram00100.bin") else { return };
	let t = Texts::find(&ram);
	let s = read(&ram, &|id| t.and_then(|t| t.get(&ram, id))).expect("shop up in the dump");
	assert_eq!((s.cur, s.stage, s.qty, s.rows.len()), (3, 2, 22, 4));
	assert_eq!((s.rows[3].slot, s.rows[3].ammo, s.rows[3].price, s.rows[3].max), (26, true, 5, 40));
	if t.is_some() {
		let names: Vec<&str> = s.rows.iter().map(|r| r.name.as_str()).collect();
		assert_eq!(names, ["Heavy Lancer", "Gravity Bomb", "Chopper", "Blitz Gun"], "names from the records (slot 30 = record 60)");
	}
}

/// The finder on the bank vendor states of levels 2, 4, 6, 11, 12 (when this PC has them): one prompt each, the same level-2 words as
/// the replay dumps, and the rows run to the zero row (the ammo rows of weapons found elsewhere carry no 0xcdb).
#[test]
fn finder_reads_every_bank_vendor_level() {
	let base = "./rac2/states/fg1";
	let cases = [("0125", 2u32, 4usize, 2usize), ("0187", 4, 7, 3), ("0260", 6, 12, 9), ("0473", 11, 17, 8), ("0555", 12, 18, 17)];
	for (st, level, n, cur) in cases {
		let Ok(ram) = std::fs::read(format!("{base}/{st}/eeMemory.bin")) else { return };
		let (_, w) = crate::modern_vendor_find::find(&ram, level).expect(st);
		if level == 2 {
			assert_eq!(w, L2, "level 2 = the replay-dump words");
		}
		let s = read(&ram, &names).expect(st);
		assert_eq!((s.rows.len(), s.cur, s.stage), (n, cur, 0), "{st}");
		assert!(s.rows.iter().all(|r| r.max > 0), "{st}: every row reads a record");
	}
}

#[test]
fn finder_needs_the_code() {
	let ram = level2(0, 2);
	assert!(crate::modern_vendor_find::find(&ram, 2).is_none(), "no code, no words");
}

/// Square in the list = ONE request to the hand (`modern_vendor_hand.rs` buys it all at the game's next shop frame; the purchase
/// itself is proven against retail there); nothing to fill or the quantity prompt up = no request.
#[test]
fn square_asks_the_hand_once_and_the_page_lists_it_as_a_row() {
	let _l = hand::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
	hand::cancel();
	let s = read_with(&level2(0, 2), &L2, &names).unwrap();
	let mut g = Game::default();
	let (out, s1) = drive(&mut g, s.clone(), SQUARE_B, None);
	assert!(s1.buying && hand::pending(), "Square in the list asks the hand");
	assert_eq!(out & SQUARE_B, 0, "the Square press is the page's");
	let (out, _) = drive(&mut g, s.clone(), CROSS_B | TRIANGLE_B, None);
	assert_eq!(out & crate::modern_open::MENU_BTNS, 0, "until the game has bought, no menu press reaches it");
	hand::cancel();
	let mut full = s.clone();
	(full.rows[0].owned, full.rows[3].owned) = (300, 40);
	let (_, s2) = drive(&mut Game::default(), full, SQUARE_B, None);
	assert!(!s2.buying && !hand::pending(), "nothing to fill: no request");
	let prompt = read_with(&level2(2, 2), &L2, &names).unwrap();
	let (out, s3) = drive(&mut Game::default(), prompt, SQUARE_B, None);
	assert!(!s3.buying && !hand::pending(), "the quantity prompt is up: no request");
	assert_eq!(out & SQUARE_B, SQUARE_B, "the prompt keeps its buttons");
	let b = page::build(&facts(&s), &FontMeasure).unwrap();
	assert!(!b.hints.iter().any(|h| h.0 == Symbol::Square), "no hint-bar button: the list row (R&C1)");
	let r = b.all_row.expect("the Buy all ammo row");
	assert!(r.bottom() < b.rows[0].1.y, "above the stock");
	assert_eq!(b.hit(r.cx(), r.cy()), Hit::AllRow);
	assert!(!b.buyall);
}

/// [b127 P3] "Refill all ammo" Off = retail's vendor: Up on row 0 never focuses the row, Square starts nothing and stays the game's, the
/// page has no Buy all ammo row (the stock starts at the top of the list), no click reaches it.
#[test]
fn refill_switch_off_is_the_retail_vendor() {
	let _l = hand::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
	hand::cancel();
	crate::modern_vendor_buyall::TEST_SWITCH.with(|c| c.set(Some(false)));
	let s = read_with(&level2(0, 0), &L2, &names).unwrap();
	let mut g = Game::default();
	let (out, s1) = drive(&mut g, s.clone(), UP, None);
	assert!(!s1.all_focus && !g.nav.focus, "Up on row 0 does not focus Buy all ammo");
	assert_ne!(out & LEFT, 0, "the press (browse_pad's Left) is not eaten by the row");
	let (out, s2) = drive(&mut g, s.clone(), SQUARE_B, None);
	assert!(!s2.buying && !hand::pending(), "Square starts nothing");
	assert_eq!(out & SQUARE_B, SQUARE_B, "Square stays the game's");
	let b = page::build(&facts(&s), &FontMeasure).unwrap();
	assert!(b.all_row.is_none() && !b.buyall, "the page draws no Buy all ammo row");
	let mut on_top = facts(&s);
	let off_y = page::build(&on_top, &FontMeasure).unwrap().rows[0].1.y;
	let mut focused = s.clone();
	focused.all_focus = true;
	on_top.shop = &focused;
	assert!(!page::build(&on_top, &FontMeasure).unwrap().buyall, "a stale focus never shows the row's card");
	crate::modern_vendor_buyall::TEST_SWITCH.with(|c| c.set(Some(true)));
	let on = page::build(&facts(&s), &FontMeasure).unwrap();
	assert!(on.all_row.is_some() && on.rows[0].1.y > off_y, "On: the row pushes the stock down");
	crate::modern_vendor_buyall::TEST_SWITCH.with(|c| c.set(None));
}

#[test]
fn up_on_row_0_focuses_buy_all_cross_runs_it_down_gives_it_back() {
	let _l = hand::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
	hand::cancel();
	let s = read_with(&level2(0, 0), &L2, &names).unwrap();
	let mut g = Game::default();
	let (out, s1) = drive(&mut g, s.clone(), UP, None);
	assert_eq!(out & (LEFT | UP), 0, "the Up press is the page's");
	assert!(s1.all_focus);
	let (out, s1) = drive(&mut g, s.clone(), UP, None);
	assert_eq!(out, 0, "held: still eaten");
	assert!(s1.all_focus);
	let b = page::build(&facts(&s1), &FontMeasure).unwrap();
	assert!(b.buyall && b.buy.is_some(), "its own card with a live button");
	let btn = b.buy.unwrap();
	assert_eq!(b.hit(btn.cx(), btn.cy()), Hit::BuyAll);
	let (_, s2) = drive(&mut g, s.clone(), 0, None);
	assert!(s2.all_focus && !s2.buying);
	let (out, s3) = drive(&mut g, s.clone(), CROSS_B, None);
	assert!(s3.buying && hand::pending(), "Cross on the row asks the hand");
	assert_eq!(out & CROSS_B, 0, "the Cross is the row's, not a buy of the row under it");
	hand::cancel();
	let mut g = Game::default();
	drive(&mut g, s.clone(), UP, None);
	drive(&mut g, s.clone(), 0, None);
	let (out, s4) = drive(&mut g, s.clone(), DOWN, None);
	assert_eq!(out & RIGHT, 0);
	assert!(!s4.all_focus, "Down gives the focus back to row 0");
	let s5 = read_with(&level2(0, 2), &L2, &names).unwrap();
	let mut g = Game::default();
	let (out, s6) = drive(&mut g, s5, UP, None);
	assert_eq!((out & LEFT, s6.all_focus), (LEFT, false), "Up on row 2 walks the game's list");
}

#[test]
fn refill_spends_the_bolts_row_by_row() {
	let mut s = read_with(&level2(0, 2), &L2, &names).unwrap();
	let f = crate::modern_vendor_buyall::refill(&s);
	assert_eq!((f.rows.clone(), f.rounds, f.cost), (vec![0, 3], 172 + 22, 172 + 110), "Lancer + Blitz Gun: 26117 bolts left");
	s.bolts = 180;
	let f = crate::modern_vendor_buyall::refill(&s);
	assert_eq!((f.rows, f.rounds, f.cost), (vec![0, 3], 172 + 1, 177), "the Lancer first, the rest buys one Blitz round");
}

#[test]
fn a_far_hover_jumps_to_the_row_next_to_it() {
	// [b102 S1] row 0 -> 5: the cursor word is written to 4 and ONE Right goes out; a hover one row away only steps.
	let _g = crate::modern_jump::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
	let mut p = Pulse::new(Ask::Row(5, false));
	assert_eq!(p.step_jump(Some(&L2), 0, 8), RIGHT, "one edge toward the row");
	let mut ram = vec![0u8; 0x232000];
	crate::modern_jump::apply(&mut ram);
	assert_eq!(u32::from_le_bytes(ram[L2.cur as usize..L2.cur as usize + 4].try_into().unwrap()), 4, "the cursor stands next to the target");
	let mut q = Pulse::new(Ask::Row(1, false));
	assert_eq!(q.step_jump(Some(&L2), 0, 8), RIGHT);
	crate::modern_jump::apply(&mut ram);
	assert_eq!(u32::from_le_bytes(ram[L2.cur as usize..L2.cur as usize + 4].try_into().unwrap()), 4, "one row away: no write");
	let mut r = Pulse::new(Ask::Row(2, false));
	assert_eq!(r.step_jump(None, 7, 8), LEFT, "without the words the walk steps");
	// [b102 review m1] a walk at its step cap (n + 2 = 10 pulses of 4 fields, the cursor never moved) gives up: no edge, no write.
	let mut g = Pulse::new(Ask::Row(5, false));
	for _ in 0..40 {
		g.step(0, 8);
	}
	ram[L2.cur as usize..L2.cur as usize + 4].copy_from_slice(&0u32.to_le_bytes());
	assert_eq!(g.step_jump(Some(&L2), 0, 8), 0, "gave up");
	crate::modern_jump::apply(&mut ram);
	assert_eq!(u32::from_le_bytes(ram[L2.cur as usize..L2.cur as usize + 4].try_into().unwrap()), 0, "no cursor write without the edge");
}

/// [b126 Q3c] A weapon chain in the made-up table: (id, tier, price, max, previous, next); the name id is 0xa00 + id.
fn chain(ram: &mut [u8], recs: &[(u32, u8, u32, u16, u16, u16)]) {
	for &(id, tier, price, max, prev, next) in recs {
		let r = L2.table + id * REC_SIZE;
		ram[(r + 4) as usize] = tier;
		(put(ram, r + 0x80, price), put16(ram, r + 0x8e, max), put16(ram, r + 8, 0xa00 + id as u16));
		(put16(ram, r + 0x4c, prev), put16(ram, r + 0x4a, next));
	}
}

/// Row `k` of the list: slot, kind, the free word +0x10, the Mega word +0x14.
fn row(ram: &mut [u8], k: u32, slot: u32, kind: u32, free: u32, mega: u32) {
	let a = L2.rows + k * ROW_STRIDE;
	(put(ram, a, slot), put(ram, a + 4, kind), put(ram, a + 0xc, ROW_MARK), put(ram, a + 0x10, free), put(ram, a + 0x14, mega));
}

/// [b126 Q3c, rac-rs2#30] Challenge Mode's Mega rows are named and priced from the weapon's chain record, as retail's price
/// FUN_002f7480 and draw do: the Visibomb (one-step chain 14 -> 117) = Mega Visibomb 150,000, not Visibomb Gun 15,000; the Lancer
/// (30 -> 60 -> 79, slot map already on 60) = the tier-2 record 79; a chain whose record has another tier = price 0 (retail's
/// "no record"); a free row = price 0; the ammo row of a Mega weapon stays on the slot map's record.
#[test]
fn mega_rows_read_the_chain_record_as_retail() {
	let mut ram = level2(0, 0);
	chain(&mut ram, &[(14, 0, 15000, 20, 0, 117), (117, 1, 150000, 30, 14, 0)]);
	chain(&mut ram, &[(30, 0, 1000, 200, 0, 60), (60, 1, 1000, 300, 30, 79), (79, 2, 150000, 400, 60, 80), (80, 3, 30000, 500, 79, 0)]);
	chain(&mut ram, &[(9, 0, 1_000_000, 30, 0, 73), (73, 1, 2_000_000, 30, 9, 0)]);
	for s in [9u32, 14] {
		ram[(SLOT_MAP + s) as usize] = s as u8;
	}
	row(&mut ram, 0, 14, 0, 0, 1);
	row(&mut ram, 1, 14, 1, 0, 0);
	row(&mut ram, 2, 30, 0, 0, 1);
	row(&mut ram, 3, 9, 0, 0, 1);
	row(&mut ram, 4, 14, 0, 1, 0);
	row(&mut ram, 5, 14, 0, 0, 0);
	put(&mut ram, L2.rows + COUNT_OFF, 6);
	let s = read_with(&ram, &L2, &names).expect("shop up");
	let got: Vec<(&str, u32)> = s.rows.iter().map(|r| (r.name.as_str(), r.price)).collect();
	assert_eq!(got, [("ta75", 150000), ("ta0e", 0), ("ta4f", 150000), ("ta09", 0), ("ta0e", 0), ("ta0e", 15000)]);
	assert_eq!((s.rows[0].ammo, s.rows[0].slot), (false, 14), "the Mega row buys slot 14");
	assert_eq!(s.rows[1].max, 20, "the ammo row of the Visibomb: its slot map's record");
	assert_eq!(chain_rec(&ram, L2.table, 60, 2), Some(79), "from inside the chain: back to its head first");
	assert_eq!(chain_rec(&ram, L2.table, 30, 1), Some(60));
	assert_eq!(chain_rec(&ram, L2.table, 14, 2), None, "the chain ends at tier 1");
	assert_eq!((mega_tier(0xc), mega_tier(0xe), mega_tier(0x11), mega_tier(0x12), mega_tier(0x35), mega_tier(30), mega_tier(9)), (1, 1, 1, 1, 1, 2, 2));
	// A chain that loops (garbage RAM) gives up instead of hanging.
	chain(&mut ram, &[(40, 0, 1, 1, 41, 0), (41, 0, 1, 1, 40, 0)]);
	assert_eq!(chain_rec(&ram, L2.table, 40, 2), None);
}

/// [b126 Q3c, rac-rs2#30] The list is as long as retail's count word (rows + 0x600), up to 64 rows: a 30-row New Game+ list reads
/// whole and a cursor on row 27 still gives the page; a count of 0 or past the room = no page.
#[test]
fn the_count_word_sets_the_list_length() {
	let mut ram = level2(0, 27);
	for k in 0..30u32 {
		row(&mut ram, k, [30u32, 42, 22, 26][k as usize % 4], (k % 2 == 0) as u32, 0, 0);
	}
	put(&mut ram, L2.rows + COUNT_OFF, 30);
	let s = read_with(&ram, &L2, &names).expect("past the old 24-row cut");
	assert_eq!((s.rows.len(), s.cur), (30, 27));
	put(&mut ram, L2.rows + COUNT_OFF, 28);
	assert_eq!(read_with(&ram, &L2, &names).map(|s| s.rows.len()), Some(28), "the count, not the zero row, ends the list");
	for n in [0u32, LIST_CAP as u32 + 1] {
		put(&mut ram, L2.rows + COUNT_OFF, n);
		assert!(read_with(&ram, &L2, &names).is_none(), "count {n}");
	}
}
