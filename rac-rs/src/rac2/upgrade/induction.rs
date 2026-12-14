//! The Zapper's field effect has no handheld mesh. Show a rotating energy
//! core instead. Each torus and faceted contact is a separate rigid island.
use rac_formats::{level::Texture, mesh::Mesh};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// The halo's private texture keys (a key space of the host's texture table, not RAM addresses).
const TEX_BASE: u32 = 0x71_0001;
const TEX_UPGRADED: u32 = 0x71_0002;

pub(super) fn model(upgraded: bool) -> (Mesh, HashMap<u32, Texture>) {
    let mut m = Mesh::new("Induction halo".into());
    let tex = if upgraded { TEX_UPGRADED } else { TEX_BASE };
    let mut ring = |r: f32, w: f32, z: f32, start: f32, arc: f32, tilt: f32, colour: usize| {
        let first = m.positions.len() as u32;
        let steps = (arc * 16.).ceil() as u32;
        for i in 0..=steps {
            let (s, c) = (start + arc * i as f32 / steps as f32).sin_cos();
            for j in 0..8 {
                let (v, u) = (TAU * j as f32 / 8.).sin_cos();
                let rad = r + w * u;
                let (x, y, h) = (rad * c, rad * s, z + w * v);
                let (p, q) = tilt.sin_cos();
                m.positions.push([y * q - h * p, -x, y * p + h * q]);
                m.uvs.push([(colour as f32 + 0.5) / 5., 0.5]);
                m.normals
                    .push([s * u * q - v * p, -c * u, s * u * p + v * q]);
                if i < steps {
                    let a = first + i * 8 + j;
                    let b = first + i * 8 + (j + 1) % 8;
                    m.faces.push((tex, [a, a + 8, b]));
                    m.faces.push((tex, [b, a + 8, b + 8]));
                }
            }
        }
    };
    for side in [-1., 1.] {
        ring(0.82, 0.06, side * 0.115, 0., TAU, 0., 1);
        ring(0.76, 0.023, side * 0.158, 0., TAU, 0., 2);
        ring(0.52, 0.04, 0., 0., TAU, side * 0.81, 3);
        ring(0.45, 0.025, 0., 0., TAU, side * 0.81, 2);
    }
    for i in 0..8 {
        let angle = TAU * i as f32 / 8.;
        ring(
            0.93,
            0.112,
            0.,
            angle,
            0.57,
            0.,
            if i % 2 == 0 { 3 } else { 0 },
        );
        ring(1.038, 0.023, 0., angle + 0.06, 0.45, 0., 2);
        ring(0.66, 0.068, 0., angle + 0.04, 0.1, 0., 4);
    }
    for i in -3..=3 {
        let y = i as f32 * 0.065;
        ring(
            (0.05 - y * y).sqrt(),
            0.05,
            y,
            0.,
            TAU,
            0.,
            if i == 0 { 4 } else { 2 },
        );
    }
    let colors = vec![
        [26, 42, 61, 255],
        [117, 153, 181, 255],
        if upgraded {
            [181, 100, 255, 255]
        } else {
            [45, 232, 255, 255]
        },
        [240, 137, 37, 255],
        [248, 254, 255, 255],
    ];
    (
        m,
        HashMap::from([(
            tex,
            Texture {
                w: 5,
                h: 1,
                rgba: colors,
            },
        )]),
    )
}
