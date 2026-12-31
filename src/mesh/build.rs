//! Metode Builder untuk bidang, kotak, lantai, cincin, kristal, dan hasil akhir.

use super::*;

impl Builder {
    /// Segi empat yang dibagi menjadi kisi supaya cahaya titik mulus.
    pub fn quad_sub(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, cell: f32, albedo: Color) {
        let nu = (((b - a).length() / cell).ceil() as usize).max(1);
        let nv = (((d - a).length() / cell).ceil() as usize).max(1);
        let at = |u: f32, v: f32| a.lerp(b, u).lerp(d.lerp(c, u), v);
        for iv in 0..nv {
            for iu in 0..nu {
                let u0 = iu as f32 / nu as f32;
                let u1 = (iu + 1) as f32 / nu as f32;
                let v0 = iv as f32 / nv as f32;
                let v1 = (iv + 1) as f32 / nv as f32;
                self.quad(at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1), albedo);
            }
        }
    }

    pub fn box_shaded(&mut self, min: Vec3, max: Vec3, albedo: Color) {
        self.box_sub(min, max, 1000.0, albedo);
    }

    pub fn box_sub(&mut self, min: Vec3, max: Vec3, cell: f32, albedo: Color) {
        let (x0, y0, z0) = (min.x, min.y, min.z);
        let (x1, y1, z1) = (max.x, max.y, max.z);
        let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
        self.quad_sub(p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0), cell, albedo);
        self.quad_sub(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1), cell, albedo);
        self.quad_sub(p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1), cell, albedo);
        self.quad_sub(p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1), cell, albedo);
        self.quad_sub(p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1), cell, albedo);
        self.quad_sub(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1), cell, albedo);
    }

    pub fn box_emit(&mut self, min: Vec3, max: Vec3, col: Color) {
        let (x0, y0, z0) = (min.x, min.y, min.z);
        let (x1, y1, z1) = (max.x, max.y, max.z);
        let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
        self.quad_emit(p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0), col);
        self.quad_emit(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1), col);
        self.quad_emit(p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1), col);
        self.quad_emit(p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1), col);
        self.quad_emit(p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1), col);
        self.quad_emit(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1), col);
    }

    /// Lantai kotak-kotak dengan cahaya terpanggang.
    pub fn floor_grid(&mut self, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, cell: f32, c1: Color, c2: Color) {
        let nx = (((x1 - x0) / cell).ceil() as usize).max(1);
        let nz = (((z1 - z0) / cell).ceil() as usize).max(1);
        let cx = (x1 - x0) / nx as f32;
        let cz = (z1 - z0) / nz as f32;
        for iz in 0..nz {
            for ix in 0..nx {
                let col = if (ix + iz) % 2 == 0 { c1 } else { c2 };
                let xa = x0 + ix as f32 * cx;
                let za = z0 + iz as f32 * cz;
                self.quad(
                    vec3(xa, y, za),
                    vec3(xa + cx, y, za),
                    vec3(xa + cx, y, za + cz),
                    vec3(xa, y, za + cz),
                    col,
                );
            }
        }
    }

    /// Cincin datar di bidang XZ (kolam, pendar lantai).
    pub fn ring_flat(&mut self, center: Vec3, r0: f32, r1: f32, segs: usize, col: Color, emit: bool) {
        for i in 0..segs {
            let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
            let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
            let p = |r: f32, a: f32| vec3(center.x + a.cos() * r, center.y, center.z + a.sin() * r);
            if emit {
                self.quad_emit(p(r0, a0), p(r1, a0), p(r1, a1), p(r0, a1), col);
            } else {
                self.quad(p(r0, a0), p(r1, a0), p(r1, a1), p(r0, a1), col);
            }
        }
    }

    /// Kristal berbentuk belah ketupat memanjang, dengan pendar gradasi.
    pub fn crystal_emit(&mut self, center: Vec3, w: f32, h: f32, yaw: f32, low: Color, high: Color) {
        let top = center + vec3(0.0, h * 0.62, 0.0);
        let bot = center - vec3(0.0, h * 0.38, 0.0);
        let mut ring = [Vec3::ZERO; 4];
        for (k, slot) in ring.iter_mut().enumerate() {
            let a = yaw + k as f32 * std::f32::consts::FRAC_PI_2;
            *slot = center + vec3(a.cos() * w, 0.0, a.sin() * w);
        }
        for k in 0..4 {
            let a = ring[k];
            let b = ring[(k + 1) % 4];
            let lo = hot(low, 0.55);
            let hi = hot(high, 1.0);
            let mid = hot(high, 0.72);
            self.tri_emit_cols(bot, a, b, lo, hot(low, 0.80), hot(low, 0.80));
            self.tri_emit_cols(top, a, b, hi, mid, mid);
        }
    }

    /// Satu mesh (untuk objek dinamis yang kecil).
    pub fn finish(mut self) -> Mesh {
        Mesh { vertices: std::mem::take(&mut self.verts), indices: std::mem::take(&mut self.idx), texture: None }
    }

    /// Semua potongan mesh, masing-masing di bawah batas batch macroquad.
    pub fn finish_chunks(mut self) -> Vec<Mesh> {
        self.flush_chunk();
        self.chunks
    }
}
