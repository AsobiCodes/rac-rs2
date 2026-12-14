//! [b70 U2 part 4] Tests of the USA address layer (`disc_usa`): (a) every address-sized hex literal of the pack goes through
//! `va` / `level_addr` or is a verdict of the generated NOT_ADDR list (the rule of b70/u2/left.py); (b) with both disc images
//! present, the movie player's code words and the level word load of each disc's boot ELF match the pack's constants.
use super::disc_usa_map as map;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// [b71 A] `code` as lines with comments and string / char literals blanked (quotes included; the line count and the chars per
/// line kept). Escapes, raw strings (`r#".."#`), nested block comments and strings over several lines are handled (b70's
/// per-line strip lost the brace balance on a raw JSON string, so a test module's end was misread).
fn strip_lines(code: &str) -> Vec<String> {
	let c: Vec<char> = code.chars().collect();
	let word = |k: usize| c[k].is_alphanumeric() || c[k] == '_';
	let starts = |k: usize| k == 0 || !word(k - 1);
	let mut out = String::with_capacity(code.len());
	let blank = |out: &mut String, from: usize, to: usize| out.extend(c[from..to.min(c.len())].iter().map(|&x| if x == '\n' { '\n' } else { ' ' }));
	let mut i = 0;
	while i < c.len() {
		let next = c.get(i + 1).copied();
		let end = if c[i] == '/' && next == Some('/') {
			(i..c.len()).find(|&k| c[k] == '\n').unwrap_or(c.len())
		} else if c[i] == '/' && next == Some('*') {
			let (mut k, mut depth) = (i, 0);
			while k < c.len() {
				if c[k] == '/' && c.get(k + 1) == Some(&'*') {
					depth += 1;
					k += 2;
				} else if c[k] == '*' && c.get(k + 1) == Some(&'/') {
					depth -= 1;
					k += 2;
					if depth == 0 {
						break;
					}
				} else {
					k += 1;
				}
			}
			k
		} else if c[i] == 'r' && (starts(i) || (c[i - 1] == 'b' && starts(i - 1))) && {
			let h = (i + 1..c.len()).take_while(|&k| c[k] == '#').count();
			c.get(i + 1 + h) == Some(&'"')
		} {
			let h = (i + 1..c.len()).take_while(|&k| c[k] == '#').count();
			let close: Vec<char> = std::iter::once('"').chain(std::iter::repeat('#').take(h)).collect();
			let body = i + 2 + h;
			(body..c.len()).find(|&k| c[k..].starts_with(&close)).map_or(c.len(), |k| k + close.len())
		} else if c[i] == '"' {
			let mut k = i + 1;
			while k < c.len() && c[k] != '"' {
				k += if c[k] == '\\' { 2 } else { 1 };
			}
			k + 1
		} else if c[i] == '\'' && next == Some('\\') {
			(i + 3..c.len()).find(|&k| c[k] == '\'').map_or(c.len(), |k| k + 1)
		} else if c[i] == '\'' && c.get(i + 2) == Some(&'\'') {
			i + 3
		} else {
			out.push(c[i]);
			i += 1;
			continue;
		};
		blank(&mut out, i, end);
		i = end.max(i + 1);
	}
	let mut v: Vec<String> = out.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
	v.truncate(code.lines().count());
	v
}

fn depth_of(s: &str, open: &[char], close: &[char]) -> i32 {
	s.chars().map(|c| open.contains(&c) as i32 - close.contains(&c) as i32).sum()
}

/// Line indices inside `#[cfg(test)]` items (`lines` stripped by `strip_lines`).
fn test_lines(lines: &[String]) -> std::collections::HashSet<usize> {
	let mut bad = std::collections::HashSet::new();
	let mut i = 0;
	while i < lines.len() {
		if lines[i].contains("#[cfg(test)]") {
			let (mut j, mut depth, mut opened) = (i + 1, 0, false);
			while j < lines.len() {
				let s = &lines[j];
				depth += depth_of(s, &['{'], &['}']);
				opened |= s.contains('{');
				bad.insert(j);
				if (opened && depth <= 0) || (!opened && s.trim_end().ends_with(';')) {
					break;
				}
				j += 1;
			}
			bad.insert(i);
			i = j;
		}
		i += 1;
	}
	bad
}

/// Line indices of `const` / `static` items (multi-line tables included).
fn item_lines(lines: &[String]) -> std::collections::HashSet<usize> {
	item_spans(lines).iter().enumerate().filter_map(|(i, n)| n.is_some().then_some(i)).collect()
}

