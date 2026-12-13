//! The movie player copies that live in the level overlays (lane scratch_rc2_hang, 2026-10-31).
//!
//! Besides the boot copy (FUN_00351140, `movie.rs`) EVERY level overlay carries its own copy of the player head [C] (all 27 levels,
//! found in the disc images by `tools/cover_hands.py`): Aranos (level 0) at 0x44a310, levels 1, 7, 21, 22, 24, 26 at 0x44d928,
//! 0x445e70, 0x44e450, 0x44ad68, 0x428e50, 0x43c998, the other 20 above 0x450000 (level 2 at 0x476318, level 11 at 0x4ad1a8, ...).
//! The head is the same function (same signature: a0 lba, a1 bytes, a2/a3 -> 0x1b2748/0x1b274c decode buffers, t0 audio track, t1 flag; v0 = 1
//! when the pad skipped it); it calls an overlay init (0x44a7c0: libmpeg init, CreateThread of the MPEG decode thread 0x44ce38,
//! StartThread, AddIntcHandler) and an overlay loop (0x44a400) that waits for that thread. The oracle has no scheduler, so the thread
//! never ran and the end of Aranos waited forever on a black screen (the user's R&C2 session of 2026-10-31). The same hook as the
//! boot copy (`movie::movie_call`) now answers these copies: the window plays the PSS (the same stream the retail thread decodes)
//! and the game returns v0 = 0 (played) or 1 (skipped).
//!
//! The copies differ only in immediates and `jal` targets (the overlays sit at different addresses), so the hook is a relocatable
//! hand (`ee_oracle::rec::register_reloc_hand`): `Table::build` binds it to every recompiled function of the sets in use whose
//! 0xec code bytes equal the template with the masked fields removed. `SPEC` is written by `tools/mkspec.py` of the lane
//! (differing bits of the first 7 copies, widened to the immediate / target field); `tools/cover_hands.py` checks that it matches in
//! all 27 level images and that each match is a generated function with exactly that entry and length. A hand binds only to a
//! compiled function, so the R&C2 generator's function lists must cover the whole code overlay: they stopped at 0x450000 until
//! 2026-10-31 (`tools/mk_bounds_rc2_hi.py`), and 20 of the 27 copies were interpreted and never hooked.
use ee_oracle::hs_reloc::{Reloc, RelocHand};
use std::sync::OnceLock;

/// Length of the player head (59 instructions) in every copy.
pub const LEN: u32 = 0xec;

/// `hs_reloc` spec text: name, entry of the template copy (Aranos), length, masked-code hash, masked fields (byte offset, bits).
pub const SPEC: &str = "reloc movie_player_overlay entry 0x44a310 len 0xec
mhash 0x2e7a30947928c6f1
mask 0x8 0xffff
mask 0x3c 0xffff
mask 0x44 0xffff
mask 0x48 0x3ffffff
mask 0x58 0x3ffffff
mask 0x7c 0x3ffffff
mask 0x88 0xffff
mask 0xa4 0x3ffffff
mask 0xb0 0x3ffffff
mask 0xd8 0xffff
mask 0xe0 0xffff
";

pub fn reloc() -> &'static Reloc {
	static R: OnceLock<Reloc> = OnceLock::new();
	R.get_or_init(|| Reloc::parse(SPEC).expect("movie_overlay::SPEC parses"))
}

static HAND: RelocHand = RelocHand { name: "rc2_movie_overlay", reloc, est: 0, f: crate::movie::movie_call };

/// Registers the hook with the oracle's table (idempotent; called by `movie::register`).
pub fn register() {
	ee_oracle::rec::register_reloc_hand(&HAND);
}

/// [b57 Q] The player head in the front-end image the game loads after Quit Game [C]. Quit Game does not bring the boot ELF's front
/// end back: the game loads another copy of it from the disc (uncompressed, ISO byte 0x3c80b0 -> RAM 0x26e780; build 57 package Q,
/// `scratch_rc2_hf\hf1\fo2\dumps_quitc`), the same code linked at other addresses, so none of the compiled front-end sets (r2l27,
/// the ELF image) matches and that front end runs interpreted. Its player head sits at 0x350f90 (the ELF's 0x351140 is other
/// code there) and differs from the ELF copy only in `jal` targets (it matches `SPEC`). Neither the Hand of `movie.rs` (only
/// consulted from compiled entries) nor the cold rule `ret 351140 1` reaches it: the retail head started the MPEG thread, which
/// the oracle never runs, and waited for it for ever (the black screen after the logos).
pub const FRONT_ENTRY: u32 = 0x350f90;
/// [b71 H] The USA disc's post-Quit-Game player head [C RAM dumps `b71\h\q1\dumps_q{m,c}` fields 4300..5500, the same 59 words in
/// all eight]: the USA copy is linked 0x5310 below the USA boot ELF's front end (head 0x34fca0 there), as `b71\h\q_reloc_runs.py` finds.
pub const FRONT_ENTRY_USA: u32 = 0x34a990;
/// [J2E] The JAPAN disc's post-Quit-Game player head [C `scratch_jp\rc2\tools\jp_front.py`: the copy lies uncompressed in the JP ISO;
/// its `jal` targets are the JP boot head's (0x353278) - 0x52f0; the same static method gives USA's 0x34a990 and RUNS_USA from the
/// USA ISO]. Not seen in a RAM dump yet.
pub const FRONT_ENTRY_JP: u32 = 0x34df88;

