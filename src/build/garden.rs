//! Taman bintang dan menara.

use super::*;

pub(super) fn garden(b: &mut Builder) {
    // Dinding samping rendah dan dinding ujung utara/selatan.
    for sx in [-1.0_f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-16.0, -15.0) } else { (15.0, 16.0) };
        b.box_sub(vec3(a, 0.0, -78.0), vec3(c, 3.0, -47.0), 2.4, wall());
        let xa = if sx < 0.0 { -15.0 } else { 14.93 };
        b.box_emit(vec3(xa, 2.84, -77.8), vec3(xa + 0.07, 2.95, -47.2), hot(cyan(), 0.9));
        b.box_emit(vec3(xa, 0.48, -77.8), vec3(xa + 0.07, 0.58, -47.2), hot(amber(), 0.65));
    }
    for &z in &[-48.0_f32, -78.0] {
        b.box_sub(vec3(-16.0, 0.0, z), vec3(-2.4, 4.2, z + 1.0), 2.2, wall());
        b.box_sub(vec3(2.4, 0.0, z), vec3(16.0, 4.2, z + 1.0), 2.2, wall());
        let (zf, zg) = if z < -60.0 { (z + 0.93, z + 1.0) } else { (z - 0.07, z) };
        b.box_emit(vec3(-15.7, 3.95, zf), vec3(-2.7, 4.07, zg), hot(magenta(), 0.85));
        b.box_emit(vec3(2.7, 3.95, zf), vec3(15.7, 4.07, zg), hot(magenta(), 0.85));
    }
    // Pilar taman + lampu.
    for p in crate::world::garden_pillars() {
        b.box_sub(vec3(p.x - 0.5, 0.0, p.y - 0.5), vec3(p.x + 0.5, 0.6, p.y + 0.5), 1.2, stone());
        b.box_sub(vec3(p.x - 0.28, 0.6, p.y - 0.28), vec3(p.x + 0.28, 3.28, p.y + 0.28), 1.4, wall());
        b.box_emit(vec3(p.x - 0.42, 3.28, p.y - 0.42), vec3(p.x + 0.42, 3.62, p.y + 0.42), hot(amber(), 1.05));
        b.box_emit(vec3(p.x - 0.34, 2.9, p.y - 0.34), vec3(p.x + 0.34, 2.98, p.y + 0.34), hot(amber(), 0.8));
    }
    // Gerbang taman ke menara.
    for sx in [-1.0_f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-3.2, -2.4) } else { (2.4, 3.2) };
        b.box_sub(vec3(a, 0.0, -77.8), vec3(c, 5.1, -76.4), 2.0, stone());
        b.box_emit(vec3(a + 0.05, 0.2, -76.56), vec3(c - 0.05, 4.2, -76.46), hot(violet(), 0.95));
        b.box_emit(vec3(a + 0.05, 0.2, -77.86), vec3(c - 0.05, 4.2, -77.76), hot(violet(), 0.7));
    }
    b.box_sub(vec3(-3.2, 4.3, -77.8), vec3(3.2, 5.1, -76.4), 2.0, stone());
    b.box_emit(vec3(-2.5, 4.2, -76.56), vec3(2.5, 4.32, -76.46), hot(violet(), 1.1));
    // Kolam bintang.
    let pool = vec3(0.0, 0.02, -62.0);
    b.ring_flat(pool, 0.0, 4.4, 28, Color::new(0.07, 0.24, 0.36, 1.0), false);
    b.ring_flat(pool, 1.0, 1.12, 28, hot(cyan(), 0.8), true);
    b.ring_flat(pool, 2.35, 2.46, 28, hot(cyan(), 0.7), true);
    b.ring_flat(pool, 3.55, 3.66, 28, hot(magenta(), 0.7), true);
    b.ring_flat(vec3(0.0, 0.04, -62.0), 0.3, 0.55, 16, hot(ice(), 1.1), true);
    b.ring_flat(vec3(0.0, 0.03, -62.0), 4.35, 4.55, 28, hot(cyan(), 0.9), true);
    // Kristal bintang raksasa mengapung di atas kolam.
    b.crystal_emit(vec3(0.0, 3.55, -62.0), 0.98, 4.1, 0.5, violet(), ice());
    b.crystal_emit(vec3(1.9, 2.25, -60.9), 0.34, 1.35, 1.1, magenta(), violet());
    b.crystal_emit(vec3(-2.15, 2.45, -63.4), 0.32, 1.25, 2.0, cyan(), ice());
    b.crystal_emit(vec3(0.6, 2.05, -64.3), 0.27, 1.05, 0.2, amber(), magenta());
    b.crystal_emit(vec3(-0.9, 5.9, -63.6), 0.26, 1.0, 2.6, cyan(), ice());
}