/// [b71 A] Per line: the name of the `const` / `static` item it belongs to (multi-line tables included).
fn item_spans(lines: &[String]) -> Vec<Option<String>> {
	let mut out = vec![None; lines.len()];
	let mut i = 0;
	while i < lines.len() {
		let t = lines[i].trim_start();
		let t = t.strip_prefix("pub(crate) ").or_else(|| t.strip_prefix("pub(super) ")).or_else(|| t.strip_prefix("pub ")).unwrap_or(t);
		let rest = t.strip_prefix("const ").or_else(|| t.strip_prefix("static "));
		if let Some(r) = rest.filter(|r| r.starts_with(|c: char| c.is_ascii_uppercase())) {
			let name: String = r.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
			let mut j = i;
			let mut depth = 0;
			while j < lines.len() {
				let u = &lines[j];
				depth += depth_of(u,&['[', '{', '('], &[']', '}', ')']);
				out[j] = Some(name.clone());
				if depth <= 0 && u.trim_end().ends_with(';') {
					break;
				}
				j += 1;
			}
			i = j;
		}
		i += 1;
	}
	out
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
	let mut ents: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
	ents.sort();
	for p in ents {
		if p.is_dir() {
			rs_files(&p, out);
		} else if p.extension().map_or(false, |e| e == "rs") {
			out.push(p);
		}
	}
}

/// Hex literals (value, start byte) of a stripped line.
fn hex_literals(s: &str) -> Vec<(u64, usize)> {
	let b = s.as_bytes();
	let mut out = Vec::new();
	let mut i = 0;
	while i + 2 < b.len() {
		let word_before = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
		if b[i] == b'0' && b[i + 1] == b'x' && !word_before {
			let mut j = i + 2;
			while j < b.len() && (b[j].is_ascii_hexdigit() || b[j] == b'_') {
				j += 1;
			}
			let digits: String = s[i + 2..j].chars().filter(|c| *c != '_').collect();
			if let Ok(v) = u64::from_str_radix(&digits, 16) {
				out.push((v, i));
			}
			i = j;
		} else {
			i += 1;
		}
	}
	out
}

/// Is the literal after `pre` the argument of `va(` / `va_level(` (or the level argument of `va_level(x, `)?
fn routed(pre: &str) -> bool {
	if pre.ends_with("disc_usa::va(") || pre.ends_with("disc_usa::va_known(") || pre.ends_with("va_level(") {
		return true;
	}
	pre.rfind("va_level(").map_or(false, |k| {
		let rest = &pre[k + "va_level(".len()..];
		!rest.contains('(') && !rest.contains(')') && rest.trim_end().ends_with(',')
	})
}

#[test]
fn every_address_literal_is_routed_or_not_an_address() {
	let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/rac2"));
	let not: std::collections::HashSet<u64> = map::NOT_ADDR.iter().map(|&v| v as u64).collect();
	let mut files = Vec::new();
	rs_files(root, &mut files);
	let (mut bad, mut seen) = (Vec::new(), 0);
	for p in &files {
		let name = p.file_name().unwrap().to_string_lossy().to_string();
		if name.contains("test") || name.starts_with("disc_usa") || name == "boot.rs" || name == "video60.rs" {
			continue;
		}
		let text = std::fs::read_to_string(p).unwrap();
		let lines: Vec<&str> = text.lines().collect();
		let st = strip_lines(&text);
		let (tests, items) = (test_lines(&st), item_lines(&st));
		seen += 1;
		for (i, l) in lines.iter().enumerate() {
			if tests.contains(&i) || items.contains(&i) {
				continue;
			}
			let s = &st[i];
			let t = s.trim_start();
			if t.starts_with("use ") || t.starts_with("mod ") || t.starts_with('#') || t.starts_with("//") {
				continue;
			}
			for (v, at) in hex_literals(&s) {
				if !(0x10_0000..0x200_0000).contains(&v) || not.contains(&v) || routed(&s[..at]) {
					continue;
				}
				bad.push(format!("{}:{} 0x{v:x}  {}", p.strip_prefix(root).unwrap().display(), i + 1, l.trim()));
			}
		}
	}
	assert!(seen > 100, "scanned {seen} files: the source folder was not found");
	assert!(bad.is_empty(), "{} unrouted address literal(s): wrap them in crate::disc_usa::va(..) or add a notaddr verdict (b70/u2/verdicts.tsv):\n{}", bad.len(), bad.join("\n"));
}

/// The boot ELF of a disc image as (RAM image, executable ranges), or None when the image is absent.
fn boot_elf(env: &str, default: &str, boot: &str) -> Option<(Vec<u8>, Vec<(usize, usize)>)> {
	let path = std::env::var(env).unwrap_or_else(|_| default.to_string());
	let mut iso = std::fs::File::open(&path).ok()?;
	let (lba, size) = ee_oracle::cold::iso_find(&mut iso, &format!("{boot};1")).unwrap_or_else(|| panic!("{boot} not in {path}"));
	let mut elf = vec![0u8; size as usize];
	iso.seek(SeekFrom::Start(lba as u64 * 2048)).unwrap();
	iso.read_exact(&mut elf).unwrap();
	let u32at = |o: usize| u32::from_le_bytes(elf[o..o + 4].try_into().unwrap()) as usize;
	let (ph, phn) = (u32at(28), u16::from_le_bytes(elf[44..46].try_into().unwrap()) as usize);
	let mut ram = vec![0u8; 0x200_0000];
	let mut exec = Vec::new();
	for i in 0..phn {
		let o = ph + 32 * i;
		let (ty, off, va, fsz, flags) = (u32at(o), u32at(o + 4), u32at(o + 8), u32at(o + 16), u32at(o + 24));
		if ty == 1 {
			ram[va..va + fsz].copy_from_slice(&elf[off..off + fsz]);
			if flags & 1 != 0 {
				exec.push((va, va + fsz));
			}
		}
	}
	Some((ram, exec))
}

