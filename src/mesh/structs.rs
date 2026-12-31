//! Bangunan situs cerita: altar serpihan dan Menara Fajar.

use super::props::{mixc, shard};
use super::*;
use crate::world::Palette;

const TAU: f32 = std::f32::consts::TAU;

/// Altar tempat serpihan Fajar menanti. `lit` 0..1 = terangnya pita rune.
pub fn altar(env: &Env, pal: &Palette, lit: f32, origin: Vec3) -> Vec<Mesh> {
    let mut b = Builder::at(env, origin);
    let stone = Color::new(0.40, 0.39, 0.42, 1.0);
    let stone2 = Color::new(0.52, 0.50, 0.52, 1.0);
    let dark = Color::new(0.24, 0.24, 0.28, 1.0);
    let rune = mixc(pal.crystal_lo, pal.crystal_hi, (0.30 + 0.70 * lit).clamp(0.0, 1.0));
    b.cyl(Vec3::ZERO, 3.6, 3.4, 0.22, 8, dark, stone);
    b.cyl(vec3(0.0, 0.22, 0.0), 2.9, 2.8, 0.20, 8, stone, stone2);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
        let (px, pz) = (a.cos() * 2.55, a.sin() * 2.55);
        b.box_shaded(vec3(px - 0.24, 0.42, pz - 0.24), vec3(px + 0.24, 2.05, pz + 0.24), stone);
        b.box_emit(vec3(px - 0.27, 1.72, pz - 0.27), vec3(px + 0.27, 1.88, pz + 0.27), rune);
        b.box_shaded(vec3(px - 0.32, 2.05, pz - 0.32), vec3(px + 0.32, 2.20, pz + 0.32), stone2);
    }
    b.cyl(vec3(0.0, 0.42, 0.0), 0.62, 0.45, 0.75, 8, stone, stone2);
    b.cyl(vec3(0.0, 1.17, 0.0), 0.50, 0.50, 0.06, 8, dark, mixc(rune, dark, 0.35));
    b.finish()
}

/// Menara Fajar. `shards` 0..3 menaikkan nyala pita; `finished` = fajar menyala.
pub fn spire(env: &Env, pal: &Palette, shards: usize, finished: bool, origin: Vec3) -> Vec<Mesh> {
    let mut b = Builder::at(env, origin);
    let lit = if finished { 1.0 } else { 0.2 + 0.22 * shards as f32 };
    let stone = Color::new(0.38, 0.38, 0.44, 1.0);
    let stone2 = Color::new(0.50, 0.50, 0.56, 1.0);
    let dark = Color::new(0.20, 0.21, 0.28, 1.0);
    let rune = mixc(pal.crystal_lo, pal.crystal_hi, (0.25 + 0.7 * lit).clamp(0.0, 1.0));
    b.cyl(Vec3::ZERO, 6.2, 5.8, 0.5, 8, dark, stone);
    b.cyl(vec3(0.0, 0.5, 0.0), 4.8, 4.5, 0.45, 8, stone, stone2);
    let tiers = [(3.5, 2.9, 2.4, 0.95), (2.7, 2.2, 2.3, 3.35), (2.0, 1.6, 2.2, 5.65), (1.35, 1.0, 1.9, 7.85)];
    for &(r0, r1, h, y) in &tiers {
        b.cyl(vec3(0.0, y, 0.0), r0, r1, h, 8, stone, stone2);
        b.cyl(vec3(0.0, y + h - 0.16, 0.0), r1 + 0.05, r1 + 0.05, 0.14, 8, rune, rune);
    }
    let dim = 1.0 - lit;
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.3;
        let (px, pz) = (a.cos() * 5.2, a.sin() * 5.2);
        let hgt = 3.6 + 1.3 * ((k * 7) % 3) as f32;
        shard(
            &mut b,
            vec3(px, 0.5, pz),
            0.5,
            hgt,
            a,
            mixc(pal.crystal_lo, dark, dim * 0.8),
            mixc(pal.crystal_hi, pal.crystal_lo, dim * 0.8),
        );
    }
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0;
        let (px, pz) = (a.cos() * 6.9, a.sin() * 6.9);
        let top = 1.6 + 0.5 * ((k * 5) % 3) as f32;
        b.box_shaded(vec3(px - 0.3, 0.0, pz - 0.3), vec3(px + 0.3, top, pz + 0.3), stone);
        b.box_emit(vec3(px - 0.32, top - 0.35, pz - 0.32), vec3(px + 0.32, top - 0.22, pz + 0.32), rune);
    }
    b.finish()
}
