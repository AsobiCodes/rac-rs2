//! [b58 Q] The front end the game loads after Quit Game is a second copy of it linked against another data layout.
//!
//! Quit Game does not bring the boot ELF's front end back: retail loads another copy (ISO byte 0x3c80b0 -> RAM 0x26e780, see
//! `movie_overlay.rs`), the same code with its code shifted by -0x1b0 and part of its `.bss` / `.data` moved: the words in
//! 0x1a8998..0x1a914c sit 0x10 higher, those in 0x1a8730..0x1a87a0 sit 8 higher [C `b58\q_reloc.py` over the RAM dumps of the boot
//! title (`scratch_rc2_hf\hf1\fo2\dumps_no\ram00790.bin`) and of the title after Quit Game (`b58\q_fo1\dumps_qk`): 239 of 2189 data
//! addresses the code names moved]. Everything the host reads at the title (the main-loop mode word, the card box's flags) must be
//! read at the copy's address while that copy is loaded, or the modern title never shows after Quit Game and the classic
//! "create a save file?" box answers to Circle only. The words 0x1a74a0 / 0x1a74a4 (card sub-state), 0x1bacc0 / 0x1bacdc (dialog
//! type / draw counter), 0x1f2840 (title G), 0x1a7c3c, 0x1a7a78 stay where they are [C].
//!
//! The copy is recognised by its player head at 0x350f90 (`movie_overlay::FRONT_SIG`): no other code has that head there.
//!
//! [b71 H] USA (SCUS-97268): the copy's head is `movie_overlay::FRONT_ENTRY_USA` and it moves other runs of data (`RUNS_USA`, USA
//! addresses) [C for the runs' measured words, `b71\h\q_reloc_runs.py` over `b70\c\tdump_usa\ram00600.bin` (boot title) and
//! `b71\h\q1\dumps_qm\ram04300.bin` (after Quit Game), table `b71\h\q_runs_usa.txt`; I for words between two measured ones]. Unlike
//! PAL, the USA copy also keeps the title G block 0x4000 lower (USA 0x1f27c0 -> 0x1ee7c0, 240 code references).
use crate::movie_overlay::{front_entry, front_sig};

/// [b71 H] USA runs (first, last word the copy's code names, shift), USA addresses; runs of fewer than 2 words and the
/// 0x10000-multiple shifts (lui pairing artefacts) left out.
const RUNS_USA: &[(u32, u32, i32)] = &[
	(0x1a7c94, 0x1a86e8, 8),
	(0x1a88e8, 0x1a8fb8, 0x10),
	(0x1b1d10, 0x1b24a0, -0x20),
	(0x1bef80, 0x1bf180, -0x4000),
	(0x1c11a0, 0x1c4f48, -0x4000),
	(0x1c5028, 0x1c54c0, -0x4000),
	(0x1cd4c0, 0x1cec05, -0x4000),
	(0x1d0460, 0x1d0580, -0x4000),
	(0x1d0d80, 0x1ef260, -0x4000),
	(0x1f1680, 0x1f29f0, -0x4000),
	(0x2109f0, 0x216200, -0x4000),
	(0x218400, 0x21f940, -0x4000),
	(0x220d40, 0x239b20, -0x4000),
	(0x240340, 0x2403d0, -0x4000),
	(0x254df8, 0x25fc70, -0x4000),
	(0x261218, 0x26e880, -0x4000),
];

/// [J2E] JAPAN runs (JP addresses), the same rule as `RUNS_USA` [C `scratch_jp\rc2\tools\jp_front.py`: the copy from the JP ISO
/// against the JP boot ELF's front end; on the USA ISO the same script gives `RUNS_USA`'s runs]. Left out as on USA: a 4-word
/// run 0x19d0e8..0x19d1d8 (USA's twin 0x1991c8.. came out +0xc000: lui pairing). Title G: JP boot 0x1f6740 -> 0x1f2740.
const RUNS_JP: &[(u32, u32, i32)] = &[
	(0x1a7c94, 0x1a86e8, 8),
	(0x1a88e8, 0x1a8fb8, 0x10),
	(0x1b1c90, 0x1b2420, -0x20),
	(0x1bef00, 0x1bf100, -0x4000),
	(0x1c1120, 0x1c4ec8, -0x4000),
	(0x1c4fa8, 0x1c5440, -0x4000),
	(0x1cd440, 0x1ceb85, -0x4000),
	(0x1d03e0, 0x1d0500, -0x4000),
	(0x1d0d00, 0x1d23e0, -0x4000),
	(0x1f23e0, 0x1f3200, -0x4000),
	(0x1f5600, 0x1f6970, -0x4000),
	(0x214970, 0x21eb80, -0x4000),
	(0x220f80, 0x2269e8, -0x4000),
	(0x22a9e0, 0x23daa0, -0x4000),
	(0x2442c0, 0x25ffb8, -0x4000),
	(0x260110, 0x26f010, -0x4000),
	(0x270120, 0x272700, -0x4000),
];

/// Words moved by 8 in the copy (first, last).
const SHIFT8: (u32, u32) = (0x1a8730, 0x1a87a0);
/// Words moved by 0x10 in the copy (first, last): the title's mode word 0x1a8c60, the card flags 0x1a8d38 / 0x1a8d3c, the title
/// manager 0x1a8dac.
const SHIFT10: (u32, u32) = (0x1a8998, 0x1a914c);

/// The address of the word `a` (of the boot ELF's front end) in the copy. Pure.
pub fn moved(a: u32) -> u32 {
	if crate::disc_usa::moved() {
		let runs = if crate::disc_usa::jp() { RUNS_JP } else { RUNS_USA };
		return runs.iter().find(|r| (r.0..=r.1).contains(&a)).map_or(a, |r| (a as i64 + r.2 as i64) as u32);
	}
	if (SHIFT8.0..=SHIFT8.1).contains(&a) {
		a + 8
	} else if (SHIFT10.0..=SHIFT10.1).contains(&a) {
		a + 0x10
	} else {
		a
	}
}

