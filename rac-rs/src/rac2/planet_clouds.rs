//! [PC] R&C2's volumetric cloud look per planet (b88 package C; R&C1: rac1/planet_looks/clouds.rs). Chosen after each planet's painted
//! sky (par runs/w3/sky_sheet.png, scratch_rc2_gfxc runs/sky_sheet_small.png): the blue day skies with painted cirrus and cloud banks
//! take R&C1's fair weather; the others get a deck in the painted sky's own colour. Every retail sky shell stays (`sky_mask` 0), so the
//! clouds only add. Space levels (2, 5, 10, 23..26) and the Gorn ship (15, sunless, one grey texture) have none.

use rac_engine::looks::CloudLook;

/// R&C1's fair-weather look (rac1/planet_looks/clouds.rs `fair`).
pub(super) const FAIR: CloudLook = CloudLook {
	cu: 0.6,
	sc: 0.08,
	ac: 0.1,
	ci: 0.15,
	cc: 0.0,
	tower: 0.45,
	base: 1400.0,
	top: 5200.0,
	mid: 6400.0,
	high: 9500.0,
	density: 1.0,
	haze: 26000.0,
	wind: 40.0,
	heading: 0.6,
	sun: 2.0,
	hue: 0.35,
	dusk: 0.0,
	dusk_amb: 4.0,
	amb: 0.9,
	size: 1.5,
	farcov: 0.18,
	pale: 0.0,
	expo: 1.0,
	soft: 0.0,
	tint: None,
	form: 0.0,
	rim: 1.0,
	lining: 1.0,
	under: 1.0,
	feather: 0.0,
};

/// A grey overcast: a broad stratocumulus deck, soft heaps in it, dim bodies lit by the sky (Smolg and the Dobbo orbit's painted sky is
/// grey mist under cloud banks).
const OVERCAST: CloudLook = CloudLook { cu: 0.4, sc: 0.75, ac: 0.2, ci: 0.0, tower: 0.15, base: 1200.0, top: 4200.0, mid: 5600.0, high: 8500.0, density: 2.0, haze: 15000.0, wind: 35.0, sun: 0.6, hue: 0.2, dusk: 0.2, dusk_amb: 3.0, amb: 0.6, expo: 0.55, tint: Some([0.72, 0.78, 0.85]), rim: 0.2, lining: 0.2, under: 0.5, feather: 0.5, ..FAIR };

/// A low murky night / swamp deck (R&C1's Orxon / Rilgar recipe): broken, feathered, dim, no lit rims.
const MURK: CloudLook = CloudLook { cu: 0.15, sc: 0.5, ac: 0.0, ci: 0.0, tower: 0.0, base: 1100.0, top: 3000.0, density: 0.9, haze: 11000.0, wind: 30.0, heading: 2.0, sun: 0.2, hue: 0.3, dusk: 0.5, dusk_amb: 2.0, amb: 0.3, size: 1.2, farcov: 0.08, expo: 0.45, rim: 0.0, lining: 0.2, under: 0.4, feather: 0.8, ..FAIR };

/// A heavy storm deck with towering heads (R&C1's Batalia / Hoven recipe).
const STORM: CloudLook = CloudLook { cu: 0.3, sc: 0.8, ac: 0.0, ci: 0.0, tower: 0.25, base: 1000.0, top: 3800.0, density: 2.2, haze: 13000.0, wind: 55.0, heading: 1.1, sun: 0.3, hue: 0.0, dusk: 0.35, dusk_amb: 4.0, amb: 0.3, size: 1.2, farcov: 0.12, expo: 0.35, form: 0.8, rim: 0.0, lining: 0.0, under: 0.3, feather: 0.6, ..FAIR };

/// Dark banks under a low coloured sun (R&C1's Gaspar recipe): bodies dark, only the fringes lit.
const SUNSET: CloudLook = CloudLook { cu: 0.05, sc: 0.45, ac: 0.15, ci: 0.0, tower: 0.0, base: 1800.0, top: 3600.0, density: 1.0, haze: 20000.0, wind: 30.0, sun: 0.7, hue: 1.0, dusk: 1.0, dusk_amb: 0.15, amb: 0.3, size: 0.9, farcov: 0.0, expo: 0.7, rim: 0.2, under: 0.5, feather: 0.9, ..FAIR };

/// The cloud look of `level`, None where the painted sky stays alone.
pub(super) fn look(level: usize) -> Option<CloudLook> {
	Some(match level {
		// Aranos, Endako, Barlow, Todano, Aranos 2, Damosel: blue sky, painted cirrus and white banks (the museum, 21, has no open sky:
		// none; b131 PFA: it was listed here, the match never had it).
		0 | 3 | 4 | 12 | 14 | 18 => FAIR,
		// Siberius: a pale cold sky (violet to teal) with long cirrus: fewer heaps, more veil, cool tint.
		7 => CloudLook { cu: 0.45, sc: 0.2, ac: 0.15, ci: 0.3, tower: 0.1, haze: 30000.0, pale: 0.25, amb: 1.0, expo: 0.95, tint: Some([0.85, 0.92, 1.0]), ..FAIR },
		// Tabora: a hazy lavender-grey desert sky: flatter heaps, warm sun (Kerwan's recipe).
		8 => CloudLook { cu: 0.5, sc: 0.22, ac: 0.12, ci: 0.2, tower: 0.25, haze: 24000.0, density: 0.9, hue: 0.6, pale: 0.15, ..FAIR },
		// Smolg and the Dobbo orbit: grey mist under cloud banks; the orbit's boss fight is darker.
		17 => OVERCAST,
		22 => CloudLook { expo: 0.45, density: 2.6, sun: 0.4, ..OVERCAST },
		// Oozla: dark teal swamp murk, rain.
		1 => CloudLook { tint: Some([0.45, 0.68, 0.6]), ..MURK },
		// Notak: dark teal night storm over the city.
		6 => CloudLook { cu: 0.1, sc: 0.25, tower: 0.05, expo: 1.1, tint: Some([0.5, 0.68, 0.75]), ..STORM },
		// Dobbo: dark green storm clouds.
		9 => CloudLook { cu: 0.1, sc: 0.3, tower: 0.05, expo: 1.0, tint: Some([0.55, 0.7, 0.5]), density: 1.8, ..STORM },
		// Joba: mauve and pink dusk.
		11 => CloudLook { tint: Some([0.85, 0.6, 0.75]), ..SUNSET },
		// Boldan: olive green sky, orange glow.
		13 => CloudLook { tint: Some([0.8, 0.75, 0.4]), ..SUNSET },
		// Snivelak: dark red murk (R&C1's Veldin 2 deck).
		16 => CloudLook { sc: 0.5, tint: Some([0.9, 0.4, 0.25]), sun: 0.15, amb: 0.25, expo: 0.4, ..MURK },
		// Grelbin: a thin blue night overcast that leaves the aurora and the stars.
		19 => CloudLook { cu: 0.08, sc: 0.3, expo: 0.3, density: 0.5, tint: Some([0.5, 0.75, 0.9]), ..MURK },
		// Yeedil: a purple-grey storm. The full STORM deck blacked out the painted storm sky (b88 tour), so only sparse lit banks (tuned: cl_sc -0.6, cl_expo 1.1).
		// (b88 coordinator: the purple tint [0.6, 0.55, 0.7] made a lone pink bank against the grey painted sky; greyer now.)
		20 => CloudLook { cu: 0.1, sc: 0.2, tower: 0.05, expo: 1.1, tint: Some([0.56, 0.55, 0.6]), ..STORM },
		_ => return None,
	})
}