fn fnv(ram: &[u8], lo: u32, hi: u32) -> u64 {
	(lo..hi).step_by(4).fold(0xcbf2_9ce4_8422_2325u64, |h, a| {
		let w = u32::from_le_bytes(ram[a as usize..a as usize + 4].try_into().unwrap());
		(h ^ w as u64).wrapping_mul(0x100_0000_01b3)
	})
}

/// `lui rt, hi` and a memory op with offset `lo` both occur in the executable segments (the level word `hi:lo`).
fn has_word_load(ram: &[u8], exec: &[(usize, usize)], addr: u32) -> bool {
	let (hi, lo) = ((addr + 0x8000) >> 16, addr & 0xffff);
	let (mut lui, mut mem) = (false, false);
	for &(a, b) in exec {
		for o in (a..b).step_by(4) {
			let w = u32::from_le_bytes(ram[o..o + 4].try_into().unwrap());
			lui |= w >> 26 == 0x0f && w & 0xffff == hi;
			mem |= w >> 26 >= 0x20 && w & 0xffff == lo;
		}
	}
	lui && mem
}

#[test]
fn level_word_maps_between_discs() {
	assert_eq!(super::disc_usa::map_in(super::disc_usa::SCOPE_BOOT, 0x1a7a78), 0x1a79f8);
}

#[test]
fn movie_player_on_both_discs() {
	use super::movie::{END, END_USA, ENTRY, ENTRY_USA, HASH, HASH_USA};
	let pal = boot_elf("RAC2_PAL_ISO", "./Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It)\\Ratchet & Clank 2 (Europe, Australia) (En,Fr,De,Es,It).iso", "SCES_516.07");
	let usa = boot_elf("RAC2_USA_ISO", "./rac2\\usa\\disc\\Ratchet & Clank - Going Commando (USA) (v2.00).iso", "SCUS_972.68");
	if pal.is_none() {
		println!("skipped: no PAL ISO");
	}
	if usa.is_none() {
		println!("skipped: no USA ISO");
	}
	if let Some((ram, exec)) = pal {
		assert_eq!(fnv(&ram, ENTRY, END), HASH, "PAL movie player words");
		assert!(has_word_load(&ram, &exec, 0x1a7a78), "PAL boot ELF has no load of the level word 0x1a7a78");
	}
	if let Some((ram, exec)) = usa {
		assert_eq!(fnv(&ram, ENTRY_USA, END_USA), HASH_USA, "USA movie player words");
		assert!(has_word_load(&ram, &exec, 0x1a79f8), "USA boot ELF has no load of the level word 0x1a79f8");
	}
}

// ---- [b71 A, review A M2] named address constants: every use goes through a routing call ----
// Rules (b71/a/const_scan2.py, the same scan in Python): an address constant is an integer `const` / `static` whose value holds a
// hex literal in 0x100000..0x2000000 that is not a NOT_ADDR verdict, or names another address constant of its module. A use is the
// name (bare, imported by `use`, or through a module path) outside comments, strings, `use` lines and `#[cfg(test)]` items; it is
// routed inside the parentheses of `va(` / `va_level(` / `map_in(` / `pick(`. Uses inside another address constant's definition are
// that constant's own check. A bare name resolves to its file's item of that name first, then to a `use` import, then to a glob.

use std::collections::{HashMap, HashSet};

/// Named address constants used outside `va` on purpose: (file under src/rac2, NAME, reason). A row that
/// matches nothing is no error (other packages edit these files).
const ALLOW: &[(&str, &str, &str)] = &[
	("modern_ship_model.rs", "TEX", "[b157] a texture key base of the host texture table, not a RAM address"),
	("upgrade/induction.rs", "TEX_BASE", "[b157] a texture key of the host texture table, not a RAM address"),
	("upgrade/induction.rs", "TEX_UPGRADED", "[b157] same key space as TEX_BASE"),
	("upgrade/models.rs", "CLASS_KEYS", "[b157] a texture key space of the host texture table, not a RAM address"),
	("upgrade/models.rs", "TOOL_KEYS", "[b157] same key space as CLASS_KEYS"),
	("modern_help_controls_records.rs", "PRIVATE_MANAGER", "[b157] host scratch RAM, the same on both discs"),
	("ps2_mul.rs", "MANT", "the 23 mantissa bits of a float: a mask, not an address"),
	("boot.rs", "PAL_FLAG", "PAL only: `usa() ||` short-circuits the read"),
	("boot.rs", "VIDEO_60", "PAL only: same line as PAL_FLAG"),
	("video60.rs", "PAL_FLAG", "PAL 50 / 60 Hz switch: `register` returns on USA and `wanted()` is false there"),
	("ach.rs", "MIN_RAM", "a RAM length bound, not an address that is read"),
	("omni_bind.rs", "SIG_AT", "[b86 O2] PAL only: `program_in_ram` takes `usa_program` (disc_usa::scope_of) on USA"),
	("modern_optlist_set.rs", "S_VIB", "[b74 O2] a table of PAL addresses: `byte` / `act` route each one through va when read or written"),
	("modern_optlist_set.rs", "S_WIDE", "[b74 O2] same table kind as S_VIB"),
	("modern_optlist_set.rs", "S_SUBS", "[b74 O2] same table kind as S_VIB"),
	("modern_optlist_set.rs", "S_CONTROLS", "[b74 O2] same table kind as S_VIB"),
	("modern_optlist_set.rs", "S_HELP", "[b74 O2] same table kind as S_VIB"),
	("modern_optlist_set.rs", "LANG", "[b74 O2] passed as a PAL address to `byte` / the `act` write, both route it through va"),
	("omni_bind.rs", "OVL_LO","[b72 F m3] a scope bound: an address >= OVL_LO is per level, never mapped through the boot scope"),
	("omni_dyn.rs", "ITEMS", "[b78 I] a mod window reference, not RAM: omni_dyn_items::map finds the level's table by content on both discs"),
	("omni_dyn.rs", "BADGE", "[b78 P] a mod window reference, not RAM: modern_grid_badge::map maps it to the host-owned zero area"),
	("modern_grid_badge.rs", "RAM", "[b78 P] host-owned zero area below the ELF image, same on both discs (pc_prompts.rs pool rule)"),
];

