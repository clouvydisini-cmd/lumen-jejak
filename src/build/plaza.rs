//! Plaza dan lorong.

use super::*;

pub(super) fn trims_plaza(b: &mut Builder) {
    // Garis neon dinding belakang dan samping.
    b.box_emit(vec3(-9.9, 4.30, 0.93), vec3(9.9, 4.42, 1.0), hot(cyan(), 0.9));
    b.box_emit(vec3(-9.0, 0.90, -18.7), vec3(-8.93, 1.02, 1.7), hot(magenta(), 0.9));
    b.box_emit(vec3(8.93, 0.90, -18.7), vec3(9.0, 1.02, 1.7), hot(cyan(), 0.9));
    // Dinding depan kiri/kanan gerbang.
    b.box_emit(vec3(-9.3, 3.30, -19.0), vec3(-2.6, 3.42, -18.92), hot(magenta(), 0.8));
    b.box_emit(vec3(2.6, 3.30, -19.0), vec3(9.3, 3.42, -18.92), hot(magenta(), 0.8));
    // Pilar gerbang.
    for sx in [-1.0_f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-3.2, -2.4) } else { (2.4, 3.2) };
        b.box_sub(vec3(a, 0.0, -19.8), vec3(c, 4.9, -18.4), 2.0, stone());
        b.box_emit(vec3(a + 0.05, 0.2, -18.44), vec3(c - 0.05, 4.0, -18.34), hot(magenta(), 0.95));
        b.box_emit(vec3(a + 0.05, 0.2, -19.86), vec3(c - 0.05, 4.0, -19.76), hot(magenta(), 0.7));
    }
    b.box_sub(vec3(-3.2, 4.1, -19.8), vec3(3.2, 4.9, -18.4), 2.0, stone());
    b.box_emit(vec3(-2.5, 4.0, -18.44), vec3(2.5, 4.12, -18.34), hot(magenta(), 1.1));
}

pub(super) fn pillars_plaza(b: &mut Builder) {
    for (i, &(x, z)) in [(-5.5_f32, -5.0_f32), (5.5, -5.0), (-5.5, -13.5), (5.5, -13.5)].iter().enumerate() {
        let c = if i % 2 == 0 { amber() } else { cyan() };
        b.box_sub(vec3(x - 0.45, 0.0, z - 0.45), vec3(x + 0.45, 0.5, z + 0.45), 1.2, stone());
        b.box_sub(vec3(x - 0.30, 0.5, z - 0.30), vec3(x + 0.30, 3.0, z + 0.30), 1.2, wall());
        b.box_emit(vec3(x - 0.36, 3.0, z - 0.36), vec3(x + 0.36, 3.25, z + 0.36), hot(c, 1.05));
        b.box_shaded(vec3(x - 0.42, 3.25, z - 0.42), vec3(x + 0.42, 3.4, z + 0.42), stone());
    }
}

pub(super) fn corridor(b: &mut Builder) {
    b.box_emit(vec3(-4.5, 3.72, -47.0), vec3(4.5, 4.15, -19.0), wall2());
    for sx in [-1.0_f32, 1.0] {
        let (a, c) = if sx < 0.0 { (-4.5, -3.5) } else { (3.5, 4.5) };
        b.box_sub(vec3(a, 0.0, -47.0), vec3(c, 4.0, -19.0), 2.0, wall());
        let x_in = if sx < 0.0 { -3.5 } else { 3.5 };
        let xa = if sx < 0.0 { x_in - 0.02 } else { x_in - 0.07 };
        b.box_emit(vec3(xa, 0.86, -46.8), vec3(xa + 0.09, 0.97, -19.2), hot(cyan(), 0.85));
        b.box_emit(vec3(xa, 2.72, -46.8), vec3(xa + 0.09, 2.83, -19.2), hot(magenta(), 0.85));
    }
    let ribs = [-23.0_f32, -27.0, -35.0, -39.0, -43.0];
    for (i, &z) in ribs.iter().enumerate() {
        let c = if i % 2 == 0 { cyan() } else { magenta() };
        for sx in [-1.0_f32, 1.0] {
            let (a, c2) = if sx < 0.0 { (-3.5, -3.02) } else { (3.02, 3.5) };
            b.box_sub(vec3(a, 0.0, z - 0.3), vec3(c2, 3.72, z + 0.3), 1.4, stone());
            let xa = if sx < 0.0 { -3.02 } else { 2.96 };
            b.box_emit(vec3(xa, 0.25, z - 0.1), vec3(xa + 0.06, 3.05, z + 0.1), hot(c, 0.95));
        }
        b.box_sub(vec3(-3.5, 3.2, z - 0.22), vec3(3.5, 3.48, z + 0.22), 1.4, stone());
        b.box_emit(vec3(-3.0, 3.15, z - 0.08), vec3(3.0, 3.2, z + 0.08), hot(c, 0.95));
    }
    for (i, z) in [-22.0_f32, -26.0, -30.0, -34.0, -38.0, -42.0, -46.0].iter().enumerate() {
        let c = if i % 2 == 0 { cyan() } else { magenta() };
        b.box_emit(vec3(-0.38, 3.62, z - 0.8), vec3(0.38, 3.71, z + 0.8), hot(c, 1.15));
    }
}
