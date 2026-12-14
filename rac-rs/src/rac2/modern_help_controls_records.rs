use super::*;
use crate::modern_optlist::linked::tests::{captures, put};

/// The private manager the Help list is activated in: host scratch RAM, the same on every disc (not a disc address).
const PRIVATE_MANAGER: u32 = 0x1e0_0000;

#[test]
#[ignore = "private PAL, USA and Japanese linked Help records"]
fn controls_records_on_all_three_discs() {
	captures(|ram, texts, pages| {
		// In the three recorded overlay images the Help list starts this far
		// after Goodies. Activate row 2 in a private manager and leave the
		// page, text, ancestor links and handler signatures as recorded.
		let table = pages[2] + 0x2bb0;
		let page = rd(ram, table + 2 * ROW_SIZE + 12);
		let snap = Snap { page, page_id: rd(ram, page + 0xe4), manager: PRIVATE_MANAGER, ..Snap::default() };
		let list = snap.manager + mgr_off(LIST_OFF);
		put(ram, list + 0x310, table);
		put(ram, list + 0x1b8, 2);
		let f = guide(ram, &snap, texts).expect("live Help controls record");
		assert_eq!(f.kind, Kind::Controls);
		assert!(!f.caption.is_empty() && f.preview.is_none());
		assert_eq!(f.rows, [f.caption]);
		let widget = rd(ram, page + 0xf0);
		let draw = rd(ram, widget + 4);
		put(ram, draw + 0x7c, 0);
		assert!(guide(ram, &snap, texts).is_none());
	});
}