pub(super) fn tower(b: &mut Builder) {
    for sx in [-1.0_f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-8.0, -7.0) } else { (7.0, 8.0) };
        b.box_sub(vec3(a, 0.0, -94.0), vec3(c, 7.5, -78.0), 2.4, wall());
        let xa = if sx < 0.0 { -7.0 } else { 6.93 };
        for (i, z) in [-82.0_f32, -86.0, -90.0].iter().enumerate() {
            let col = if i % 2 == 0 { cyan() } else { violet() };
            b.box_emit(vec3(xa, 0.5, z - 0.08), vec3(xa + 0.07, 6.6, z + 0.08), hot(col, 0.9));
        }
        b.box_emit(vec3(xa, 7.1, -93.8), vec3(xa + 0.07, 7.24, -78.2), hot(amber(), 0.75));
    }
    b.box_sub(vec3(-8.0, 0.0, -94.0), vec3(8.0, 7.5, -93.0), 2.4, wall());
    for (i, x) in [-4.5_f32, -1.5, 1.5, 4.5].iter().enumerate() {
        let col = if i % 2 == 0 { violet() } else { cyan() };
        b.box_emit(vec3(x - 0.08, 0.5, -93.0), vec3(x + 0.08, 6.6, -92.93), hot(col, 0.9));
    }
    b.box_emit(vec3(-7.8, 7.1, -93.0), vec3(7.8, 7.24, -92.93), hot(amber(), 0.75));
    // Kaki menara.
    b.box_sub(vec3(-1.65, 0.0, -89.65), vec3(1.65, 0.55, -86.35), 1.4, stone());
    b.box_sub(vec3(-1.1, 0.55, -89.1), vec3(1.1, 0.95, -86.9), 1.4, wall2());
    b.box_shaded(vec3(-1.15, 0.95, -89.15), vec3(1.15, 1.0, -86.85), Color::new(0.20, 0.24, 0.44, 1.0));
    for &(a, c) in &[(-1.2_f32, -1.05_f32), (1.05, 1.2)] {
        b.box_emit(vec3(a, 0.95, -89.2), vec3(c, 1.03, -86.8), hot(cyan(), 0.95));
        b.box_emit(vec3(-1.2, 0.95, -89.2 + (a + 1.2)), vec3(1.2, 1.03, -89.2 + (a + 1.2) + 0.15), hot(cyan(), 0.95));
        b.box_emit(vec3(-1.2, 0.95, -86.95 - (a + 1.2)), vec3(1.2, 1.03, -86.95 - (a + 1.2) + 0.15), hot(cyan(), 0.95));
    }
    // Empat tiang cahaya di sudut ruang.
    for &(x, z) in &[(-5.6_f32, -80.0_f32), (5.6, -80.0), (-5.6, -91.8), (5.6, -91.8)] {
        b.box_sub(vec3(x - 0.3, 0.0, z - 0.3), vec3(x + 0.3, 7.5, z + 0.3), 2.0, stone());
        b.box_emit(vec3(x - 0.36, 0.5, z - 0.36), vec3(x + 0.36, 1.0, z + 0.36), hot(cyan(), 0.7));
    }
}
