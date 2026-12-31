//! Tanah jauh dan siluet kota.

use super::*;

pub(super) fn ground_and_skyline(b: &mut Builder) {
    b.quad(
        vec3(-240.0, -0.06, 90.0),
        vec3(240.0, -0.06, 90.0),
        vec3(240.0, -0.06, -270.0),
        vec3(-240.0, -0.06, -270.0),
        Color::new(0.06, 0.07, 0.13, 1.0),
    );

    let mut seed: u32 = 0x51A7_2C3D;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 9) & 0xffff) as f32 / 65535.0
    };
    let dark = Color::new(0.105, 0.115, 0.22, 1.0);
    let tower_block = |b: &mut Builder, r: &mut dyn FnMut() -> f32, x: f32, z: f32, w: f32, d: f32, h: f32, side: u8| {
        let (x0, x1, z0, z1) = (x - w * 0.5, x + w * 0.5, z - d * 0.5, z + d * 0.5);
        b.box_sub(vec3(x0, 0.0, z0), vec3(x1, h, z1), 8.0, dark);
        // Mahkota neon tipis di puncak.
        let crown = match side {
            0 | 1 => vec![vec3(x0, h, z0), vec3(x1, h, z0), vec3(x1, h, z1), vec3(x0, h, z1)],
            _ => vec![vec3(x0, h, z0), vec3(x1, h, z0), vec3(x1, h, z1), vec3(x0, h, z1)],
        };
        b.quad_emit(crown[0], crown[1], crown[2], crown[3], Color::new(0.08, 0.22, 0.34, 1.0));
        let cols = 4i32;
        let floors = ((h - 5.0) / 3.4).max(1.0) as i32;
        for f in 0..floors {
            for c in 0..cols {
                if r() > 0.27 {
                    continue;
                }
                let cc = match (r() * 10.0) as i32 {
                    0..=5 => hot(amber(), 0.55 + r() * 0.4),
                    6..=8 => hot(cyan(), 0.5 + r() * 0.4),
                    _ => hot(magenta(), 0.5 + r() * 0.35),
                };
                let u = (c as f32 + 0.22) / cols as f32;
                let wy = 5.0 + (f as f32 + 0.25) / floors as f32 * (h - 6.5);
                let run = (w.max(d) - 2.2) * 0.62 / cols as f32;
                match side {
                    0 => {
                        let xa = x0 + 1.1 + u * (w - 2.2 - run);
                        b.quad_emit(vec3(xa, wy, z1 + 0.03), vec3(xa + run, wy, z1 + 0.03), vec3(xa + run, wy + 0.8, z1 + 0.03), vec3(xa, wy + 0.8, z1 + 0.03), cc);
                    }
                    1 => {
                        let xa = x0 + 1.1 + u * (w - 2.2 - run);
                        b.quad_emit(vec3(xa, wy, z0 - 0.03), vec3(xa + run, wy, z0 - 0.03), vec3(xa + run, wy + 0.8, z0 - 0.03), vec3(xa, wy + 0.8, z0 - 0.03), cc);
                    }
                    2 => {
                        let za = z0 + 1.1 + u * (d - 2.2 - run);
                        b.quad_emit(vec3(x1 + 0.03, wy, za), vec3(x1 + 0.03, wy, za + run), vec3(x1 + 0.03, wy + 0.8, za + run), vec3(x1 + 0.03, wy + 0.8, za), cc);
                    }
                    _ => {
                        let za = z0 + 1.1 + u * (d - 2.2 - run);
                        b.quad_emit(vec3(x0 - 0.03, wy, za), vec3(x0 - 0.03, wy, za + run), vec3(x0 - 0.03, wy + 0.8, za + run), vec3(x0 - 0.03, wy + 0.8, za), cc);
                    }
                }
            }
        }
    };

    // Deretan utara (di belakang menara), menghadap +z.
    for i in 0..12 {
        let x = -88.0 + i as f32 * 16.0 + rnd() * 6.0;
        let z = -118.0 - rnd() * 42.0;
        let w = 8.0 + rnd() * 7.0;
        let d = 8.0 + rnd() * 6.0;
        let h = 18.0 + rnd() * 34.0;
        tower_block(b, &mut rnd, x, z, w, d, h, 0);
    }
    // Deretan selatan (di belakang gerbang), menghadap -z.
    for i in 0..10 {
        let x = -80.0 + i as f32 * 18.0 + rnd() * 5.0;
        let z = 28.0 + rnd() * 36.0;
        let w = 8.0 + rnd() * 7.0;
        let d = 8.0 + rnd() * 6.0;
        let h = 14.0 + rnd() * 28.0;
        tower_block(b, &mut rnd, x, z, w, d, h, 1);
    }
    // Sisi barat taman, menghadap +x.
    for i in 0..7 {
        let z = -44.0 - i as f32 * 9.0 - rnd() * 4.0;
        let x = -32.0 - rnd() * 26.0;
        let w = 8.0 + rnd() * 6.0;
        let d = 7.0 + rnd() * 5.0;
        let h = 13.0 + rnd() * 24.0;
        tower_block(b, &mut rnd, x, z, w, d, h, 2);
    }
    // Sisi timur taman, menghadap -x.
    for i in 0..7 {
        let z = -44.0 - i as f32 * 9.0 - rnd() * 4.0;
        let x = 32.0 + rnd() * 26.0;
        let w = 8.0 + rnd() * 6.0;
        let d = 7.0 + rnd() * 5.0;
        let h = 13.0 + rnd() * 24.0;
        tower_block(b, &mut rnd, x, z, w, d, h, 3);
    }
    // Sisi plaza (barat & timur) supaya tidak kosong saat menoleh.
    for i in 0..5 {
        let z = -22.0 + i as f32 * 10.0;
        let h = 10.0 + rnd() * 18.0;
        let wx = -32.0 - rnd() * 18.0;
        let ww = 9.0 + rnd() * 5.0;
        tower_block(b, &mut rnd, wx, z, ww, 9.0, h, 2);
        let h2 = 10.0 + rnd() * 18.0;
        let wx2 = 32.0 + rnd() * 18.0;
        let ww2 = 9.0 + rnd() * 5.0;
        tower_block(b, &mut rnd, wx2, z, ww2, 9.0, h2, 3);
    }
}
