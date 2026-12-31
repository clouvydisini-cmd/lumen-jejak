//! Pembuat mesh 3D prosedural. Cahaya (lampu titik + ambient) dipanggang ke warna vertex,
//! jadi dunia statis cukup digambar dengan shader bawaan macroquad.

use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec3,
    pub color: Vec3,
    pub range: f32,
    pub power: f32,
}

/// Batas aman vertex per panggilan gambar (macroquad: 10000 vertex, 5000 indeks per batch).
const MAXV: usize = 4800;

pub struct Builder {
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    chunks: Vec<Mesh>,
    ambient: Vec3,
    lights: Vec<Light>,
}

fn to_u8(c: Color, a: f32) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        (c.g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        (c.b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
    ]
}

fn tone(x: f32) -> f32 {
    (x / (1.0 + x) * 1.5).clamp(0.0, 1.0).powf(0.84)
}

/// Warna terang di atas 1.0 untuk efek pendar.
pub fn hot(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

impl Builder {
    pub fn new(ambient: Vec3, lights: &[Light]) -> Self {
        Self { verts: Vec::with_capacity(1024), idx: Vec::with_capacity(1536), chunks: Vec::new(), ambient, lights: lights.to_vec() }
    }

    #[cfg(test)]
    pub fn vertex_count(&self) -> usize {
        self.verts.len()
    }

    fn push(&mut self, p: Vec3, c: [u8; 4]) -> u16 {
        let i = self.verts.len() as u16;
        self.verts.push(Vertex { position: p, uv: vec2(0.5, 0.5), color: c, normal: Vec4::ZERO });
        i
    }

    fn flush_chunk(&mut self) {
        if !self.verts.is_empty() {
            self.chunks.push(Mesh {
                vertices: std::mem::take(&mut self.verts),
                indices: std::mem::take(&mut self.idx),
                texture: None,
            });
        }
    }

    fn tri_raw(&mut self, a: Vec3, b: Vec3, c: Vec3, ca: [u8; 4], cb: [u8; 4], cc: [u8; 4]) {
        if self.verts.len() + 3 > MAXV {
            self.flush_chunk();
        }
        let i = self.verts.len() as u16;
        self.push(a, ca);
        self.push(b, cb);
        self.push(c, cc);
        self.idx.extend_from_slice(&[i, i + 1, i + 2]);
    }

    fn shade(&self, p: Vec3, n: Vec3, albedo: Color) -> [u8; 4] {
        let hemi = 0.62 + 0.38 * (n.y * 0.5 + 0.5);
        let mut r = albedo.r * self.ambient.x * hemi;
        let mut g = albedo.g * self.ambient.y * hemi;
        let mut b = albedo.b * self.ambient.z * hemi;
        for l in &self.lights {
            let d = l.pos - p;
            let dist = d.length();
            if dist >= l.range || dist < 1e-4 {
                continue;
            }
            let t = 1.0 - dist / l.range;
            let k = t * t * l.power * (0.32 + 0.68 * n.dot(d / dist).abs());
            r += albedo.r * l.color.x * k;
            g += albedo.g * l.color.y * k;
            b += albedo.b * l.color.z * k;
        }
        let out = Color::new(tone(r), tone(g), tone(b), albedo.a);
        to_u8(out, albedo.a)
    }

    fn shade_emit(&self, c: Color) -> [u8; 4] {
        to_u8(c, c.a)
    }

    /// Segitiga dengan cahaya terpanggang. Dua sisi (normal selalu dianggap menghadap cahaya).
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, albedo: Color) {
        let mut n = (b - a).cross(c - a);
        if n.length_squared() < 1e-9 {
            n = Vec3::Y;
        }
        let n = n.normalize();
        let ca = self.shade(a, n, albedo);
        let cb = self.shade(b, n, albedo);
        let cc = self.shade(c, n, albedo);
        self.tri_raw(a, b, c, ca, cb, cc);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, albedo: Color) {
        self.tri(a, b, c, albedo);
        self.tri(a, c, d, albedo);
    }

    pub fn tri_emit(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Color) {
        let c0 = self.shade_emit(col);
        self.tri_raw(a, b, c, c0, c0, c0);
    }

    pub fn quad_emit(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Color) {
        self.tri_emit(a, b, c, col);
        self.tri_emit(a, c, d, col);
    }

    /// Segitiga dengan warna berbeda di tiap ujung (gradasi pendar).
    pub fn tri_emit_cols(&mut self, a: Vec3, b: Vec3, c: Vec3, ca: Color, cb: Color, cc: Color) {
        let (x, y, z) = (self.shade_emit(ca), self.shade_emit(cb), self.shade_emit(cc));
        self.tri_raw(a, b, c, x, y, z);
    }

}

#[path = "mesh/build.rs"]
mod build;
mod shapes;
pub use shapes::*;
#[cfg(test)]
mod tests;

