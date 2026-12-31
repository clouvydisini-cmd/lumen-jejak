//! Pembangun mesh 3D low-poly dengan pencahayaan terpanggang:
//! ambient + cahaya matahari/bulan + lampu titik + kabut jarak. Tanpa tekstur.

use macroquad::prelude::*;
use std::f32::consts::TAU;

pub mod actors;
pub mod props;
pub mod structs;
pub mod terrain;

pub use actors::*;

/// Lampu titik (api unggun, obor, kristal, inti menara).
#[derive(Clone, Copy)]
pub struct PtLight {
    pub pos: Vec3,
    pub col: [f32; 3],
    pub range: f32,
    pub power: f32,
}

/// Lingkungan cahaya untuk satu kali pembangunan mesh.
#[derive(Clone)]
pub struct Env {
    pub amb: [f32; 3],
    pub sun_dir: Vec3,
    pub sun_col: [f32; 3],
    pub sun_power: f32,
    pub fog: [f32; 3],
    pub fog_origin: Vec3,
    pub fog_start: f32,
    pub fog_end: f32,
    pub lights: Vec<PtLight>,
    pub shadow_dir: Vec2,
    pub shadow_alpha: f32,
}

impl Env {
    /// Lingkungan netral: hanya untuk objek pendar (emissive).
    pub fn flat() -> Self {
        Env {
            amb: [1.0, 1.0, 1.0],
            sun_dir: vec3(0.0, 1.0, 0.0),
            sun_col: [0.0, 0.0, 0.0],
            sun_power: 0.0,
            fog: [0.0, 0.0, 0.0],
            fog_origin: Vec3::ZERO,
            fog_start: 1.0e6,
            fog_end: 2.0e6,
            lights: Vec::new(),
            shadow_dir: Vec2::ZERO,
            shadow_alpha: 0.0,
        }
    }
}

const MAXV: usize = 18000;

pub struct Builder {
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    chunks: Vec<Mesh>,
    env: Env,
    offset: Vec3,
}

impl Builder {
    pub fn new(env: &Env) -> Self {
        Self { verts: Vec::new(), idx: Vec::new(), chunks: Vec::new(), env: env.clone(), offset: Vec3::ZERO }
    }

    /// Builder yang menggeser semua titik dengan `offset` (untuk bangunan di posisi dunia).
    pub fn at(env: &Env, offset: Vec3) -> Self {
        let mut b = Self::new(env);
        b.offset = offset;
        b
    }

    fn flush(&mut self) {
        if !self.verts.is_empty() {
            self.chunks.push(Mesh {
                vertices: std::mem::take(&mut self.verts),
                indices: std::mem::take(&mut self.idx),
                texture: None,
            });
        }
    }

    fn add_tri(&mut self, p: [Vec3; 3], c: [[u8; 4]; 3]) {
        if self.verts.len() + 3 > MAXV {
            self.flush();
        }
        let i = self.verts.len() as u16;
        for k in 0..3 {
            self.verts.push(Vertex { position: p[k] + self.offset, uv: vec2(0.5, 0.5), color: c[k], normal: Vec4::ZERO });
        }
        self.idx.extend_from_slice(&[i, i + 1, i + 2]);
    }

    fn norm(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-10 {
            Vec3::Y
        } else {
            n.normalize()
        }
    }

