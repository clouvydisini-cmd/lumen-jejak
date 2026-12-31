//! Bentuk properti dunia: pohon, batu, semak, kristal, rumput, dan bayangan tanah.

use super::*;
use crate::world::{Palette, PropKind, World};

pub const BARK: Color = Color::new(0.25, 0.18, 0.13, 1.0);

fn h01(id: u32, k: u32) -> f32 {
    crate::noise::hash_f((id & 0xffff) as i32, ((id >> 16) as i32).wrapping_add(k as i32 * 31), 0x51f0)
}

pub fn mixc(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

/// Kristal runcing dengan gradasi pendar dari bawah (low) ke ujung (high).
pub fn shard(b: &mut Builder, base: Vec3, w: f32, h: f32, yaw: f32, low: Color, high: Color) {
    let top = base + vec3(0.0, h, 0.0);
    let mid = base + vec3(0.0, h * 0.30, 0.0);
    let bot = base - vec3(0.0, h * 0.06, 0.0);
    let mut ring = [Vec3::ZERO; 4];
    for (k, slot) in ring.iter_mut().enumerate() {
        let a = yaw + k as f32 * std::f32::consts::FRAC_PI_2;
        *slot = mid + vec3(a.cos() * w, 0.0, a.sin() * w);
    }
    for k in 0..4 {
        let a = ring[k];
        let c = ring[(k + 1) % 4];
        b.tri_emit_cols(top, a, c, high, low, low);
        b.tri_emit_cols(bot, c, a, low, low, low);
    }
}

/// Satu properti dunia pada posisi tanah `base`.
pub fn prop(b: &mut Builder, kind: PropKind, base: Vec3, s: f32, yaw: f32, pal: &Palette, id: u32) {
    match kind {
        PropKind::Oak => {
            b.cyl(base, 0.24 * s, 0.17 * s, 2.4 * s, 6, BARK, BARK);
            let l1 = mixc(pal.leaf_a, pal.leaf_b, h01(id, 1));
            let l2 = mixc(pal.leaf_b, Color::new(1.0, 0.9, 0.7, 1.0), 0.12);
            b.octa(base + vec3(0.0, 3.0 * s, 0.0), 1.55 * s, 1.0 * s, 1.55 * s, l1);
            b.octa(
                base + vec3(yaw.cos() * 0.75 * s, 3.65 * s, yaw.sin() * 0.75 * s),
                1.05 * s,
                0.8 * s,
                1.05 * s,
                l2,
            );
            b.octa(
                base + vec3(-yaw.cos() * 0.85 * s, 2.55 * s, -yaw.sin() * 0.85 * s),
                0.95 * s,
                0.7 * s,
                0.95 * s,
                l1,
            );
        }
        PropKind::Pine => {
            b.cyl(base, 0.17 * s, 0.11 * s, 2.0 * s, 6, BARK, BARK);
            let c1 = mixc(pal.leaf_a, Color::new(0.08, 0.16, 0.14, 1.0), 0.35);
            let c2 = mixc(pal.leaf_b, Color::new(0.10, 0.22, 0.18, 1.0), 0.25);
            b.cone(base + vec3(0.0, 1.25 * s, 0.0), 1.55 * s, 2.0 * s, 7, c1);
            b.cone(base + vec3(0.0, 2.45 * s, 0.0), 1.15 * s, 1.8 * s, 7, c2);
            b.cone(base + vec3(0.0, 3.55 * s, 0.0), 0.78 * s, 1.6 * s, 7, c1);
        }
        PropKind::Rock => {
            b.octa(base + vec3(0.0, 0.38 * s, 0.0), 0.80 * s, 0.58 * s, 0.70 * s, pal.rock);
            b.octa(
                base + vec3(yaw.cos() * 0.62 * s, 0.20 * s, yaw.sin() * 0.62 * s),
                0.46 * s,
                0.34 * s,
                0.42 * s,
                mixc(pal.rock, pal.sand, 0.3),
            );
        }
        PropKind::Bush => {
            b.octa(base + vec3(0.0, 0.42 * s, 0.0), 0.68 * s, 0.46 * s, 0.68 * s, pal.leaf_a);
            b.octa(
                base + vec3(yaw.cos() * 0.5 * s, 0.34 * s, yaw.sin() * 0.5 * s),
                0.45 * s,
                0.34 * s,
                0.45 * s,
                pal.leaf_b,
            );
            let berry = Color::new(0.95, 0.30, 0.42, 1.0);
            for k in 0..3 {
                let a = yaw + k as f32 * 2.1;
                let cx = base.x + a.cos() * 0.55 * s;
                let cz = base.z + a.sin() * 0.55 * s;
                let cy = base.y + 0.5 * s + k as f32 * 0.12;
                b.box_emit(vec3(cx - 0.06, cy - 0.06, cz - 0.06), vec3(cx + 0.06, cy + 0.06, cz + 0.06), berry);
            }
        }
        PropKind::Crystal => {
            let n = 2 + (id % 2);
            for k in 0..n {
                let a = yaw + k as f32 * 2.4;
                let off = 0.26 * s * k as f32;
                let px = base.x + a.cos() * off;
                let pz = base.z + a.sin() * off;
                let hgt = (1.15 + 0.55 * h01(id, k as u32 + 5)) * s;
                shard(b, vec3(px, base.y - 0.06, pz), 0.27 * s, hgt, yaw + k as f32, pal.crystal_lo, pal.crystal_hi);
            }
        }
        PropKind::Grass => {
            let g = mixc(pal.grass_b, Color::new(0.85, 0.95, 0.55, 1.0), 0.18);
            for k in 0..3 {
                let a = yaw + k as f32 * 1.05;
                let (dx, dz) = (a.cos(), a.sin());
                let hgt = (0.34 + 0.22 * h01(id, k + 20)) * s;
                let side = vec3(-dz * 0.13 * s, 0.0, dx * 0.13 * s);
                let lean = vec3(dx * 0.16 * s, hgt, dz * 0.16 * s);
                let p0 = base - side;
                let p1 = base + side;
                b.quad(p0, p1, p1 + lean, p0 + lean, g);
            }
        }
    }
}

/// Bayangan tanah: segi empat gelap transparan dari pangkal properti menjauhi matahari.
pub fn ground_shadow(sb: &mut Builder, w: &World, base: Vec3, radius: f32, len: f32, env: &Env) {
    let d = env.shadow_dir;
    if d.length_squared() < 1e-4 || env.shadow_alpha <= 0.01 {
        return;
    }
    let dir = d.normalize();
    let perp = Vec2::new(-dir.y, dir.x) * radius;
    let b2 = Vec2::new(base.x, base.z);
    let tip = b2 + dir * len;
    let corners = [
        b2 + perp,
        tip + perp * 0.42,
        tip - perp * 0.42,
        b2 - perp,
    ];
    let mut p = [Vec3::ZERO; 4];
    for (i, c) in corners.iter().enumerate() {
        let mut y = w.height(c.x, c.y) + 0.07;
        y = y.max(SEA_MIN + 0.05);
        p[i] = vec3(c.x, y, c.y);
    }
    sb.quad_raw(p[0], p[1], p[2], p[3], Color::new(0.01, 0.012, 0.035, env.shadow_alpha));
    let _ = w;
}

const SEA_MIN: f32 = -100.0;
