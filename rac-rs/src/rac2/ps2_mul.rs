//! [b126 Q4h] The PS2 EE's MUL.S (rac-rs#133, the PAL Megaturret never deploys). Own port of Q4f's model `b126\Q4f\sim.py` [C]: the EE
//! multiplier (radix-4 Booth, reduced partial-product array, the low 15 columns of the final sum / carry pair dropped) takes bit 15 of the
//! 48-bit mantissa product from that reduced array; a difference there is a borrow from the exact product, so the result is 1 ulp LOWER
//! than IEEE round toward zero (our `fpu::mul`) in ~0.11 % of cases, never higher. The Booth digits come from Ft (the 2nd operand):
//! `1.0 * 1.2f` = 0x3f999999 on the PS2, 0x3f99999a with `fpu::mul`; `1.2f * 1.0` is equal. Facts: `notes_ps2_fpu.md`.

const M32: u64 = 0xffff_ffff;
const MANT: u32 = 0x7f_ffff; // the 23 mantissa bits of a float (a mask, not an address)

/// 3:2 carry-save adder on 32-bit vectors.
fn csa(x: u64, y: u64, z: u64) -> (u64, u64) {
	(x ^ y ^ z, (((x & y) | (x & z) | (y & z)) << 1) & M32)
}

/// Radix-4 Booth partial product `i` of `a * b` (32 bits wide) and its separate +1 for a negative digit.
fn booth_digit(a: u64, b: u64, i: u32) -> (u64, u64) {
	let trip = ((b << 1) >> (2 * i)) & 7;
	let mag = [0u64, 1, 1, 2, 2, 1, 1, 0][trip as usize];
	if mag == 0 {
		return (0, 0);
	}
	let v = (a * mag) << (2 * i);
	if (4..=6).contains(&trip) {
		return ((v ^ ((M32 << (2 * i)) & M32)) & M32, 1 << (2 * i));
	}
	(v & M32, 0)
}

/// The EE multiplier's 48-bit mantissa product of two 24-bit mantissas (b = Ft's: the Booth digits).
fn mant_product(a: u64, b: u64) -> u64 {
	let full = a * b;
	let mut v = [0u64; 8];
	let mut n = [0u64; 8];
	for i in 0..8 {
		(v[i], n[i]) = booth_digit(a, b, i as u32);
	}
	let (s0, c0) = csa(v[1], v[2], v[3]);
	let (s1, mut c1) = csa(v[4] & !0x7ff & M32, v[5] & !0xfff & M32, v[6]);
	c1 |= n[6] | (v[5] & 0x800);
	let v7 = v[7] | (((v[5] & 0x400) + n[5]) & M32);
	let (s2, c2) = csa(v[0], s0, c0);
	let (s3, c3) = csa(v7, s1, c1);
	let (s4, c4) = csa(c2, s3, c3);
	let (s5, c5) = csa(s2, s4, c4);
	let c5 = (c5 + n[7]) & M32;
	let low = ((s5 & !0x7fff) + (c5 & !0x7fff)) & M32;
	full - ((low ^ full) & 0x8000)
}

/// MUL.S on the EE: `fs * ft` (bit patterns). A zero-exponent operand gives a signed zero, overflow sign | 0x7fffffff, underflow a
/// signed zero (the PS2's FPU has no infinities, NaNs or denormals).
pub fn ps2_mul(fs: u32, ft: u32) -> u32 {
	let sign = (fs ^ ft) & 0x8000_0000;
	let (ex, ey) = ((fs >> 23) & 0xff, (ft >> 23) & 0xff);
	if ex == 0 || ey == 0 {
		return sign;
	}
	let mut e = ex as i32 + ey as i32 - 127;
	let mut m = mant_product(((fs & MANT) | 0x80_0000) as u64, ((ft & MANT) | 0x80_0000) as u64) >> 23;
	if m > 0xff_ffff {
		m >>= 1;
		e += 1;
	}
	if e > 255 {
		return sign | 0x7fff_ffff;
	}
	if e < 1 {
		return sign;
	}
	sign | ((e as u32) << 23) | (m as u32 & MANT)
}

#[cfg(test)]
mod tests {
	use super::*;
	use ee_oracle::fpu;

