//! Bentuk mesh dinamis: kristal, cincin, gerbang.

use super::*;

/// Kristal dinamis di posisi tertentu (percikan, hiasan mengapung).
pub fn crystal_at(center: Vec3, w: f32, h: f32, yaw: f32, low: Color, high: Color) -> Mesh {
    let mut b = Builder::new(Vec3::ZERO, &[]);
    b.crystal_emit(center, w, h, yaw, low, high);
    b.finish()
}

#[cfg(test)]
pub fn crystal_mesh(w: f32, h: f32, yaw: f32, low: Color, high: Color) -> Mesh {
    crystal_at(Vec3::ZERO, w, h, yaw, low, high)
}

/// Cincin pendar yang bisa dimiringkan dan diputar.
pub fn ring_mesh(center: Vec3, radius: f32, thick: f32, yaw: f32, tilt: f32, color: Color) -> Mesh {
    let mut b = Builder::new(Vec3::ZERO, &[]);
    let segs = 40usize;
    let place = |r: f32, a: f32| {
        let x = a.cos() * r;
        let z = a.sin() * r;
        let y = -z * tilt.sin();
        let z = z * tilt.cos();
        let x2 = x * yaw.cos() + z * yaw.sin();
        let z2 = -x * yaw.sin() + z * yaw.cos();
        center + vec3(x2, y, z2)
    };
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        b.quad_emit(place(radius - thick, a0), place(radius + thick, a0), place(radius + thick, a1), place(radius - thick, a1), color);
    }
    b.finish()
}

/// Gerbang yang tersembunyi sebagian: hanya bagian y0..y1 yang digambar (animasi naik).
pub fn gate_mesh(half_w: f32, z: f32, y0: f32, y1: f32, color: Color) -> Mesh {
    let mut b = Builder::new(vec3(0.95, 1.0, 1.15), &[]);
    if y1 - y0 < 0.05 {
        return b.finish();
    }
    let dark = Color::new(0.12, 0.14, 0.26, 1.0);
    b.box_shaded(vec3(-half_w, y0, z - 0.14), vec3(half_w, y1, z + 0.14), dark);
    for k in 0..4 {
        let y = y0 + 0.42 + 0.9 * k as f32;
        if y + 0.11 < y1 {
            b.box_emit(vec3(-half_w + 0.2, y, z - 0.19), vec3(half_w - 0.2, y + 0.11, z + 0.19), color);
        }
    }
    // Lambang belah ketupat di tengah.
    let cy = 2.0;
    let r = half_w * 0.36;
    if y0 < cy - r && cy + r < y1 {
        for (zz, k) in [(z + 0.18, 1.15), (z - 0.18, 0.8)] {
            let c = hot(color, k);
            let top = vec3(0.0, cy + r, zz);
            let right = vec3(r, cy, zz);
            let bot = vec3(0.0, cy - r, zz);
            let left = vec3(-r, cy, zz);
            b.tri_emit(top, right, bot, c);
            b.tri_emit(top, bot, left, c);
        }
    }
    b.finish()
}
