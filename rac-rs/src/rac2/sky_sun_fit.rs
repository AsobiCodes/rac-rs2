//! [PC] Build 131 PFA (planet fitting, sun and sky): the sun each R&C2 level's SKY paints (R&C1's method, rac1/planet_looks.rs
//! `sky_sun`: the brightest spot of the sky shells). Ignored test (RAC2_ISO = the R&C2 PAL disc): renders every level's sky shells
//! from the disc into an equirectangular panorama (azimuth from +x towards +y, elevation from the horizon, Z up; sky mesh axes =
//! world axes) the way the shells draw over each other (alpha blend over the background colour), finds the brightest spot and
//! writes `b131/PLANET/PFA/sky_sun_fit.txt` + one `sky/sky_LL.ppm` per level. Nothing here is drawn in the game; the table it led
//! to is `planet_sun.rs` `SKY`.

use rac_formats::sky::{Sky, UNTEXTURED};
use std::fmt::Write as _;

/// Panorama size: 0.5 deg per pixel, azimuth 0..360 (columns), elevation 90 (row 0) down to -10.
pub(super) const W: usize = 720;
pub(super) const H: usize = 200;
const DEG: f32 = 0.5;

/// (azimuth, elevation) in degrees of pixel (c, r).
fn angles_of(c: usize, r: usize) -> (f32, f32) {
	((c as f32 + 0.5) * DEG, 90.0 - (r as f32 + 0.5) * DEG)
}

fn dir_of(az: f32, el: f32) -> [f32; 3] {
	let (a, e) = (az.to_radians(), el.to_radians());
	[e.cos() * a.cos(), e.cos() * a.sin(), e.sin()]
}

/// Pixel of direction `d` (any length), None below -10 deg.
fn pixel_of(d: [f32; 3]) -> Option<(usize, usize)> {
	let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
	if n < 1e-9 {
		return None;
	}
	let el = (d[2] / n).clamp(-1.0, 1.0).asin().to_degrees();
	let az = d[1].atan2(d[0]).to_degrees().rem_euclid(360.0);
	let r = ((90.0 - el) / DEG) as usize;
	(r < H).then(|| (((az / DEG) as usize).min(W - 1), r))
}

/// The sky as the shells draw it from its centre: RGB 0..1 per pixel (row-major, W x H).
pub(super) fn panorama(sky: &Sky) -> Vec<[f32; 3]> {
	let bg = [0, 1, 2].map(|k| sky.colour[k] as f32 / 255.0);
	let mut out = vec![bg; W * H];
	for (s, mesh) in sky.meshes.iter().enumerate() {
		let cols = &sky.colours[s];
		let mut layer: Vec<Option<[f32; 4]>> = vec![None; W * H];
		for &(tex, idx) in &mesh.faces {
			let p = idx.map(|i| mesh.positions[i as usize]);
			let uv = idx.map(|i| mesh.uvs.get(i as usize).copied().unwrap_or([0.0, 0.0]));
			let vc = idx.map(|i| cols.get(i as usize).copied().unwrap_or([1.0; 4]));
			let unit = p.map(|v| {
				let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
				v.map(|x| x / n)
			});
			let ang = |a: [f32; 3], b: [f32; 3]| (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0).acos().to_degrees();
			let ext = ang(unit[0], unit[1]).max(ang(unit[1], unit[2])).max(ang(unit[0], unit[2]));
			let n = ((ext / (DEG * 0.5)).ceil() as usize).clamp(1, 1500);
			let texture = (tex != UNTEXTURED).then(|| sky.textures.get(&tex)).flatten();
			for i in 0..=n {
				for j in 0..=(n - i) {
					let (b1, b2) = (i as f32 / n as f32, j as f32 / n as f32);
					let b0 = 1.0 - b1 - b2;
					let mix3 = |v: [[f32; 3]; 3]| [0, 1, 2].map(|k| v[0][k] * b0 + v[1][k] * b1 + v[2][k] * b2);
					let Some(px) = pixel_of(mix3(p)) else { continue };
					let c = [0, 1, 2, 3].map(|k| vc[0][k] * b0 + vc[1][k] * b1 + vc[2][k] * b2);
					let rgba = match texture {
						Some(t) => {
							let u = uv[0][0] * b0 + uv[1][0] * b1 + uv[2][0] * b2;
							let v = uv[0][1] * b0 + uv[1][1] * b1 + uv[2][1] * b2;
							let (x, y) = ((u.rem_euclid(1.0) * t.w as f32) as usize % t.w, (v.rem_euclid(1.0) * t.h as f32) as usize % t.h);
							let tx = t.rgba[y * t.w + x];
							[tx[0] as f32 / 255.0 * c[0], tx[1] as f32 / 255.0 * c[1], tx[2] as f32 / 255.0 * c[2], tx[3] as f32 / 255.0 * c[3]]
						}
						None => c,
					};
					layer[px.1 * W + px.0] = Some(rgba);
				}
			}
		}
		for (o, l) in out.iter_mut().zip(&layer) {
			if let Some(l) = l {
				let a = l[3].clamp(0.0, 1.0);
				*o = [0, 1, 2].map(|k| o[k] * (1.0 - a) + l[k].min(1.0) * a);
			}
		}
	}
	out
}

