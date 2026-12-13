//! [b126 Q4j] Tests of anim_ps2.rs: the spec over the PAL code, the generated body side by side with the INTERPRETER (with
//! `fpu::mul` it is the recompiled t_612: same registers, RAM and instruction count), and the Megaturret case with `ps2_mul`.

use super::*;
use crate::anim_ps2_body::body;
use ee_oracle::fpu;
use ee_oracle::mem::Mem;

/// The anim advance's entry on PAL level 8 and its 198 code words (Q4h `spec_out.txt` from the level 8 dump `b126\Q4b\st\tab64`).
const BASE: u32 = 0x3210f0;
const WORDS: [u32; 198] = [
	0xdc820048, 0x200f0000, 0x8c990024, 0x20980000, 0x930a0042, 0x46000001, 0x930b0043, 0x3c013f80, 0x8f0e006c, 0x340dffff,
	0xc7010044, 0x0002183e, 0x000e7200, 0x44821000, 0x106000a5, 0x000e7202, 0x154b0021, 0x44831800, 0x3c043f99, 0x3484999a,
	0x44842000, 0x46041082, 0x46010018, 0x3c033f80, 0x4603105c, 0x3c043f7f, 0x93080040, 0x00021002, 0x10400097, 0x93090041,
	0xc70c0044, 0x210c0000, 0x44020800, 0x34638000, 0x44812000, 0x000b3880, 0x0062182e, 0x0044202e, 0x00641825, 0x0041202e,
	0x1c600011, 0x00f93820, 0x1c800011, 0x8ce70048, 0x0440003f, 0x00000000, 0x15ae0061, 0xe7010044, 0x03e00008, 0xa30f0060,
	0x3c043f99, 0x3484999a, 0x44842000, 0x46041902, 0x46040840, 0x3c033f80, 0x080c8456, 0x3c043f7f, 0x44810800, 0x8ce70048,
	0x46040841, 0x00000000, 0x21280000, 0x21290001, 0x154b0025, 0x8f05005c, 0x00000000, 0x00000000, 0x46030843, 0x35ef0001,
	0x90e30010, 0x00093080, 0x8ce40018, 0x00c73020, 0x00691822, 0x8cc6001c, 0x1c600005, 0x44841800, 0x20090000, 0x35ef0002,
	0x8ce6001c, 0x00000000, 0x14800003, 0x00000000, 0xc4a30000, 0x00000000, 0x46030842, 0xa30a0042, 0xa3080040, 0xa3090041,
	0xaf050058, 0xaf06005c, 0x44020800, 0x3c013f80, 0xe703004c, 0x0041082e, 0x1c20ffdb, 0xe7010044, 0x15ae002d, 0xa30f0060,
	0x03e00008, 0x00000000, 0x90e10012, 0x216a0000, 0x35ae0000, 0x00000000, 0x080c847e, 0xa301006e, 0x00000000, 0x00000000,
	0x46030843, 0x00000000, 0x21090000, 0x2108ffff, 0x8f060058, 0x35ef0001, 0x05010005, 0x8ce40018, 0x90e80010, 0x35ef0002,
	0x2108ffff, 0x00000000, 0x00082880, 0x00000000, 0x00a72820, 0x44841800, 0x14800003, 0x8ca5001c, 0xc4a30000, 0x00000000,
	0x46030842, 0xaf050058, 0xa3080040, 0xa3090041, 0x46040840, 0xaf06005c, 0x44010800, 0xe703004c, 0x0420ffe1, 0xe7010044,
	0x15ae0003, 0xa30f0060, 0x03e00008, 0x00000000, 0x154b0023, 0xa30f0060, 0x000e3403, 0x3c034180, 0x18c0001f, 0x44831800,
	0x00080900, 0x000c1100, 0x46030842, 0x46036082, 0x46000864, 0x00000000, 0x460010a4, 0x90e50010, 0x44030800, 0x44041000,
	0x00230820, 0x00441020, 0x00221822, 0x00052880, 0x1860000f, 0x00a72820, 0x94a3001e, 0x20420001, 0x18c0000b, 0x20c6ffff,
	0x00622022, 0x00231822, 0x00641825, 0x20a50004, 0x0460fff9, 0x94a3001e, 0x94a40018, 0x20050000, 0x080dbffc, 0x23060000,
	0x000e0c00, 0x000d1400, 0x1022000d, 0xa30f0060, 0x00010e02, 0x340200ff, 0x14220007, 0x00000000, 0x8f833498, 0x00181202,
	0x30630003, 0x30420003, 0x14430003, 0x00000000, 0x080c7d1c, 0x23040000, 0x03e00008, 0x00000000,
];

/// Test layout: the moby's anim record (a0), its class's sequence table ([+0x24]), the sequence (table +0x48 + 4 x seq), the
/// per-frame data (first word: the frame's duration), and the caller's return address.
const REC: u32 = 0x20_0000;
const TAB: u32 = 0x21_0000;
const SEQ: u32 = 0x22_0000;
const FRM: u32 = 0x23_0000;
const RA: u32 = 0x10_0000;
const ONE: u32 = 0x3f80_0000;