	/// (Fs, Ft, PS2, IEEE chop) from b126\Q4f\sim.py (`mk_cases.py`, seed 1261): 48 equal rows, 48 that differ, 7 edge rows.
	pub(crate) const CASES: [(u32, u32, u32, u32); 103] = [
		(0x33cf6e58, 0x3b80f362, 0x2fd0f8c2, 0x2fd0f8c2),
		(0x271768fb, 0x3bb04e67, 0x23508d16, 0x23508d16),
		(0x33e996b4, 0x28cb16a3, 0x1d394f28, 0x1d394f28),
		(0x24eba4c6, 0x2eed6df4, 0x145a8cc1, 0x145a8cc1),
		(0xb515cab0, 0xb8f65d50, 0x2e90275e, 0x2e90275e),
		(0xa596ce0f, 0xb9ac4680, 0x1fcaf7f3, 0x1fcaf7f3),
		(0xaf1ae113, 0x2087a362, 0x90241f13, 0x90241f13),
		(0x2de3255a, 0x3907ea60, 0x2771314f, 0x2771314f),
		(0x385ea905, 0x3daef13e, 0x369828b4, 0x369828b4),
		(0x2bf755c1, 0x27e11783, 0x14597915, 0x14597915),
		(0xabb07f1a, 0xaad857b6, 0x171527b6, 0x171527b6),
		(0xb890f4e7, 0xa99cdcf5, 0x22b1a4b3, 0x22b1a4b3),
		(0x38172325, 0x2a36d205, 0x22d7ddf4, 0x22d7ddf4),
		(0x211b7658, 0x22cc86ef, 0x0478687e, 0x0478687e),
		(0xbed4d0ea, 0xb386148a, 0x32deecdb, 0x32deecdb),
		(0x396301cb, 0x2aebe922, 0x24d13160, 0x24d13160),
		(0x2e0ca491, 0x2e5fb89e, 0x1cf5d18e, 0x1cf5d18e),
		(0xa4d1e481, 0xa17a9f54, 0x06cd7bc7, 0x06cd7bc7),
		(0xa618376d, 0x2366c1f9, 0x8a093521, 0x8a093521),
		(0xac8bbf81, 0x2268e159, 0x8f7e4121, 0x8f7e4121),
		(0xa5e03740, 0x36793cb3, 0x9cda4ae6, 0x9cda4ae6),
		(0xb642ce9f, 0xa6c666ed, 0x1d96fa21, 0x1d96fa21),
		(0x2b35c15c, 0xa1c56490, 0x8d8c2531, 0x8d8c2531),
		(0x3096d694, 0xbfaf9e71, 0xb0cef414, 0xb0cef414),
		(0xbe5e81cd, 0xb7714a67, 0x3651b8dd, 0x3651b8dd),
		(0x31ecbad1, 0x28d16774, 0x1b41a42f, 0x1b41a42f),
		(0x22ea3444, 0xb4e4f0ba, 0x985172c7, 0x985172c7),
		(0x2561a69f, 0xa1a3d49f, 0x87906881, 0x87906881),
		(0xb1909906, 0x26b93e19, 0x98d14351, 0x98d14351),
		(0xa950e5fd, 0xb3b2facc, 0x1d920c90, 0x1d920c90),
		(0xbb4d0028, 0x34d2eb13, 0xb0a8e65f, 0xb0a8e65f),
		(0xa122186a, 0x3bd1447c, 0x9d84814b, 0x9d84814b),
		(0x3b396b46, 0x21fa7b18, 0x1db56bea, 0x1db56bea),
		(0xa61492a6, 0xb86388d5, 0x1f040d72, 0x1f040d72),
		(0x321bb41c, 0xabc4b263, 0x9e6f44c9, 0x9e6f44c9),
		(0x2ec5326f, 0xa7b33811, 0x970a0d73, 0x970a0d73),
		(0xbe245357, 0x3903547e, 0xb7a899c3, 0xb7a899c3),
		(0xb3afe78d, 0x22688ed4, 0x969fcbfb, 0x969fcbfb),
		(0x29401c0d, 0xbffa2fe5, 0xa9bbbf55, 0xa9bbbf55),
		(0xaaba9040, 0x35a57cd8, 0xa0f133e9, 0xa0f133e9),
		(0x3c1409ee, 0xb720c968, 0xb3b9f559, 0xb3b9f559),
		(0xb21f3576, 0xadeff49e, 0x20953b0a, 0x20953b0a),
		(0x3833cc43, 0xae79122d, 0xa72eee71, 0xa72eee71),
		(0x2befb7d0, 0xb3f3e69e, 0xa064636d, 0xa064636d),
		(0xad4e2385, 0xacc45a39, 0x1a9e1bd8, 0x1a9e1bd8),
		(0xb04b13db, 0xafb18341, 0x208cd0d9, 0x208cd0d9),
		(0x2ee21133, 0x3b974d94, 0x2b059ca6, 0x2b059ca6),
		(0x388f2863, 0xa9de1660, 0xa2f86312, 0xa2f86312),
		(0x3ea7b088, 0xa38c8c07, 0xa2b82086, 0xa2b82087),
		(0x3f40aca4, 0xbb174850, 0xbae3b882, 0xbae3b883),
		(0x3a4922a9, 0x291d5630, 0x23f73bf1, 0x23f73bf2),
		(0xa2c6a73c, 0x3c04f574, 0x9f4e5965, 0x9f4e5966),
		(0x37ae8e54, 0x2406e819, 0x1c37f983, 0x1c37f984),
		(0xaf7a5c8d, 0xb82f04ae, 0x282b29d7, 0x282b29d8),
		(0xba202ff6, 0xa5448648, 0x1ff5f17c, 0x1ff5f17d),
		(0x2d16e490, 0x24a96860, 0x1247b4d0, 0x1247b4d1),
		(0xaccc81e8, 0x3606877c, 0xa356f075, 0xa356f076),
		(0x37822189, 0x300ffa57, 0x28125ff8, 0x28125ff9),
		(0xba8bcd92, 0x2116c3d6, 0x9c24aacb, 0x9c24aacc),
		(0xa2316f15, 0xa28ce833, 0x0543535e, 0x0543535f),
		(0xb94a7877, 0x2175fa24, 0x9b428b1f, 0x9b428b20),
		(0xb4ac8dba, 0xae4cf15e, 0x238a23a0, 0x238a23a1),
		(0xaea0f688, 0xb82de361, 0x275aab22, 0x275aab23),
		(0xb2048b8e, 0xa6e6e933, 0x196f1c3d, 0x196f1c3e),
		(0x2a3b2c54, 0x2ff0f2cf, 0x1ab02b15, 0x1ab02b16),
		(0xa6883cca, 0xb36222ae, 0x1a70b03d, 0x1a70b03e),
		(0xa88f5f9d, 0x35890d66, 0x9e998357, 0x9e998358),
		(0x36f54844, 0x39017365, 0x30780ff4, 0x30780ff5),
		(0x3be5b77b, 0x2a47c573, 0x26b342cd, 0x26b342ce),
		(0x2298d3e6, 0xbe0fb66b, 0xa12b9687, 0xa12b9688),
		(0xafb05a02, 0xab9cb290, 0x1bd7e3b5, 0x1bd7e3b6),
		(0xb4cfe94c, 0xa109f2f6, 0x16601257, 0x16601258),
		(0x38959229, 0xb4826b07, 0xad986581, 0xad986582),
		(0xa1d3484f, 0x3d90c14d, 0x9feef06a, 0x9feef06b),
		(0xb48aeda6, 0x24ab220d, 0x99b9be70, 0x99b9be71),
		(0xa99a3d52, 0x3a57bcc9, 0xa481fb3d, 0xa481fb3e),
		(0x372db9c0, 0xb451fce5, 0xac0e8043, 0xac0e8044),
		(0x3b4da3c7, 0x2f05da2d, 0x2ad70aaf, 0x2ad70ab0),
		(0xa77fe42c, 0x23279074, 0x8b277e3c, 0x8b277e3d),
		(0xb79542a3, 0xa1917442, 0x19a99d0d, 0x19a99d0e),
		(0xb9f532fd, 0x2f7586d1, 0xa9eb2aec, 0xa9eb2aed),
		(0x25c2ad64, 0x3a5f4dd6, 0x20a9d03a, 0x20a9d03b),
		(0xb53fd682, 0xbc88584d, 0x324c5840, 0x324c5841),
		(0x2ab51bac, 0xad8ab114, 0x98c43c61, 0x98c43c62),
		(0xaf7bf749, 0xaaf822e2, 0x1af439e3, 0x1af439e4),
		(0x228e8874, 0xb3210556, 0x96334d92, 0x96334d93),
		(0x24adee36, 0xb69e9cb8, 0x9bd786fe, 0x9bd786ff),
		(0xa85a48c3, 0xba56b525, 0x23371347, 0x23371348),
		(0xa4bae38f, 0x3f900cc1, 0xa4d2529f, 0xa4d252a0),
		(0xadabc201, 0x275e3a2a, 0x95951942, 0x95951943),
		(0xa9a50bdc, 0x26f3bb9f, 0x911d2337, 0x911d2338),
		(0xaa53b2a3, 0xaa9698dc, 0x15791226, 0x15791227),
		(0x3627e335, 0x2108c899, 0x17b36883, 0x17b36884),
		(0xa494fbf2, 0xba190c13, 0x1f322334, 0x1f322335),
		(0x3793ff78, 0x243d43a7, 0x1c5ad56f, 0x1c5ad570),
		(0xaa4fc92d, 0x379543b9, 0xa2724e1d, 0xa2724e1e),
		(0x00000000, 0x3f800000, 0x00000000, 0x00000000),
		(0x80000000, 0x3f800000, 0x80000000, 0x80000000),
		(0x00400000, 0x3f800000, 0x00000000, 0x00000000),
		(0x7f7fffff, 0x40000000, 0x7fffffff, 0x7f7fffff),
		(0x00800000, 0x00800000, 0x00000000, 0x00000000),
		(0x7fffffff, 0x3f800000, 0x7fffffff, 0x7f7fffff),
		(0xff800000, 0x3f000000, 0xff000000, 0xff000000),
	];