fn luma(c: [f32; 3]) -> f32 {
	0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The brightest spot of a panorama: a sun disc stands out from its surroundings, a bright horizon band or cloud bank does not.
#[derive(Debug, Clone, Copy)]
pub(super) struct Spot {
	/// Luma-weighted centroid of the disc (deg): the pixels within `DISC` deg of the peak brighter than halfway between the
	/// surroundings and the peak.
	pub az: f32,
	pub el: f32,
	/// Peak luma (2.5 deg box), its surroundings (12.5 deg box), the median luma above the horizon.
	pub peak: f32,
	pub around: f32,
	pub median: f32,
	/// Solid angle (deg^2) of the disc.
	pub area: f32,
	/// The best local contrast more than `AWAY` deg from the peak over the peak's (1 = two equal candidates).
	pub second: f32,
}

/// Radius (deg) of the disc around the peak, and how far a second candidate must stand.
const DISC: f32 = 8.0;
const AWAY: f32 = 20.0;

/// Box mean of `l` over (2 r + 1)^2 pixels, azimuth wrapping, rows clamped to the panorama.
fn boxed(l: &[f32], r: i32) -> Vec<f32> {
	let mut h = vec![0.0f32; W * H];
	for row in 0..H {
		for c in 0..W {
			let s: f32 = (-r..=r).map(|d| l[row * W + (c as i32 + d).rem_euclid(W as i32) as usize]).sum();
			h[row * W + c] = s / (2 * r + 1) as f32;
		}
	}
	let mut out = vec![0.0f32; W * H];
	for row in 0..H {
		let rows: Vec<usize> = (-r..=r).map(|d| row as i32 + d).filter(|x| (0..H as i32).contains(x)).map(|x| x as usize).collect();
		for c in 0..W {
			out[row * W + c] = rows.iter().map(|&x| h[x * W + c]).sum::<f32>() / rows.len() as f32;
		}
	}
	out
}

/// The sun disc of a panorama: the highest local contrast (2.5 deg box over the 12.5 deg box) above -5 deg.
pub(super) fn spot(pano: &[[f32; 3]]) -> Spot {
	let l: Vec<f32> = pano.iter().map(|&c| luma(c)).collect();
	let (b, wide) = (boxed(&l, 2), boxed(&l, 12));
	let rmax = ((90.0 + 5.0) / DEG) as usize;
	let score = |i: usize| b[i] - wide[i];
	let at = (0..rmax * W).max_by(|&x, &y| score(x).total_cmp(&score(y))).unwrap_or(0);
	let (c0, r0) = (at % W, at / W);
	let mut sky: Vec<f32> = l[..(90.0 / DEG) as usize * W].to_vec();
	sky.sort_by(f32::total_cmp);
	let median = sky[sky.len() / 2];
	let (paz, pel) = angles_of(c0, r0);
	let half = wide[at] + 0.5 * (b[at] - wide[at]);
	let (mut area, mut w, mut sum, mut second) = (0.0f32, 0.0f32, [0.0f32; 3], f32::MIN);
	for r in 0..rmax {
		for c in 0..W {
			let (az, el) = angles_of(c, r);
			let off = apart((az, el), (paz, pel));
			if off > AWAY {
				second = second.max(score(r * W + c));
			}
			let v = l[r * W + c];
			if off <= DISC && v >= half {
				let da = DEG * DEG * el.to_radians().cos();
				let (k, d) = ((v - wide[at]) * da, dir_of(az, el));
				area += da;
				w += k;
				sum = [0, 1, 2].map(|i| sum[i] + d[i] * k);
			}
		}
	}
	let (az, el) = match w > 0.0 {
		true => (sum[1].atan2(sum[0]).to_degrees().rem_euclid(360.0), (sum[2] / (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt()).asin().to_degrees()),
		false => (paz, pel),
	};
	Spot { az, el, peak: b[at], around: wide[at], median, area, second: second / score(at).max(1e-6) }
}

/// The angle in degrees between two directions given as (az, el).
pub(super) fn apart(a: (f32, f32), b: (f32, f32)) -> f32 {
	let (x, y) = (dir_of(a.0, a.1), dir_of(b.0, b.1));
	(x[0] * y[0] + x[1] * y[1] + x[2] * y[2]).clamp(-1.0, 1.0).acos().to_degrees()
}

fn write_ppm(path: &std::path::Path, pano: &[[f32; 3]]) {
	let mut bytes = format!("P6\n{W} {H}\n255\n").into_bytes();
	bytes.extend(pano.iter().flat_map(|c| c.map(|x| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)));
	std::fs::write(path, bytes).unwrap();
}

#[test]
fn the_spot_finds_a_painted_sun() {
	let (az0, el0) = (123.0f32, 40.0f32);
	let d0 = dir_of(az0, el0);
	let pano: Vec<[f32; 3]> = (0..H)
		.flat_map(|r| (0..W).map(move |c| (c, r)))
		.map(|(c, r)| {
			let (az, el) = angles_of(c, r);
			let d = dir_of(az, el);
			let a = (d[0] * d0[0] + d[1] * d0[1] + d[2] * d0[2]).clamp(-1.0, 1.0).acos().to_degrees();
			let v = 0.2 + 0.7 * (-(a / 4.0) * (a / 4.0)).exp();
			[v; 3]
		})
		.collect();
	let s = spot(&pano);
	assert!(apart((s.az, s.el), (az0, el0)) < 1.0, "{s:?}");
	assert!((s.median - 0.2).abs() < 0.01 && s.peak > 0.7 && s.peak - s.around > 0.3 && s.area < 100.0 && s.second < 0.05, "{s:?}");
	let (c, r) = pixel_of(dir_of(az0 + 0.1, el0 + 0.1)).unwrap();
	assert!(apart(angles_of(c, r), (az0, el0)) < 0.6, "pixel_of / angles_of round trip");
}

#[test]
#[ignore = "reads the R&C2 disc (RAC2_ISO); writes b131/PLANET/PFA/sky_sun_fit.txt and sky/sky_LL.ppm"]
fn sky_sun_fit() {
	let iso = std::env::var("RAC2_ISO").expect("RAC2_ISO");
	let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../b131/PLANET/PFA"));
	std::fs::create_dir_all(dir.join("sky")).unwrap();
	let mut out = String::from("# build 131 PFA: the sun each level's sky paints (sky_sun_fit.rs). az from +x to +y, el from the horizon; key = light 0's brighter half (towards the light)\n");
	out.push_str("# level shells | spot az el | peak around median contrast (peak - around) | area deg2 | second | key el az | key-spot apart | fog weight\n");
	for level in 0..27usize {
		let Ok(lv) = rac_formats::rc2::level::load_level(&iso, level) else { continue };
		let Ok(Some(sky)) = rac_formats::sky::sky(&lv) else {
			let _ = writeln!(out, "level {level}: no sky");
			continue;
		};
		let pano = panorama(&sky);
		write_ppm(&dir.join(format!("sky/sky_{level:02}.ppm")), &pano);
		let s = spot(&pano);
		let luma3 = |c: [f32; 3]| luma(c);
		let lights = rac_formats::rc2::gameplay::lights(&lv.gameplay).unwrap_or_default();
		let key = lights.first().and_then(|li| (0..2).filter(|&k| li.dir[k].iter().map(|x| x * x).sum::<f32>() > 1e-6).max_by(|&a, &b| luma3(li.colour[a]).total_cmp(&luma3(li.colour[b]))).map(|k| li.dir[k].map(|x| -x)));
		let ka = key.map(|d| {
			let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
			(d[1].atan2(d[0]).to_degrees().rem_euclid(360.0), (d[2] / n).asin().to_degrees())
		});
		let fog = rac_formats::rc2::gameplay::fog(&lv.gameplay).map(|(_, f)| ((f[2] - f[3]) / 255.0).clamp(0.0, 1.0)).unwrap_or(0.0);
		let (kel, kaz, kap) = ka.map_or((f32::NAN, f32::NAN, f32::NAN), |k| (k.1, k.0, apart(k, (s.az, s.el))));
		let _ = writeln!(
			out,
			"level {level:2}: {} shells | spot az {:5.1} el {:5.1} | peak {:.3} around {:.3} median {:.3} contrast {:.3} | area {:6.0} | second {:.2} | key el {:5.1} az {:5.1} | apart {:5.1} | fog {:.2}",
			sky.meshes.len(),
			s.az,
			s.el,
			s.peak,
			s.around,
			s.median,
			s.peak - s.around,
			s.area,
			s.second,
			kel,
			kaz,
			kap,
			fog
		);
	}
	std::fs::write(dir.join("sky_sun_fit.txt"), out).unwrap();
}
