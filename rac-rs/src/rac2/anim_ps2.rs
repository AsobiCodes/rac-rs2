//! [b126 Q4j] rac-rs#133 (PAL: the Megaturret Glove never deploys). The PAL anim advance (0x3210f0 on level 8; the recompiled
//! `r2sh_06` t_612 on every level) multiplies the moby's speed by 1.2f with MUL.S; the EE's Booth multiplier gives 1 ulp less than
//! IEEE round toward zero for `1.0 * 1.2f` (0x3f999999, ours 0x3f99999a), so the Megaturret's deploy sequence never reached frame 11
//! here. This exact relocatable hand runs the generated body (`anim_ps2_body.rs`, made by `b126\Q4h\mk_anim_ps2.py` from the
//! player's own crate) with `ps2_mul` (ps2_mul.rs) at its 7 MUL.S sites; everything else is the recompiled code. Changes game RAM on
//! purpose (PAL anim fractions). USA and JP have no 1.2f in their twin (notes_ps2_fpu.md): the spec cannot match there and the hand
//! is not even registered. `RAC2_PS2MUL=0` = off (the recompiled code, the old RAM).

use crate::anim_ps2_body;
use crate::ps2_mul::ps2_mul;
use ee_oracle::cpu::Cpu;
use ee_oracle::hs::EXACT;
use ee_oracle::hs_reloc::{Reloc, RelocHand};
use std::sync::OnceLock;

/// The PAL template (Q4h `mk_spec.py` over the level 8 dump: one copy, 0x3210f0). Masks: `j 0x36fff0` (0x2c8), the gp offset of
/// `lw v1,0x3498(gp)` (0x2f0), `j 0x31f470` (0x308); the zv lines are t_612's `zv_[0..5]` in order.
pub(crate) const SPEC: &str = "reloc anim_ps2 entry 0x3210f0 len 0x318
mhash 0x491c91abf2c4f503
mask 0x2c8 0x3ffffff
mask 0x2f0 0xffff
mask 0x308 0x3ffffff
zv 0 0x2c8 jt 0
zv 1 0x2c8 jt4 0
zv 2 0x2f0 simm 0
zv 3 0x2f0 word 5
zv 4 0x308 jt 0
zv 5 0x308 jt4 0
";

pub(crate) fn reloc() -> &'static Reloc {
	static R: OnceLock<Reloc> = OnceLock::new();
	R.get_or_init(|| Reloc::parse(SPEC).expect("the anim advance spec parses"))
}

/// `RAC2_PS2MUL=0`: the hand is off (A/B against the recompiled code). Any other value or unset: on.
fn env_on(v: Option<&str>) -> bool {
	v.is_none_or(|v| v.trim() != "0")
}

/// Registers the hand (lib.rs `register`, before the recompiled table is built). PAL only: USA / JP never match the template.
pub fn register() {
	if crate::disc_usa::usa() || crate::disc_usa::jp() || !env_on(std::env::var("RAC2_PS2MUL").ok().as_deref()) {
		return;
	}
	static HAND: RelocHand = RelocHand { name: "anim_ps2", reloc, est: EXACT, f: hand };
	ee_oracle::rec::register_reloc_hand(&HAND);
}

/// The compiled t_612 with the EE's MUL.S; `true` = the compiled function returned (it sets pc / icount itself, EXACT).
fn hand(c: &mut Cpu) -> bool {
	let zb = c.pc;
	let zv = reloc().zvals(&c.mem, zb);
	anim_ps2_body::body(c, zb, &zv, ps2_mul);
	true
}

#[cfg(test)]
#[path = "anim_ps2_tests.rs"]
mod tests;