	#[test]
	fn ps2_mul_one_times_1_2() {
		assert_eq!(ps2_mul(0x3f80_0000, 0x3f99_999a), 0x3f99_9999);
		assert_eq!(fpu::mul(0x3f80_0000, 0x3f99_999a), 0x3f99_999a);
	}

	#[test]
	fn ps2_mul_swapped_and_exact() {
		assert_eq!(ps2_mul(0x3f99_999a, 0x3f80_0000), 0x3f99_999a);
		assert_eq!(ps2_mul(0x3f99_999a, 0x3f80_0000), fpu::mul(0x3f99_999a, 0x3f80_0000));
		for x in [0x3f80_0000u32, 0x3f99_999a, 0x4049_0fdb, 0xbf12_3456, 0x3f7f_fff4] {
			assert_eq!(ps2_mul(x, 0x3f80_0000), x, "{x:08x} * 1.0");
		}
		assert_eq!(ps2_mul(0x4000_0000, 0x4040_0000), 0x40c0_0000);
		assert_eq!(ps2_mul(0x3fc0_0000, 0x3fc0_0000), 0x4010_0000);
		assert_eq!(ps2_mul(0xbf80_0000, 0x4049_0fdb), 0xc049_0fda);
	}

	/// Q4f's model and this port agree on every row; where the model says the PS2 differs, it is 1 ulp under `fpu::mul`.
	#[test]
	fn ps2_mul_matches_the_model_table() {
		for (k, &(x, y, p, q)) in CASES.iter().enumerate() {
			assert_eq!(ps2_mul(x, y), p, "row {k}: {x:08x} * {y:08x}");
			if k < 96 {
				assert_eq!(fpu::mul(x, y), q, "row {k}: fpu::mul {x:08x} * {y:08x}");
				assert!(p == q || q - p == 1, "row {k}");
			}
		}
	}