fn is_id(c: u8) -> bool {
	c.is_ascii_alphanumeric() || c == b'_'
}

fn is_const_name(t: &str) -> bool {
	let b = t.as_bytes();
	b.len() >= 2 && b[0].is_ascii_uppercase() && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_')
}

fn strip_vis(t: &str) -> &str {
	if let Some(r) = t.strip_prefix("pub(") {
		if let Some(k) = r.find(')') {
			return r[k + 1..].trim_start();
		}
	}
	t.strip_prefix("pub ").map_or(t, str::trim_start)
}

/// (NAME, type, text after `=`) of a `const` / `static` item line.
fn def_of(s: &str) -> Option<(&str, &str, &str)> {
	let t = strip_vis(s.trim_start());
	let r = t.strip_prefix("const ").or_else(|| t.strip_prefix("static "))?.trim_start();
	let n = r.bytes().take_while(|&c| is_id(c)).count();
	let name = &r[..n];
	if !is_const_name(name) {
		return None;
	}
	let r = r[n..].trim_start().strip_prefix(':')?;
	let eq = r.find('=')?;
	Some((name, r[..eq].trim(), &r[eq + 1..]))
}

/// The item name an item line declares (`const` / `static` / `fn` / `struct` / `enum` / `type` / `mod`).
fn item_name(s: &str) -> Option<&str> {
	let t = strip_vis(s.trim_start());
	for kw in ["const ", "static ", "fn ", "struct ", "enum ", "type ", "mod "] {
		if let Some(r) = t.strip_prefix(kw) {
			let r = r.trim_start();
			let n = r.bytes().take_while(|&c| is_id(c)).count();
			return (n > 0).then(|| &r[..n]);
		}
	}
	None
}

/// The upper-case names of a stripped line: (start byte, end byte).
fn const_tokens(s: &str) -> Vec<(usize, usize)> {
	let b = s.as_bytes();
	let (mut out, mut k) = (Vec::new(), 0);
	while k < b.len() {
		if is_id(b[k]) && (k == 0 || !is_id(b[k - 1])) {
			let e = k + b[k..].iter().take_while(|&&c| is_id(c)).count();
			if is_const_name(&s[k..e]) {
				out.push((k, e));
			}
			k = e;
		} else {
			k += 1;
		}
	}
	out
}

/// The `a::b::` path in front of byte `k` (lower-case segments only, as in `crate::addrs::NAME`).
fn path_before(s: &str, k: usize) -> Vec<String> {
	let b = s.as_bytes();
	let (mut segs, mut e) = (Vec::new(), k);
	while e >= 2 && b[e - 2] == b':' && b[e - 1] == b':' {
		let mut st = e - 2;
		while st > 0 && is_id(b[st - 1]) {
			st -= 1;
		}
		let seg = &s[st..e - 2];
		if seg.is_empty() || !(seg.as_bytes()[0].is_ascii_lowercase() || seg.as_bytes()[0] == b'_') || seg.bytes().any(|c| c.is_ascii_uppercase()) {
			break;
		}
		segs.push(seg.to_string());
		e = st;
	}
	segs.reverse();
	segs
}

/// The identifier right before a `(` (an optional turbofish skipped): the callee of that paren group.
fn ident_before(s: &str) -> String {
	let mut t = s.trim_end();
	if t.ends_with('>') {
		if let Some(k) = t.rfind("::<").filter(|&k| !t[k + 3..t.len() - 1].contains('>')) {
			t = t[..k].trim_end();
		}
	}
	let n = t.bytes().rev().take_while(|&c| is_id(c)).count();
	let id = &t[t.len() - n..];
	if id.starts_with(|c: char| c.is_ascii_digit()) { String::new() } else { id.to_string() }
}

/// One source file: module path, original and stripped lines, `#[cfg(test)]` lines, enclosing const / static items.
struct Src {
	file: String,
	module: String,
	raw: Vec<String>,
	st: Vec<String>,
	tl: HashSet<usize>,
	spans: Vec<Option<String>>,
}

