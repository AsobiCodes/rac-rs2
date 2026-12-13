use super::*;
use crate::modern_screen::Texts;

pub(crate) fn put(r: &mut [u8], a: u32, v: u32) {
	r[a as usize..a as usize + 4].copy_from_slice(&v.to_le_bytes());
}

#[test]
fn extra_ui_list_stops_at_hidden_label_and_rejects_truncation() {
	let t = 0x10_0000;
	let mut r = vec![0; t as usize + 20];
	put(&mut r, t, 0x30c20);
	put(&mut r, t + 4, 0x10_2000);
	put(&mut r, t + 8, 0x7d00_0000);
	put(&mut r, t + 12, 0x0002_0000);
	assert_eq!(entries(&r, t, 1).unwrap(), [Entry { raw: 0xc20, action: 3, arg: 0x10_2000 }]);
	assert!(entries(&r, t, 0).is_none());
	put(&mut r, t + 12, 0x20c21);
	assert!(entries(&r, t, 2).is_none());
}

#[test]
fn extra_ui_byte_toggle_preserves_unaligned_addresses_and_rejects_bad_values() {
	let a = 0x10_0000;
	let mut r = vec![0; a as usize + 80];
	for (i, v) in [0xc76, a + 33, 0xbd7, 0xbd8, 0].into_iter().enumerate() {
		put(&mut r, a + i as u32 * 4, v);
	}
	let get = |r: &[u8]| toggle(r, a, [0xbd7, 0xbd8], 0);
	assert_eq!(get(&r), Some((0xc76, 0xbd8)));
	put(&mut r, a + 32, 0x100);
	assert_eq!(get(&r), Some((0xc76, 0xbd7)));
	put(&mut r, a + 32, 0x200);
	assert_eq!(get(&r), None);
	put(&mut r, a + 4, 0);
	assert_eq!(get(&r), None);
}

/// Local saved RAM only. These are inactive records in the linked menu
/// inventory. Each caller initializes widget state in its own test buffer.
/// The above unit tests and the normal build need none of these files.
pub(crate) fn captures(check: fn(&mut [u8], Texts, [u32; 14])) {
	fn run(path: &str, pages: [u32; 14], check: fn(&mut [u8], Texts, [u32; 14])) {
		let mut r = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
		let t = crate::modern_screen::Finder::default().find(&r).unwrap_or_else(|| panic!("no text table in {path}"));
		check(&mut r, t, pages);
	}
	run("./rac2/states/fg1/0279/eeMemory.bin", [
		0x28bb48, 0x28bc78, 0x291448, 0x2917c0, 0x291d20, 0x291f68, 0x292278,
		0x292508, 0x2927e8, 0x292b78, 0x293030, 0x293250, 0x2933d0, 0x293630,
	], check);
	crate::disc_usa::tests::as_usa(|| run("./scratch_rc2_b42/b141/region-private/ram03000.bin", [
		0x281908, 0x281a38, 0x287468, 0x2877e0, 0x287d40, 0x287f88, 0x288298,
		0x288528, 0x288808, 0x288b98, 0x289050, 0x289270, 0x2893f0, 0x289650,
	], check));
	crate::disc_usa::tests::as_jp(|| run("./scratch_rc2_b42/b141/region-private/ram03060.bin", [
		0x2858a8, 0x2859d8, 0x28b408, 0x28b780, 0x28bce0, 0x28bf28, 0x28c238,
		0x28c4c8, 0x28c7a8, 0x28cb38, 0x28cff0, 0x28d210, 0x28d390, 0x28d5f0,
	], check));
}