/// [b71 H] The post-Quit-Game head of the disc that runs.
pub fn front_entry() -> u32 {
	*crate::disc_usa::pick3(&FRONT_ENTRY, &FRONT_ENTRY_USA, &FRONT_ENTRY_JP)
}

/// [b71 H] The stub signature of the disc that runs.
pub(crate) fn front_sig() -> [u32; 4] {
	*crate::disc_usa::pick3(&FRONT_SIG, &FRONT_SIG_USA, &FRONT_SIG_JP)
}

/// The hook for the interpreted copy: an oracle host stub (called from the interpreter's step, like R&C1's frontbin player,
/// `rac1::retail::title_boot::hook_front_movies`). It answers only while RAM at `FRONT_ENTRY` holds a player head (`SPEC`
/// matches); otherwise (the boot ELF's front end or a level overlay is there) the code runs as retail. Call after every boot.
/// [b71 H] USA: the same stub at the USA copy's head (`FRONT_ENTRY_USA`; build 70 had none and the game stayed black after Quit Game).
/// [J2E] JAPAN: the stub at `FRONT_ENTRY_JP`.
pub fn hook_front(m: &mut ee_oracle::Machine) {
	m.cpu.add_host_stub(front_entry(), "rc2 front-end movie player after Quit Game", front_sig(), front_call);
}

/// The stub's own signature: the first four words of the post-Quit-Game head (the oracle compares them before `front_call`,
/// which checks the whole head).
pub(crate) const FRONT_SIG: [u32; 4] = [0x27bd_ffd0, 0x3c01_001b, 0xac26_23c8, 0xffb2_0010];
/// [b71 H] The USA copy's first four words (its `sw a2, 0x2328(at)`: the copy's data sits 0x20 below the USA ELF's 0x1b2348 there).
pub(crate) const FRONT_SIG_USA: [u32; 4] = [0x27bd_ffd0, 0x3c01_001b, 0xac26_2328, 0xffb2_0010];
/// [J2E] The JAPAN copy's first four words (`sw a2, 0x22a8(at)`: 0x20 below the JP ELF head's 0x1b22c8, as on USA).
pub(crate) const FRONT_SIG_JP: [u32; 4] = [0x27bd_ffd0, 0x3c01_001b, 0xac26_22a8, 0xffb2_0010];

/// [b58 Q1] Sets the stub bit of `FRONT_ENTRY` only while the front-end copy is the loaded program there, clears it otherwise.
/// Levels 7 / 11 / 14 / 18 / 21 / 26 have compiled code at that pc: a set bit made the oracle skip the compiled function and run it
/// interpreted [C oracle rec/mod.rs:498]. Called once per field (`host\game.rs`, `shots.rs`).
pub fn gate_front(c: &mut ee_oracle::cpu::Cpu) {
	let on = crate::front_copy::post_quit(&c.mem.ram);
	let i = ((front_entry() & 0x01ff_ffff) >> 2) as usize;
	if let Some(w) = c.stub_bits.get_mut(i >> 6) {
		if on {
			*w |= 1 << (i & 63);
		} else {
			*w &= !(1 << (i & 63));
		}
	}
}

