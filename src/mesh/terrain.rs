//! Mesh satu chunk: tanah, properti, bayangan, dan permukaan air.

use super::props::{ground_shadow, mixc, prop};
use super::*;
use crate::world::{Biome, PropKind, World, CELL, CELLS, CHUNK, SEA};

pub struct ChunkDraw {
    pub opaque: Vec<Mesh>,
    pub shadow: Vec<Mesh>,
    pub water: Vec<Mesh>,
}

fn ground_color(w: &World, x: f32, z: f32, h: f32) -> Color {
    let pal = &w.pal;
    let b = w.biome(x, z);
    let n = crate::noise::fbm(x * 0.09, z * 0.09, w.seed ^ 0x33aa, 2) * 0.5 + 0.5;
    let grass = mixc(pal.grass_a, pal.grass_b, n);
    let c = match b {
        Biome::Water => mixc(pal.sand, pal.rock, 0.45),
        Biome::Shore => mixc(pal.sand, grass, 0.12),
        Biome::Highland => mixc(pal.rock, pal.sand, (1.0 - ((h - 9.5) / 8.0).clamp(0.0, 1.0)) * 0.35),
        _ => grass,
    };
    let v = 0.93 + crate::noise::hash_f((x * 7.3) as i32, (z * 7.3) as i32, w.seed ^ 0x55) * 0.14;
    Color::new(c.r * v, c.g * v, c.b * v, 1.0)
}

/// Bangun ulang satu chunk. `hidden(id)` = properti yang sudah habis diambil.
pub fn chunk(w: &World, cx: i32, cz: i32, env: &Env, hidden: &dyn Fn(u32) -> bool) -> ChunkDraw {
    let mut b = Builder::new(env);
    let x0 = cx as f32 * CHUNK;
    let z0 = cz as f32 * CHUNK;
    let n = (CELLS + 1) as usize;
    let mut hs = vec![0.0f32; n * n];
    for iz in 0..n {
        for ix in 0..n {
            let x = x0 + ix as f32 * CELL;
            let z = z0 + iz as f32 * CELL;
            hs[iz * n + ix] = w.height(x, z);
        }
    }
    for iz in 0..CELLS as usize {
        for ix in 0..CELLS as usize {
            let (xa, za) = (x0 + ix as f32 * CELL, z0 + iz as f32 * CELL);
            let (xb, zb) = (xa + CELL, za + CELL);
            let h00 = hs[iz * n + ix];
            let h10 = hs[iz * n + ix + 1];
            let h11 = hs[(iz + 1) * n + ix + 1];
            let h01 = hs[(iz + 1) * n + ix];
            let p00 = vec3(xa, h00, za);
            let p10 = vec3(xb, h10, za);
            let p11 = vec3(xb, h11, zb);
            let p01 = vec3(xa, h01, zb);
            let c00 = ground_color(w, xa, za, h00);
            let c10 = ground_color(w, xb, za, h10);
            let c11 = ground_color(w, xb, zb, h11);
            let c01 = ground_color(w, xa, zb, h01);
            b.quad_cols(p00, p01, p11, p10, c00, c01, c11, c10);
        }
    }

    // Properti + bayangan.
    let mut sb = Builder::new(env);
    for p in w.props(cx, cz) {
        if hidden(p.id) {
            continue;
        }
        let y = w.height(p.pos.x, p.pos.y);
        let base = vec3(p.pos.x, y, p.pos.y);
        prop(&mut b, p.kind, base, p.scale, p.yaw, &w.pal, p.id);
        let (sr, sl) = match p.kind {
            PropKind::Oak => (1.7, 3.6),
            PropKind::Pine => (1.25, 3.9),
            PropKind::Rock => (0.85, 1.35),
            PropKind::Crystal => (0.5, 1.05),
            _ => (0.0, 0.0),
        };
        if sl > 0.0 {
            ground_shadow(&mut sb, w, base, sr * p.scale, sl * p.scale, env);
        }
    }

    // Air: permukaan datar setinggi SEA untuk sel yang lebih rendah dari laut.
    let mut wb = Builder::new(env);
    let base = w.pal.water;
    for iz in 0..CELLS as usize {
        for ix in 0..CELLS as usize {
            let h00 = hs[iz * n + ix];
            let h10 = hs[iz * n + ix + 1];
            let h11 = hs[(iz + 1) * n + ix + 1];
            let h01 = hs[(iz + 1) * n + ix];
            let low = h00.min(h10).min(h11).min(h01);
            if low >= SEA - 0.04 {
                continue;
            }
            let deep = ((SEA - low) / 2.5).clamp(0.0, 1.0);
            let c = mixc(base, mixc(base, Color::new(0.02, 0.05, 0.12, 1.0), 0.65), deep);
            let col = Color::new(c.r, c.g, c.b, 0.74);
            let (xa, za) = (x0 + ix as f32 * CELL, z0 + iz as f32 * CELL);
            let (xb, zb) = (xa + CELL, za + CELL);
            let y = SEA + 0.03;
            wb.quad_cols(vec3(xa, y, za), vec3(xa, y, zb), vec3(xb, y, zb), vec3(xb, y, za), col, col, col, col);
        }
    }

    ChunkDraw { opaque: b.finish(), shadow: sb.finish(), water: wb.finish() }
}