impl Src {
	fn new(file: &str, module: &str, text: &str) -> Src {
		let st = strip_lines(text);
		let (tl, spans) = (test_lines(&st), item_spans(&st));
		Src { file: file.to_string(), module: module.to_string(), raw: text.lines().map(str::to_string).collect(), st, tl, spans }
	}
	fn read(root: &Path, p: &Path) -> Src {
		let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
		let m = rel.trim_end_matches(".rs").replace('/', "::");
		let m = if m == "lib" { String::new() } else { m.strip_suffix("::mod").map_or(m.clone(), str::to_string) };
		Src::new(&rel, &m, &std::fs::read_to_string(p).unwrap())
	}
	/// The statement that starts at line `i` (joined until `;`) and the last line it uses.
	fn statement(&self, i: usize, first: &str) -> (String, usize) {
		let (mut t, mut j) = (first.to_string(), i);
		while !t.trim_end().ends_with(';') && j + 1 < self.st.len() {
			j += 1;
			t.push(' ');
			t.push_str(&self.st[j]);
		}
		(t, j)
	}
}

/// Module paths of the scanned files (to resolve `use` and path prefixes).
struct Mods {
	all: HashSet<String>,
	bylast: HashMap<String, Vec<String>>,
}

impl Mods {
	fn new(srcs: &[Src]) -> Mods {
		let all: HashSet<String> = srcs.iter().map(|s| s.module.clone()).collect();
		let mut bylast: HashMap<String, Vec<String>> = HashMap::new();
		for m in &all {
			bylast.entry(m.rsplit("::").next().filter(|l| !l.is_empty()).unwrap_or("crate").to_string()).or_default().push(m.clone());
		}
		Mods { all, bylast }
	}
	/// The module a path (without the item name) names from module `cur`.
	fn resolve(&self, cur: &str, segs: &[String]) -> Option<String> {
		let parent = |m: &str| m.rsplit_once("::").map_or(String::new(), |(a, _)| a.to_string());
		let Some(first) = segs.first() else { return Some(cur.to_string()) };
		let (base, rest) = match first.as_str() {
			"crate" => (String::new(), &segs[1..]),
			"self" => (cur.to_string(), &segs[1..]),
			"super" => {
				let (mut b, mut r) = (parent(cur), &segs[1..]);
				while r.first().is_some_and(|s| s == "super") {
					b = parent(&b);
					r = &r[1..];
				}
				(b, r)
			}
			_ => {
				let j = segs.join("::");
				let child = (!cur.is_empty()).then(|| format!("{cur}::{j}"));
				if let Some(c) = child.into_iter().chain([j]).find(|c| self.all.contains(c)) {
					return Some(c);
				}
				let c = self.bylast.get(segs.last().unwrap())?;
				return (c.len() == 1).then(|| c[0].clone());
			}
		};
		let m = base.split("::").chain(rest.iter().map(String::as_str)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("::");
		self.all.contains(&m).then_some(m)
	}
}

/// The (local name, module, item name) a `use` tree brings in (`*` = a glob of that module).
fn use_tree(mods: &Mods, cur: &str, prefix: &[String], t: &str, out: &mut Vec<(String, String, String)>) {
	let t = t.trim();
	if t.is_empty() {
		return;
	}
	if let (true, Some(k)) = (t.ends_with('}'), t.find('{')) {
		let mut pre = prefix.to_vec();
		pre.extend(t[..k].split("::").map(str::trim).filter(|s| !s.is_empty()).map(String::from));
		let inner = &t[k + 1..t.len() - 1];
		let (mut depth, mut start) = (0, 0);
		for (i, c) in inner.char_indices() {
			match c {
				'{' => depth += 1,
				'}' => depth -= 1,
				',' if depth == 0 => {
					use_tree(mods, cur, &pre, &inner[start..i], out);
					start = i + 1;
				}
				_ => {}
			}
		}
		use_tree(mods, cur, &pre, &inner[start..], out);
		return;
	}
	let (path, alias) = t.split_once(" as ").map_or((t, None), |(p, a)| (p.trim(), Some(a.trim())));
	let mut segs = prefix.to_vec();
	segs.extend(path.split("::").map(str::trim).filter(|s| !s.is_empty()).map(String::from));
	if let Some((last, head)) = segs.split_last() {
		if let Some(m) = mods.resolve(cur, head) {
			out.push((alias.unwrap_or(last.as_str()).to_string(), m, last.clone()));
		}
	}
}

/// Address constants per module (NAME -> definition line) and every item name per module.
type Consts = HashMap<String, HashMap<String, usize>>;

fn address_consts(srcs: &[Src]) -> (Consts, HashMap<String, HashSet<String>>) {
	let not: HashSet<u64> = map::NOT_ADDR.iter().map(|&v| v as u64).collect();
	let (mut consts, mut items): (Consts, HashMap<String, HashSet<String>>) = (HashMap::new(), HashMap::new());
	for _round in 0..3 {
		for s in srcs {
			let own = consts.entry(s.module.clone()).or_default();
			let it = items.entry(s.module.clone()).or_default();
			for (i, l) in s.st.iter().enumerate() {
				if s.tl.contains(&i) {
					continue;
				}
				if let Some(n) = item_name(l) {
					it.insert(n.to_string());
				}
				let Some((name, ty, _)) = def_of(l) else { continue };
				if !["u32", "usize", "u64", "i32", "i64"].contains(&ty) {
					continue;
				}
				let (stmt, _) = s.statement(i, l);
				let expr = &stmt[stmt.find('=').unwrap() + 1..];
				let lit = hex_literals(expr).iter().any(|&(v, _)| (0x10_0000..0x200_0000).contains(&v) && !not.contains(&v));
				let named = const_tokens(expr).iter().any(|&(a, b)| &expr[a..b] != name && own.contains_key(&expr[a..b]));
				if lit || named {
					own.insert(name.to_string(), i + 1);
				}
			}
		}
	}
	(consts, items)
}

/// Unrouted uses of an address constant in one file: (file:line, NAME, enclosing item or "", source line).
fn unrouted_uses(s: &Src, mods: &Mods, consts: &Consts, items: &HashMap<String, HashSet<String>>) -> Vec<(String, String, String, String)> {
	let is_use = |t: &str| strip_vis(t).starts_with("use ");
	let (mut imports, mut globs) = (HashMap::new(), Vec::new());
	let mut i = 0;
	while i < s.st.len() {
		let t = s.st[i].trim_start();
		if !s.tl.contains(&i) && is_use(t) {
			let (stmt, j) = s.statement(i, t);
			let body = strip_vis(stmt.trim()).trim_start_matches("use ").trim().trim_end_matches(';');
			let mut got = Vec::new();
			use_tree(mods, &s.module, &[], body, &mut got);
			for (local, m, item) in got {
				if item == "*" {
					globs.push(m);
				} else {
					imports.insert(local, (m, item));
				}
			}
			i = j;
		}
		i += 1;
	}
	let none = HashSet::new();
	let own_items = items.get(&s.module).unwrap_or(&none);
	let is_addr = |m: &str, n: &str| consts.get(m).is_some_and(|c| c.contains_key(n));
	let (mut out, mut stack): (Vec<(String, String, String, String)>, Vec<String>) = (Vec::new(), Vec::new());
	for (i, l) in s.st.iter().enumerate() {
		if s.tl.contains(&i) {
			stack.clear();
			continue;
		}
		let t = l.trim_start();
		if t.is_empty() || t.starts_with('#') || is_use(t) {
			continue;
		}
		let item = s.spans[i].clone().unwrap_or_default();
		let (toks, b) = (const_tokens(l), l.as_bytes());
		let mut ti = 0;
		for k in 0..=b.len() {
			while ti < toks.len() && toks[ti].0 == k {
				let (a, e) = toks[ti];
				ti += 1;
				let tok = &l[a..e];
				let segs = path_before(l, a);
				let target = if !segs.is_empty() {
					mods.resolve(&s.module, &segs).map(|m| (m, tok.to_string()))
				} else if own_items.contains(tok) {
					Some((s.module.clone(), tok.to_string()))
				} else if let Some((m, n)) = imports.get(tok) {
					Some((m.clone(), n.clone()))
				} else {
					globs.iter().find(|g| is_addr(g, tok)).map(|g| (g.clone(), tok.to_string()))
				};
				let Some((m, n)) = target.filter(|(m, n)| is_addr(m, n)) else { continue };
				let inside_own_const = !item.is_empty() && is_addr(&s.module, &item);
				let routed = stack.iter().any(|c| ["va", "va_known", "va_level", "map_in", "pick", "pick3"].contains(&c.as_str()));
				if !inside_own_const && !routed {
					out.push((format!("{}:{}", s.file, i + 1), n.clone(), item.clone(), format!("{m}::{n}  {}", s.raw[i].trim())));
				}
			}
			match b.get(k) {
				Some(b'(') => stack.push(ident_before(&l[..k])),
				Some(b')') => {
					stack.pop();
				}
				_ => {}
			}
		}
	}
	out
}

/// Unrouted uses over `srcs` as (file, "file:line NAME  module::NAME  source"); files whose name holds "test" or starts with
/// "disc_usa" are not scanned. A `const` / `static` table that names an address constant (`[OPT_LR, OPT_UD]`, a hook spec) is
/// an address item itself: its own definition is fine, its uses must be routed (`va(WORDS[a])`, `pick(&HOOKS, &HOOKS_USA)`).
fn scan_all(srcs: &[Src]) -> (usize, Vec<(String, String)>) {
	let mods = Mods::new(srcs);
	let (mut consts, items) = address_consts(srcs);
	let n: usize = consts.values().map(HashMap::len).sum();
	let scanned: Vec<&Src> = srcs
		.iter()
		.filter(|s| {
			let base = s.file.rsplit('/').next().unwrap();
			!base.contains("test") && !base.starts_with("disc_usa")
		})
		.collect();
	for _round in 0..6 {
		let mut out = Vec::new();
		let mut tables = Vec::new();
		for s in &scanned {
			for (at, name, item, text) in unrouted_uses(s, &mods, &consts, &items) {
				if item.is_empty() {
					out.push((s.file.clone(), name.clone(), format!("{at} {name}  {text}")));
				} else {
					tables.push((s.module.clone(), item, at));
				}
			}
		}
		if tables.is_empty() {
			let allowed = |f: &str, name: &str| ALLOW.iter().any(|a| a.0 == f && a.1 == name);
			return (n, out.into_iter().filter(|(f, name, _)| !allowed(f, name)).map(|(f, _, t)| (f, t)).collect());
		}
		for (m, item, at) in tables {
			let line = at.rsplit(':').next().and_then(|l| l.parse().ok()).unwrap_or(0);
			consts.entry(m).or_default().insert(item, line);
		}
	}
	panic!("address tables still grow after 6 rounds");
}

#[test]
fn every_address_constant_is_routed() {
	let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/rac2"));
	let mut files = Vec::new();
	rs_files(root, &mut files);
	let srcs: Vec<Src> = files.iter().map(|p| Src::read(root, p)).collect();
	let (n, bad) = scan_all(&srcs);
	assert!(n > 80, "only {n} address constants found: the scan is broken");
	let bad: Vec<String> = bad.into_iter().map(|b| b.1).collect();
	assert!(bad.is_empty(), "{} use(s) of a named address constant outside va(..): route them (crate::disc_usa::va) or add an ALLOW row with the reason:\n{}", bad.len(), bad.join("\n"));
}

/// The scan itself: a bare, an imported, a path and a table use are found; routed uses, definitions, strings (raw strings
/// with braces too), comments and test items are not.
#[test]
fn constant_scan_finds_unrouted_uses() {
	let a = Src::new("a.rs", "a", "pub const LVL: u32 = 0x1a7a78;\npub const NEXT: u32 = LVL + 4;\nconst SIZE: usize = 0x20;\nconst TB: [u32; 2] = [\n\tLVL, NEXT];\nfn f(r: &R) {\n\tr.rd(LVL); // LVL\n\tr.rd(crate::disc_usa::va(LVL) + SIZE as u32);\n\tr.rd(TB[0]);\n\tr.rd(va(TB[1]));\n}\n");
	let b = Src::new("b.rs", "b", "use crate::a::{LVL as LV, NEXT};\nfn g(r: &R) {\n\tr.rd(LV);\n\tr.rd(va(\n\t\tNEXT));\n\tr.rd(crate::a::NEXT);\n\tlet s = \"LVL\";\n}\n#[cfg(test)]\nmod t {\n\tconst J: &str = r#\"{\"a\":\n\t\"x\"#;\n\tfn h() { rd(super::NEXT); }\n}\nfn z() { rd(NEXT); }\n");
	let (n, hits) = scan_all(&[a, b]);
	assert_eq!(n, 2, "LVL and NEXT (NEXT by name), not SIZE");
	let at: Vec<&str> = hits.iter().map(|h| h.1.split("  ").next().unwrap()).collect();
	assert_eq!(at, ["a.rs:7 LVL", "a.rs:9 TB", "b.rs:3 LVL", "b.rs:6 NEXT", "b.rs:15 NEXT"]);
}

/// [b71 A, review A M3] The words the pack WRITES through `va` have one USA place in every scope: the scope follows the level word,
/// which changes when a load begins while the departed level still runs (ship flight), so a scope-dependent write could land on
/// the wrong word for hundreds of fields. Each row: PAL base, number of 4-byte words written from it (va(base) + 4 * k).
#[test]
fn written_words_do_not_depend_on_the_scope() {
	use super::disc_usa::{lookup, SCOPE_BOOT};
	let rows: &[(&str, u32, u32)] = &[
		("aim vector (aim_hero / aim_shot)", crate::aim_shot::AIM_VEC, 3),
		("auto-aim word (aim_shot)", crate::aim_shot::AUTO_AIM, 1),
		("health (pc_debug HEALTH)", 0x18c36c, 1),
		("bolts (pc_debug BOLTS)", 0x1a7a80, 1),
		("ammo slots (pc_debug AMMO, SLOTS = 61)", 0x139708, 61),
		("camera left / right option (modern_rows_input)", crate::addrs::OPT_LR, 1),
		("camera up / down option (modern_rows_input)", crate::addrs::OPT_UD, 1),
		("subtitles option (subs_sync)", crate::addrs::SUBS_ON, 1),
		("widescreen byte (boot)", crate::addrs::WIDE, 1),
		("gp of the warp words (pc_warp GP)", crate::pc_warp::GP, 1),
	];
	super::disc_usa::tests::as_usa(|| {
		for &(what, base, n) in rows {
			assert!(base < map::OVL_LO, "{what}: {base:#x} is in the level overlay");
			let (ub, known) = lookup(SCOPE_BOOT, base);
			assert!(known, "{what}: {base:#x} has no USA place");
			for k in 0..n {
				let a = base + 4 * k;
				for sc in 0..=map::NSCOPES as u8 {
					assert_eq!(lookup(sc, a), (ub + 4 * k, true), "{what}: word {a:#x} (va(base) + {}) in scope {sc}", 4 * k);
				}
			}
		}
	});
}

// ---- [b74 A, b71 handoff A M3] the scope names the overlay in RAM (code signature), not the level word ----

/// The signature table: one row per level scope, boot rows for the rest, pairwise different hashes, the window inside the overlay.
#[test]
fn scope_signatures_are_one_per_image() {
	let (at, rows) = super::disc_usa::sig_rows();
	assert!((map::OVL_LO..0x200_0000 - 32).contains(&at) && at % 4 == 0, "window {at:#x}");
	for sc in 0..map::NSCOPES as u8 {
		assert_eq!(rows.iter().filter(|r| r.0 == sc).count(), 1, "level scope {sc}");
	}
	assert!(rows.iter().all(|r| (r.0 as usize) <= map::NSCOPES) && rows.iter().any(|r| r.0 == super::disc_usa::SCOPE_BOOT));
	let mut h: Vec<u64> = rows.iter().map(|r| r.1).collect();
	h.sort_unstable();
	assert!(h.windows(2).all(|w| w[0] != w[1]), "two images share a window hash");
}

/// USA RAM dumps (b70..b71 find-out runs; skipped when absent): (dump, its level word, the scope before, the scope it must give).
/// d_ng_usa 960 is the M3 case: New Game began the Aranos load (level word 0) while the boot ELF's front end still runs.
#[test]
fn scope_follows_the_overlay_in_usa_dumps() {
	use super::disc_usa::{scope_of, SCOPE_BOOT};
	const B: &str = "./scratch_rc2_b42/";
	let rows: &[(&str, i32, u8, u8)] = &[
		("b70/c/dump_usa/ram02900.bin", 0, SCOPE_BOOT, 0),
		("b70/c/tdump_usa/ram00520.bin", -1, 0, SCOPE_BOOT),
		("b71/h/q1/dumps_qm/ram04300.bin", -1, 0, SCOPE_BOOT),
		("b71/m/d_ng_usa/ram00960.bin", 0, SCOPE_BOOT, SCOPE_BOOT),
		("b71/m/d_ld_usa/ram00760.bin", 0, SCOPE_BOOT, SCOPE_BOOT),
	];
	let lw = super::disc_usa::map_in(SCOPE_BOOT, super::disc_usa::LEVEL_PAL) as usize;
	let (at, _) = super::disc_usa::sig_rows();
	let mut n = 0;
	for &(f, level, cur, want) in rows {
		let Ok(mut ram) = std::fs::read(format!("{B}{f}")) else {
			println!("skipped: no {f}");
			continue;
		};
		n += 1;
		assert_eq!(i32::from_le_bytes(ram[lw..lw + 4].try_into().unwrap()), level, "{f}: level word");
		assert_eq!(scope_of(&ram, level as u32, cur), want, "{f}");
		// The window half written (a load in progress): no image matches, the scope stays; at the title it is the boot scope.
		ram[at as usize..at as usize + 4].copy_from_slice(&0x1234_5678u32.to_le_bytes());
		assert_eq!(scope_of(&ram, level as u32, cur), if level < 0 { SCOPE_BOOT } else { cur }, "{f}: window overwritten");
	}
	println!("{n} of {} dumps checked", rows.len());
	// [b75 A, review A-n5] A run that found none checked nothing; [b76 A, review A-n4] on a machine without the b70 USA dumps (a fresh
	// tree, the release / Linux check) that is an explicit skip with a line, not a failure of the rac2 suite.
	if n == 0 {
		println!("SKIPPED: none of the {} USA dumps under {B} is present: the scope check of real dumps did not run", rows.len());
	}
}

/// [b75 A, review A-m5] The cache key of `level_key`: PAL the level word; USA the word with the scope, so the ship flight's two
/// images (departed scope, then the new level's) give two keys for the same level word, and two levels never share one.
#[test]
fn level_key_follows_the_image_on_usa_only() {
	use super::disc_usa::{level_key, level_key_in, SCOPE_BOOT};
	for w in [0u32, 1, 24, 26, u32::MAX] {
		assert_eq!(level_key(w), w, "PAL: the level word unchanged");
	}
	assert_ne!(level_key_in(1, 0), level_key_in(1, 1), "flight to level 1: the departed image's key differs from Oozla's");
	assert_ne!(level_key_in(u32::MAX, SCOPE_BOOT), level_key_in(0x00ff_ffff, 0));
	let mut keys: Vec<u32> = (0..=map::NSCOPES as u8).flat_map(|sc| (0..27u32).chain([u32::MAX]).map(move |w| level_key_in(w, sc))).collect();
	let n = keys.len();
	keys.sort_unstable();
	keys.dedup();
	assert_eq!(keys.len(), n, "two (level word, scope) pairs share a key");
}

/// No window (a short RAM, a zero window): the current scope stays while the level word names a level; the title's -1 -> boot.
#[test]
fn scope_without_a_window_keeps_or_falls_back_to_boot() {
	use super::disc_usa::{scope_of, SCOPE_BOOT};
	let ram = vec![0u8; 0x40_0000];
	assert_eq!(scope_of(&ram, 7, 3), 3);
	assert_eq!(scope_of(&ram, u32::MAX, 3), SCOPE_BOOT);
	assert_eq!(scope_of(&ram, 27, 5), SCOPE_BOOT);
	assert_eq!(scope_of(&[], 4, 9), 9);
}