	/// One call of the anim advance path A for durations 1.0 (sim.py `advance`).
	fn advance(f44: u32, mul: fn(u32, u32) -> u32) -> (u32, u32) {
		const ONE: u32 = 0x3f80_0000;
		let f2 = mul(ONE, 0x3f99_999a);
		let acc = fpu::add(0, f44);
		let mut f1 = fpu::add(acc, mul(f2, ONE));
		let mut adv = 0;
		if (0x3f7f_0000..=0x3f80_8000).contains(&f1) {
			f1 = mul(fpu::sub(ONE, ONE), ONE);
			adv += 1;
		}
		while f1 >> 31 == 0 && f1 > ONE {
			f1 = mul(fpu::sub(f1, ONE), ONE);
			adv += 1;
		}
		(f1, adv)
	}

	/// sim.py `replay`: the Megaturret's 12-frame sequence (times 16..104); the first tick (0 = t232) whose value reaches 6.5 (frame 11).
	fn first_deploy(mul: fn(u32, u32) -> u32) -> Option<usize> {
		let (mut f44, mut fr, mut nx) = (0u32, 0usize, 1usize);
		for t in 0..60 {
			let (f, adv) = advance(f44, mul);
			f44 = f;
			for _ in 0..adv {
				fr = nx;
				nx = (nx + 1) % 12;
			}
			let (tf, tn, x) = ((16 + 8 * fr) as f64, (16 + 8 * nx) as f64, f32::from_bits(f44) as f64);
			let v = if nx < fr { tf / 16.0 + x } else { (tf * (1.0 - x) + tn * x) / 16.0 };
			if v >= 6.5 {
				return Some(t);
			}
		}
		None
	}

	#[test]
	fn ps2_mul_megaturret_replay_reaches_frame_11() {
		assert_eq!(first_deploy(ps2_mul), Some(9), "PS2 multiply: t241");
		assert_eq!(first_deploy(fpu::mul), None, "IEEE chop never deploys");
	}
}