fn front_call(c: &mut ee_oracle::cpu::Cpu) -> bool {
	reloc().matches(&c.mem, front_entry()) && crate::movie::movie_call(c)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Entry of the template copy (Aranos, level 0).
	const BASE: u32 = 0x44a310;

	/// The 59 words of the player head in Aranos (level 0, 0x44a310): the template `SPEC` was written from. It is the function the
	/// boot ELF has at 0x351140 (`movie.rs`), linked at another address (other buffers, other callees).
	const TEMPLATE: [u32; 59] = [
		0x27bdffd0, 0x3c01001b, 0xac262748, 0xffb20010, 0xffb30018, 0x0080902d,
		0x00a0982d, 0xffb00000, 0xffb10008, 0x3c04001b, 0x3c050038, 0xffb40020,
		0x0100882d, 0x0120802d, 0xffbf0028, 0x2484eb58, 0x3c01001b, 0xac27274c,
		0x0c0a91d4, 0x34a5cac0, 0x0000a02d, 0x0200202d, 0x0c0bc31c, 0x0080282d,
		0x0c046ac4, 0x00000000, 0x0040202d, 0x0c046aac, 0x24050001, 0x0240202d,
		0x0260282d, 0x0c1129f0, 0x0220302d, 0x1040000a, 0x8f8436dc, 0x3c02000d,
		0x3c06000d, 0x34429048, 0x0080282d, 0x34c69040, 0x00822021, 0x0c112900,
		0x00a63021, 0x0040a02d, 0x0c112a92, 0x00000000, 0x0280102d, 0xdfb00000,
		0xdfb10008, 0xdfb20010, 0xdfb30018, 0xdfb40020, 0xdfbf0028, 0x3c01001b,
		0xac202748, 0x3c01001b, 0xac20274c, 0x03e00008, 0x27bd0030,
	];

	/// The 59 words at `FRONT_ENTRY` after Quit Game (RAM dump `scratch_rc2_hf\hf1\fo2\dumps_quitc\ram03600.bin`, fields 3600 and
	/// 4300 the same): the ELF head with other `jal` targets.
	const FRONT: [u32; 59] = [
		0x27bdffd0, 0x3c01001b, 0xac2623c8, 0xffb20010, 0xffb30018, 0x0080902d,
		0x00a0982d, 0xffb00000, 0xffb10008, 0x3c04001b, 0x3c050038, 0xffb40020,
		0x0100882d, 0x0120802d, 0xffbf0028, 0x2484e858, 0x3c01001b, 0xac2723cc,
		0x0c09bd34, 0x34a5cac0, 0x0000a02d, 0x0200202d, 0x0c0a11e6, 0x0080282d,
		0x0c046ac4, 0x00000000, 0x0040202d, 0x0c046aac, 0x24050001, 0x0240202d,
		0x0260282d, 0x0c0d4510, 0x0220302d, 0x1040000a, 0x8f84335c, 0x3c02000d,
		0x3c06000d, 0x34429048, 0x0080282d, 0x34c69040, 0x00822021, 0x0c0d4420,
		0x00a63021, 0x0040a02d, 0x0c0d45b2, 0x00000000, 0x0280102d, 0xdfb00000,
		0xdfb10008, 0xdfb20010, 0xdfb30018, 0xdfb40020, 0xdfbf0028, 0x3c01001b,
		0xac2023c8, 0x3c01001b, 0xac2023cc, 0x03e00008, 0x27bd0030,
	];

	/// The post-Quit-Game head is a player copy the spec accepts, and the host stub's signature is its first four words.
	#[test]
	fn the_front_end_copy_after_quit_game_matches_the_spec() {
		assert_eq!(FRONT.len() as u32 * 4, LEN);
		assert_eq!(hash_of(&FRONT, FRONT_ENTRY), reloc().mhash);
		assert_eq!(FRONT_SIG, FRONT[..4]);
		let mut x = FRONT;
		x[13] ^= 0x0020_0000; // `daddu s0, t1, zero` reads another register
		assert_ne!(hash_of(&x, FRONT_ENTRY), reloc().mhash);
	}

	/// [b71 H] The 59 words at `FRONT_ENTRY_USA` after Quit Game on the USA disc (`b71\h\q1\dumps_qm\ram04300.bin`; 4700..5500 and
	/// the classic-menu run `dumps_qc` the same).
	const FRONT_USA: [u32; 59] = [
		0x27bdffd0, 0x3c01001b, 0xac262328, 0xffb20010, 0xffb30018, 0x0080902d,
		0x00a0982d, 0xffb00000, 0xffb10008, 0x3c04001b, 0x3c050038, 0xffb40020,
		0x0100882d, 0x0120802d, 0xffbf0028, 0x2484e7a0, 0x3c01001b, 0xac27232c,
		0x0c09ada4, 0x34a5cac0, 0x0000a02d, 0x0200202d, 0x0c0a00b4, 0x0080282d,
		0x0c046ac4, 0x00000000, 0x0040202d, 0x0c046aac, 0x24050001, 0x0240202d,
		0x0260282d, 0x0c0d2b90, 0x0220302d, 0x1040000a, 0x8f84333c, 0x3c02000d,
		0x3c06000d, 0x34429048, 0x0080282d, 0x34c69040, 0x00822021, 0x0c0d2aa0,
		0x00a63021, 0x0040a02d, 0x0c0d2c32, 0x00000000, 0x0280102d, 0xdfb00000,
		0xdfb10008, 0xdfb20010, 0xdfb30018, 0xdfb40020, 0xdfbf0028, 0x3c01001b,
		0xac202328, 0x3c01001b, 0xac20232c, 0x03e00008, 0x27bd0030,
	];

	/// [b71 H] The USA post-Quit-Game head is a player copy the spec accepts; each disc's stub sits at its own head.
	#[test]
	fn the_usa_front_end_copy_matches_the_spec() {
		assert_eq!(hash_of(&FRONT_USA, FRONT_ENTRY_USA), reloc().mhash);
		assert_eq!(FRONT_SIG_USA, FRONT_USA[..4]);
		assert_eq!((front_entry(), front_sig()), (FRONT_ENTRY, FRONT_SIG), "PAL unchanged");
		crate::disc_usa::tests::as_usa(|| assert_eq!((front_entry(), front_sig()), (FRONT_ENTRY_USA, FRONT_SIG_USA)));
	}

	/// [J2E] The 59 words of the JAPAN post-Quit-Game head as the JP ISO holds them (`jp_front.py`, two identical copies).
	const FRONT_JP: [u32; 59] = [
		0x27bdffd0, 0x3c01001b, 0xac2622a8, 0xffb20010, 0xffb30018, 0x0080902d,
		0x00a0982d, 0xffb00000, 0xffb10008, 0x3c04001b, 0x3c050038, 0xffb40020,
		0x0100882d, 0x0120802d, 0xffbf0028, 0x2484e760, 0x3c01001b, 0xac2722ac,
		0x0c09bd1c, 0x34a5cac0, 0x0000a02d, 0x0200202d, 0x0c0a0f74, 0x0080282d,
		0x0c046ac4, 0x00000000, 0x0040202d, 0x0c046aac, 0x24050001, 0x0240202d,
		0x0260282d, 0x0c0d390e, 0x0220302d, 0x1040000a, 0x8f8432bc, 0x3c02000d,
		0x3c06000d, 0x34429048, 0x0080282d, 0x34c69040, 0x00822021, 0x0c0d381e,
		0x00a63021, 0x0040a02d, 0x0c0d39b0, 0x00000000, 0x0280102d, 0xdfb00000,
		0xdfb10008, 0xdfb20010, 0xdfb30018, 0xdfb40020, 0xdfbf0028, 0x3c01001b,
		0xac2022a8, 0x3c01001b, 0xac2022ac, 0x03e00008, 0x27bd0030,
	];

	/// [J2E] The JAPAN post-Quit-Game head is a player copy the spec accepts; its stub sits at the JP head.
	#[test]
	fn the_jp_front_end_copy_matches_the_spec() {
		assert_eq!(hash_of(&FRONT_JP, FRONT_ENTRY_JP), reloc().mhash);
		assert_eq!(FRONT_SIG_JP, FRONT_JP[..4]);
		crate::disc_usa::tests::as_jp(|| assert_eq!((front_entry(), front_sig()), (FRONT_ENTRY_JP, FRONT_SIG_JP)));
	}

	fn hash_of(w: &[u32], base: u32) -> u64 {
		reloc().masked_hash_by(base, |a| w[((a - base) / 4) as usize])
	}

	#[test]
	fn spec_parses() {
		let r = reloc();
		assert_eq!((r.entry, r.len, r.name.as_str()), (0x44a310, LEN, "movie_player_overlay"));
		assert_eq!(r.mhash, 0x2e7a_3094_7928_c6f1);
		assert_eq!(TEMPLATE.len() as u32 * 4, LEN);
	}

	/// The template hashes to the spec's masked hash. A copy in another overlay differs in exactly the masked fields (immediates
	/// and `jal` targets): giving every masked field other bits still matches. One changed unmasked word (a different function of
	/// the same size) or a changed opcode in a masked word does not.
	#[test]
	fn template_matches_and_only_masked_fields_may_differ() {
		let r = reloc();
		assert_eq!(hash_of(&TEMPLATE, BASE), r.mhash);
		let mut moved = TEMPLATE;
		for l in SPEC.lines().filter(|l| l.starts_with("mask ")) {
			let f: Vec<u32> = l.split_whitespace().skip(1).map(|x| u32::from_str_radix(x.trim_start_matches("0x"), 16).unwrap()).collect();
			moved[(f[0] / 4) as usize] ^= f[1] & 0x5555_5555;
		}
		assert_ne!(moved, TEMPLATE, "the masks changed something");
		assert_eq!(hash_of(&moved, BASE), r.mhash, "relocated fields are ignored");
		let mut x = TEMPLATE;
		x[10] ^= 0x0100_0000; // `lui a1, 0x38` becomes another register
		assert_ne!(hash_of(&x, BASE), r.mhash, "an unmasked word changed");
		let mut y = TEMPLATE;
		y[2] ^= 0x0400_0000; // the masked `sw a2, 0x2748(at)` becomes another opcode
		assert_ne!(hash_of(&y, BASE), r.mhash, "an opcode changed");
	}
}