#[derive(Clone, Copy)]
struct Setup {
	/// +0x48 (speed, the MUL.S Fs) and +0x4c (the duration word the MADD reads).
	speed: u32,
	dur: u32,
	/// +0x40 / +0x41 frame and next frame, +0x42 / +0x43 sequence and wanted sequence, +0x44 the fraction.
	frame: u8,
	next: u8,
	seq: u8,
	want: u8,
	f44: u32,
	/// +0x6c: low 24 bits 0xffff = no frame event (every path ends in `jr ra`, no tail call).
	w6c: u32,
	/// The sequence's frame count (+0x10) and its common duration (+0x18; 0 = per frame from [+0x5c]).
	count: u8,
	seq_dur: u32,
}

const MEGATURRET: Setup = Setup { speed: ONE, dur: ONE, frame: 0, next: 1, seq: 1, want: 1, f44: 0, w6c: 0x7f00_ffff, count: 12, seq_dur: ONE };

fn machine(s: &Setup) -> Cpu {
	let mut c = Cpu::new(Mem::new());
	(c.mem.limit, c.mem.due, c.mem.tick) = (u64::MAX, u64::MAX, u64::MAX);
	for (i, &w) in WORDS.iter().enumerate() {
		c.mem.wr32(BASE + 4 * i as u32, w);
	}
	let m = &mut c.mem;
	m.wr32(REC + 0x24, TAB);
	m.wr32(REC + 0x48, s.speed);
	m.wr32(REC + 0x4c, s.dur);
	m.wr8(REC + 0x40, s.frame);
	m.wr8(REC + 0x41, s.next);
	m.wr8(REC + 0x42, s.seq);
	m.wr8(REC + 0x43, s.want);
	m.wr32(REC + 0x44, s.f44);
	m.wr32(REC + 0x58, FRM);
	m.wr32(REC + 0x5c, FRM + 0x10);
	m.wr32(REC + 0x6c, s.w6c);
	for k in 0..4u32 {
		m.wr32(TAB + 0x48 + 4 * k, SEQ + 0x400 * k);
		let q = SEQ + 0x400 * k;
		m.wr8(q + 0x10, s.count);
		m.wr8(q + 0x12, 0x30 + k as u8);
		m.wr32(q + 0x18, s.seq_dur);
		for i in 0..s.count as u32 {
			let f = FRM + 0x1000 * k + 0x10 * i;
			m.wr32(q + 0x1c + 4 * i, f);
			// Durations 0.5 .. 2.25 by frame (used only with seq_dur 0).
			m.wr32(f, (0.5f32 + 0.25 * (i % 8) as f32).to_bits());
		}
	}
	m.wr32(FRM, 0x3fc0_0000);
	m.wr32(FRM + 0x10, 0x3fc0_0000);
	c
}

fn enter(c: &mut Cpu) {
	c.s(4, REC as u64);
	c.s(31, RA as u64);
	c.pc = BASE;
	c.npc = BASE + 4;
}

fn run_body(c: &mut Cpu, mul: fn(u32, u32) -> u32) {
	enter(c);
	let zv = reloc().zvals(&c.mem, BASE);
	body(c, BASE, &zv, mul);
}

fn run_interp(c: &mut Cpu) {
	enter(c);
	for _ in 0..100_000 {
		if c.pc == RA {
			return;
		}
		c.step();
	}
	panic!("the interpreter never returned (pc {:#x})", c.pc);
}

fn same(a: &Cpu, b: &Cpu, what: &str) {
	assert_eq!(a.r, b.r, "{what}: GPRs");
	assert_eq!((a.hi, a.lo, a.sa), (b.hi, b.lo, b.sa), "{what}: hi / lo / sa");
	assert_eq!(a.f, b.f, "{what}: FPRs");
	assert_eq!((a.facc, a.fcr31), (b.facc, b.fcr31), "{what}: ACC / FCR31");
	assert_eq!((a.pc, a.npc, a.icount), (b.pc, b.npc, b.icount), "{what}: pc / npc / icount");
	assert!(a.mem.ram == b.mem.ram, "{what}: RAM");
	assert!(a.mem.spr == b.mem.spr, "{what}: scratchpad");
}

/// The body with `fpu::mul` against the interpreter, `ticks` calls in a row (the record carries over).
fn side_by_side(s: &Setup, ticks: usize, what: &str) {
	let (mut a, mut b) = (machine(s), machine(s));
	for t in 0..ticks {
		run_body(&mut a, fpu::mul);
		run_interp(&mut b);
		same(&a, &b, &format!("{what} tick {t}"));
		assert_eq!(a.pc, RA, "{what} tick {t}: returned through ra");
	}
}