/// Whether `ram` holds the post-Quit-Game front end (its player head at `FRONT_ENTRY`).
/// [b71 H] Per disc (`movie_overlay::front_entry`).
pub fn post_quit(ram: &[u8]) -> bool {
	let at = (front_entry() & 0x1ff_fffc) as usize;
	let head = front_sig().iter().enumerate().all(|(i, &w)| ram.get(at + 4 * i..at + 4 * i + 4).is_some_and(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) == w));
	// [b72 C] The head alone, on both discs. Build 72 F also asked the USA level word for -1; but the level word is 0 already while
	// the front end still plays the intro after New Game [C b71\m\d_ng_usa 960, review b72 A1], so `movie_overlay::gate_front`
	// cleared the stub bit and the copy's intro stayed black for ever after Quit Game -> New Game (tour b72 usa_qng 4750..7350: no
	// movie hook at 0x34a990 after the second New Game). The Aranos overlay overwrites the head in game [C b70\c\dump_usa 2900].
	head
}

/// Where the host reads the title word `a` (an address of the boot ELF's front end) in this `ram`.
pub fn addr(a: u32, ram: &[u8]) -> u32 {
	if post_quit(ram) {
		moved(a)
	} else {
		a
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn ram_with_head(head: bool) -> Vec<u8> {
		let mut r = vec![0u8; 0x200_0000];
		if head {
			for (i, w) in front_sig().iter().enumerate() {
				let at = front_entry() as usize + 4 * i;
				r[at..at + 4].copy_from_slice(&w.to_le_bytes());
			}
			let l = (ee_oracle::rc2::level_addr() & 0x1ff_fffc) as usize;
			r[l..l + 4].copy_from_slice(&u32::MAX.to_le_bytes()); // the title / post-quit level word
		}
		r
	}

	/// The table of `q_reloc.py` for the words the title readers use.
	#[test]
	fn the_title_words_map_as_measured() {
		assert_eq!(moved(0x1a8c60), 0x1a8c70);
		assert_eq!(moved(0x1a8d38), 0x1a8d48);
		assert_eq!(moved(0x1a8d3c), 0x1a8d4c);
		assert_eq!(moved(0x1a8dac), 0x1a8dbc);
		assert_eq!(moved(0x1a8738), 0x1a8740);
	}

	/// [b71 H] USA: the mode word, the card flags and the title manager +0x10 as on PAL; title G -0x4000; the level word stays;
	/// the head is found at the USA place.
	#[test]
	fn the_usa_copy_maps_as_measured() {
		crate::disc_usa::tests::as_usa(|| {
			assert_eq!(moved(0x1a8bb0), 0x1a8bc0);
			assert_eq!((moved(0x1a8c88), moved(0x1a8d04)), (0x1a8c98, 0x1a8d14));
			assert_eq!(moved(0x1f27c0), 0x1ee7c0);
			assert_eq!(moved(0x1b2348), 0x1b2328);
			for a in [0x1a79f8, 0x1a7420, 0x1a7bbc, 0x1ff6a38] {
				assert_eq!(moved(a), a, "{a:x}");
			}
			assert!(post_quit(&ram_with_head(true)) && !post_quit(&ram_with_head(false)));
			// [b72 C] the intro after Quit Game -> New Game: the level word is already 0 while the copy still runs: still post-quit
			// (its movie stub must stay on).
			let mut intro = ram_with_head(true);
			let l = (ee_oracle::rc2::level_addr() & 0x1ff_fffc) as usize;
			intro[l..l + 4].copy_from_slice(&0u32.to_le_bytes());
			assert!(post_quit(&intro) && addr(0x1a8bb0, &intro) == 0x1a8bc0);
		});
	}

	/// [J2E] JAPAN: the mode word / card flags / title manager +0x10, title G -0x4000 (JP addresses); the level word stays; the
	/// head is found at the JP place only.
	#[test]
	fn the_jp_copy_maps_as_found() {
		crate::disc_usa::tests::as_jp(|| {
			assert_eq!(moved(0x1a8b30), 0x1a8b40);
			assert_eq!(moved(0x1f6740), 0x1f2740);
			assert_eq!(moved(0x1b2348), 0x1b2328);
			for a in [0x1a79f8, 0x1a7420, 0x1ff6a38, 0x19d100] {
				assert_eq!(moved(a), a, "{a:x}");
			}
			assert!(post_quit(&ram_with_head(true)) && !post_quit(&ram_with_head(false)));
		});
		crate::disc_usa::tests::as_usa(|| assert!(!post_quit(&crate::disc_usa::tests::as_jp(|| ram_with_head(true)))));
	}

	#[test]
	fn the_words_that_stay_stay() {
		for a in [0x1a74a0, 0x1a74a4, 0x1bacc0, 0x1bacdc, 0x1f2840, 0x1a7c3c, 0x1a7a78, 0x1a7a80, 0x1ff6ae8, 0x1a8730 - 4, 0x1a914c + 4] {
			assert_eq!(moved(a), a, "{a:x}");
		}
	}

	#[test]
	fn only_the_copy_is_remapped() {
		assert!(!post_quit(&ram_with_head(false)));
		assert!(post_quit(&ram_with_head(true)));
		assert_eq!(addr(0x1a8c60, &ram_with_head(false)), 0x1a8c60);
		assert_eq!(addr(0x1a8c60, &ram_with_head(true)), 0x1a8c70);
		assert_eq!(addr(0x1a8c60, &[]), 0x1a8c60);
	}
}