    fn fog_k(&self, p: Vec3) -> f32 {
        let e = &self.env;
        let d = ((p.x - e.fog_origin.x).powi(2) + (p.z - e.fog_origin.z).powi(2)).sqrt();
        let t = ((d - e.fog_start) / (e.fog_end - e.fog_start)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn shade(&self, p: Vec3, n: Vec3, c: Color) -> [u8; 4] {
        let e = &self.env;
        let ndl = n.dot(e.sun_dir).max(0.0);
        let mut r = c.r * (e.amb[0] + e.sun_col[0] * e.sun_power * ndl);
        let mut g = c.g * (e.amb[1] + e.sun_col[1] * e.sun_power * ndl);
        let mut b = c.b * (e.amb[2] + e.sun_col[2] * e.sun_power * ndl);
        for l in &e.lights {
            let d = l.pos - p;
            let dist = d.length();
            if dist >= l.range || dist < 1e-4 {
                continue;
            }
            let t = 1.0 - dist / l.range;
            let k = t * t * l.power * (0.35 + 0.65 * n.dot(d / dist).abs());
            r += c.r * l.col[0] * k;
            g += c.g * l.col[1] * k;
            b += c.b * l.col[2] * k;
        }
        let f = self.fog_k(p) * c.a;
        r += (e.fog[0] - r) * f;
        g += (e.fog[1] - g) * f;
        b += (e.fog[2] - b) * f;
        [tone(r), tone(g), tone(b), (c.a.clamp(0.0, 1.0) * 255.0) as u8]
    }

    fn emit(&self, p: Vec3, c: Color) -> [u8; 4] {
        let e = &self.env;
        let f = self.fog_k(p) * 0.75;
        let r = c.r + (e.fog[0] - c.r) * f;
        let g = c.g + (e.fog[1] - c.g) * f;
        let b = c.b + (e.fog[2] - c.b) * f;
        [tone(r), tone(g), tone(b), (c.a.clamp(0.0, 1.0) * 255.0) as u8]
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, albedo: Color) {
        let n = Self::norm(a, b, c);
        let col = [self.shade(a, n, albedo), self.shade(b, n, albedo), self.shade(c, n, albedo)];
        self.add_tri([a, b, c], col);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, albedo: Color) {
        self.tri(a, b, c, albedo);
        self.tri(a, c, d, albedo);
    }

    /// Empat warna sudut dengan normal bidang yang sama (untuk tanah).
    pub fn quad_cols(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, ca: Color, cb: Color, cc: Color, cd: Color) {
        let n = Self::norm(a, b, c);
        let (sa, sb, sc, sd) = (self.shade(a, n, ca), self.shade(b, n, cb), self.shade(c, n, cc), self.shade(d, n, cd));
        self.add_tri([a, b, c], [sa, sb, sc]);
        self.add_tri([a, c, d], [sa, sc, sd]);
    }

    pub fn tri_emit(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Color) {
        self.add_tri([a, b, c], [self.emit(a, col), self.emit(b, col), self.emit(c, col)]);
    }

    pub fn quad_emit(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Color) {
        self.tri_emit(a, b, c, col);
        self.tri_emit(a, c, d, col);
    }

    pub fn tri_emit_cols(&mut self, a: Vec3, b: Vec3, c: Vec3, ca: Color, cb: Color, cc: Color) {
        let col = [self.emit(a, ca), self.emit(b, cb), self.emit(c, cc)];
        self.add_tri([a, b, c], col);
    }

    pub fn quad_emit_cols(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, ca: Color, cb: Color, cc: Color, cd: Color) {
        let col = [self.emit(a, ca), self.emit(b, cb), self.emit(c, cc), self.emit(d, cd)];
        self.add_tri([a, b, c], [col[0], col[1], col[2]]);
        self.add_tri([a, c, d], [col[0], col[2], col[3]]);
    }

    /// Mentah: tanpa cahaya, tanpa kabut (untuk bayangan / asap tipis).
    pub fn quad_raw(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Color) {
        let u: [u8; 4] = col.into();
        self.add_tri([a, b, c], [u, u, u]);
        self.add_tri([a, c, d], [u, u, u]);
    }

    pub fn box_shaded(&mut self, min: Vec3, max: Vec3, albedo: Color) {
        let (x0, y0, z0) = (min.x, min.y, min.z);
        let (x1, y1, z1) = (max.x, max.y, max.z);
        let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
        self.quad(p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0), albedo);
        self.quad(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1), albedo);
        self.quad(p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1), albedo);
        self.quad(p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1), albedo);
        self.quad(p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1), albedo);
        self.quad(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1), albedo);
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

    /// Oktahedron gepeng: blok daun, batu, badan makhluk.
    pub fn octa(&mut self, c: Vec3, rx: f32, ry: f32, rz: f32, col: Color) {
        let top = c + vec3(0.0, ry, 0.0);
        let bot = c - vec3(0.0, ry * 0.82, 0.0);
        let ring = [c + vec3(rx, 0.0, 0.0), c + vec3(0.0, 0.0, rz), c + vec3(-rx, 0.0, 0.0), c + vec3(0.0, 0.0, -rz)];
        for k in 0..4 {
            let a = ring[k];
            let b = ring[(k + 1) % 4];
            self.tri(top, a, b, col);
            self.tri(bot, b, a, col);
        }
    }

    pub fn cone(&mut self, base: Vec3, r: f32, h: f32, segs: usize, col: Color) {
        let apex = base + vec3(0.0, h, 0.0);
        for k in 0..segs {
            let a0 = k as f32 * TAU / segs as f32;
            let a1 = (k + 1) as f32 * TAU / segs as f32;
            let p0 = base + vec3(a0.cos() * r, 0.0, a0.sin() * r);
            let p1 = base + vec3(a1.cos() * r, 0.0, a1.sin() * r);
            self.tri(p0, p1, apex, col);
        }
    }

    /// Silinder / prisma segi-n dengan tutup atas.
    pub fn cyl(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, segs: usize, col: Color, top_col: Color) {
        let top = base + vec3(0.0, h, 0.0);
        for k in 0..segs {
            let a0 = k as f32 * TAU / segs as f32;
            let a1 = (k + 1) as f32 * TAU / segs as f32;
            let b0 = base + vec3(a0.cos() * r0, 0.0, a0.sin() * r0);
            let b1 = base + vec3(a1.cos() * r0, 0.0, a1.sin() * r0);
            let t0 = top + vec3(a0.cos() * r1, 0.0, a0.sin() * r1);
            let t1 = top + vec3(a1.cos() * r1, 0.0, a1.sin() * r1);
            self.quad(b0, b1, t1, t0, col);
            if r1 > 0.001 {
                self.tri(top, t1, t0, top_col);
            }
        }
    }

    pub fn finish(mut self) -> Vec<Mesh> {
        self.flush();
        self.chunks
    }
}

fn tone(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0) as u8
}