#[test]
fn anim_ps2_spec_matches_the_pal_code() {
	let r = reloc();
	assert_eq!((r.entry, r.len, r.mhash), (BASE, 0x318, 0x491c_91ab_f2c4_f503));
	assert_eq!(WORDS.len() * 4, r.len as usize);
	let rd = |base: u32| move |a: u32| WORDS[((a - base) / 4) as usize];
	assert_eq!(r.masked_hash_by(BASE, rd(BASE)), r.mhash, "the template");
	assert_eq!(&r.zvals_by(BASE, rd(BASE))[..6], &[0x36fff0, 0x36fff4, 0x3498, 0x5_8f83_3498, 0x31f470, 0x31f474]);
	// Another level's copy: the j targets and the gp offset are masked (the same words hash the same at any base).
	assert_eq!(r.masked_hash_by(0x33_0000, rd(0x33_0000)), r.mhash);
	// Without the 1.2f (`ori a0,a0,0x999a`, as USA / JP have none) the template does not match.
	let mut w = WORDS;
	assert_eq!(w[19], 0x3484_999a);
	w[19] = 0x3484_0000;
	assert_ne!(r.masked_hash_by(BASE, |a| w[((a - BASE) / 4) as usize]), r.mhash);
	assert!(ee_oracle::rec::reloc_span_fits(0x318, r.len, false, true));
	// The level 8 dump of the research (when present): the spec matches its copy.
	match std::fs::read("./scratch_rc2_b42/b126/Q4b/st/tab64/eeMemory.bin") {
		Ok(ram) => {
			let mut m = Mem::new();
			let n = ram.len().min(m.ram.len());
			m.ram[..n].copy_from_slice(&ram[..n]);
			assert!(r.matches(&m, BASE), "the dump's copy");
			assert!(!r.matches(&m, BASE + 4));
		}
		Err(_) => eprintln!("research dump b126/Q4b/st/tab64/eeMemory.bin not present: skipped"),
	}
}

#[test]
fn anim_ps2_env_switch() {
	assert!(env_on(None));
	assert!(env_on(Some("1")));
	assert!(!env_on(Some("0")));
	assert!(!env_on(Some(" 0 ")));
}

/// With `fpu::mul` the generated body IS the recompiled t_612: the interpreter agrees on every path (forward wraps, snaps near
/// 1.0, several frames per call, backward play, a sequence change, per-frame durations, the early exits).
#[test]
fn anim_ps2_body_equals_the_interpreter() {
	let f = |x: f32| x.to_bits();
	let base = MEGATURRET;
	let cases: [(&str, Setup); 10] = [
		("megaturret", base),
		("slow", Setup { speed: f(0.37), ..base }),
		("fast wraps", Setup { speed: f(2.9), count: 5, ..base }),
		("near one", Setup { f44: f(0.16), ..base }),
		("per-frame durations", Setup { seq_dur: 0, dur: f(1.5), speed: f(0.8), ..base }),
		("backward", Setup { speed: f(-0.6), frame: 3, next: 4, f44: f(0.2), ..base }),
		("backward per-frame", Setup { speed: f(-1.7), seq_dur: 0, frame: 2, next: 3, ..base }),
		("sequence change", Setup { seq: 1, want: 2, f44: f(0.4), ..base }),
		("speed zero", Setup { speed: 0, ..base }),
		("duration word zero", Setup { dur: 0, ..base }),
	];
	for (what, s) in cases.iter() {
		side_by_side(s, 40, what);
	}
}

/// sim.py `replay`'s value: the deploy check reads frame times 16 + 8 x frame; the first call (0 = t232) at >= 6.5 (frame 11).
fn first_deploy(mul: fn(u32, u32) -> u32) -> Option<usize> {
	let mut c = machine(&MEGATURRET);
	for t in 0..60 {
		run_body(&mut c, mul);
		assert_eq!(c.pc, RA);
		let (fr, nx) = (c.mem.rd8(REC + 0x40) as usize, c.mem.rd8(REC + 0x41) as usize);
		let x = f32::from_bits(c.mem.rd32(REC + 0x44)) as f64;
		let (tf, tn) = ((16 + 8 * fr) as f64, (16 + 8 * nx) as f64);
		let v = if nx < fr { tf / 16.0 + x } else { (tf * (1.0 - x) + tn * x) / 16.0 };
		if v >= 6.5 {
			return Some(t);
		}
	}
	None
}

/// rac-rs#133: the PAL Megaturret's deploy sequence (c1367 seq 1, 12 frames, durations 1.0) reaches frame 11 at t241 with the EE's
/// MUL.S, never with IEEE round toward zero.
#[test]
fn anim_ps2_megaturret_reaches_frame_11() {
	assert_eq!(first_deploy(ps2_mul), Some(9), "PS2 multiply: t241");
	assert_eq!(first_deploy(fpu::mul), None, "fpu::mul never deploys");
}
