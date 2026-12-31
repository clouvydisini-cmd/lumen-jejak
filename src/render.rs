//! Menggambar dunia 3D: mesh statis, gerbang, percikan, menara, dan pendar lampu.

use crate::build::Scene;
use crate::fx;
use crate::mesh::{crystal_at, gate_mesh, hot, ring_mesh, Builder};
use crate::world::{self, Aabb2, Progress};
use macroquad::prelude::*;

#[path = "render/glow.rs"]
mod glow;
use glow::*;

pub struct View {
    pub pos: Vec3,
    pub fwd: Vec3,
    pub cam: Camera3D,
    pub tan_half: f32,
}

impl View {
    pub fn new(eye: Vec3, yaw: f32, pitch: f32, fov_deg: f32) -> Self {
        let fwd = vec3(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        let cam = Camera3D {
            position: eye,
            target: eye + fwd,
            up: vec3(0.0, 1.0, 0.0),
            fovy: fov_deg.to_radians(),
            z_near: 0.06,
            z_far: 280.0,
            aspect: None,
            projection: Projection::Perspective,
            render_target: None,
            viewport: None,
        };
        Self { pos: eye, fwd, cam, tan_half: (fov_deg.to_radians() * 0.5).tan() }
    }

    /// Proyeksi titik dunia ke layar: (x, y, kedalaman).
    pub fn project(&self, p: Vec3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
        let rel = p - self.pos;
        let d = rel.dot(self.fwd);
        if d <= 0.08 {
            return None;
        }
        let right = self.fwd.cross(vec3(0.0, 1.0, 0.0));
        let up = right.cross(self.fwd);
        let nx = rel.dot(right) / (d * self.tan_half * (w / h));
        let ny = rel.dot(up) / (d * self.tan_half);
        Some(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, d))
    }
}

pub const GATE_COLORS: [Color; 3] = [
    Color::new(0.30, 0.92, 1.00, 1.0),
    Color::new(1.00, 0.34, 0.70, 1.0),
    Color::new(0.68, 0.48, 1.00, 1.0),
];

pub fn shard_colors(i: usize) -> (Color, Color) {
    match i {
        0 => (Color::new(0.15, 0.55, 0.95, 1.0), Color::new(0.75, 1.0, 1.15, 1.0)),
        1 => (Color::new(0.75, 0.18, 0.55, 1.0), Color::new(1.15, 0.72, 1.0, 1.0)),
        2 => (Color::new(0.95, 0.50, 0.15, 1.0), Color::new(1.15, 0.95, 0.62, 1.0)),
        _ => (Color::new(0.35, 0.55, 0.95, 1.0), Color::new(0.95, 1.0, 1.2, 1.0)),
    }
}

pub struct DrawCtx<'a> {
    pub scene: &'a Scene,
    pub progress: &'a Progress,
    pub solids: &'a [Aabb2],
    pub view: &'a View,
    pub gate_anim: &'a [f32; 3],
    pub taken_age: &'a [f32; 4],
    pub beacon_t: f32,
    pub focus_shard: Option<usize>,
    pub t: f32,
    pub w: f32,
    pub h: f32,
}

fn shard_y(i: usize, t: f32) -> f32 {
    world::shard_pos(i).y + (t * 1.6 + i as f32 * 1.3).sin() * 0.12
}

/// Gambar seluruh dunia 3D lalu kembali ke kamera 2D.
pub fn draw_world(c: &DrawCtx) {
    set_camera(&c.view.cam);
    // Depth buffer tidak ikut dibersihkan macroquad; bersihkan sendiri sebelum 3D.
    crate::gl_raw::clear_depth();
    for m in &c.scene.meshes {
        draw_mesh(m);
    }

    // Hiasan kristal mengapung di taman.
    for f in &c.scene.floaters {
        let y = f.pos.y + (c.t * 0.6 + f.phase).sin() * 0.35;
        let m = crystal_at(vec3(f.pos.x, y, f.pos.z), f.size, f.size * 2.2, c.t * 0.5 + f.phase, f.low, f.high);
        draw_mesh(&m);
    }

    // Percikan kenangan.
    for i in 0..4 {
        if c.progress.taken[i] {
            continue;
        }
        let p = vec3(world::shard_pos(i).x, shard_y(i, c.t), world::shard_pos(i).z);
        let (lo, hi) = shard_colors(i);
        let boost = if c.focus_shard == Some(i) { 1.18 } else { 1.0 };
        let m = crystal_at(p, 0.21 * boost, 0.78 * boost, c.t * 1.3 + i as f32, lo, hi);
        draw_mesh(&m);
    }

    // Gerbang yang belum terbuka penuh.
    for i in 0..3 {
        let a = c.gate_anim[i].clamp(0.0, 1.0);
        if a < 0.995 {
            let m = gate_mesh(world::GATE_HALF_W, world::GATE_Z[i], a * 4.25, 4.05, GATE_COLORS[i]);
            draw_mesh(&m);
        }
    }

    // Menara: kristal inti, dua cincin berputar, dan berkas cahaya.
    let bt = c.beacon_t.clamp(0.0, 1.0);
    let pulse = 1.0 + 0.05 * (c.t * 2.2).sin();
    let bw = (0.92 + 0.5 * bt) * pulse;
    let bh = (3.5 + 1.8 * bt) * pulse;
    let cy = 1.05 + bh * 0.38 + 0.25 * bt;
    let low = Color::new(0.13 + 0.42 * bt, 0.28 + 0.5 * bt, 0.62 + 0.33 * bt, 1.0);
    let high = Color::new(0.75 + 0.35 * bt, 0.98 + 0.2 * bt, 1.1 + 0.2 * bt, 1.0);
    let core = crystal_at(vec3(0.0, cy, -88.0), bw, bh, c.t * 0.35, low, high);
    draw_mesh(&core);
    let r1 = ring_mesh(vec3(0.0, 3.4 + 0.6 * bt, -88.0), 2.25, 0.05, c.t * 0.55, 0.42 + 0.18 * (c.t * 0.31).sin(), hot(GATE_COLORS[1], 0.85 + 0.4 * bt));
    draw_mesh(&r1);
    let r2 = ring_mesh(vec3(0.0, 3.9 + 0.6 * bt, -88.0), 2.95, 0.04, -c.t * 0.4, -0.55, hot(GATE_COLORS[0], 0.75 + 0.5 * bt));
    draw_mesh(&r2);

    // Berkas cahaya menara (tipis saat padam, terang saat menyala).
    let mut beam = Builder::new(Vec3::ZERO, &[]);
    let bc = Color::new(0.6, 0.9, 1.0, 0.05 + 0.26 * bt);
    let w0 = 0.35 + 1.1 * bt;
    let y0 = 0.9;
    for a in 0..2 {
        let ang = a as f32 * 0.9 + 0.4;
        let (ox, oz) = (ang.cos() * w0, ang.sin() * w0);
        beam.quad_emit(vec3(-ox, y0, -88.0 - oz), vec3(ox, y0, -88.0 + oz), vec3(ox * 1.9, 34.0, -88.0 + oz * 1.9), vec3(-ox * 1.9, 34.0, -88.0 - oz * 1.9), bc);
    }
    let beam_m = beam.finish();
    draw_mesh(&beam_m);

    // Berkas cahaya lorong (transparan, digambar terakhir).
    draw_mesh(&c.scene.shafts);

    set_default_camera();
    draw_glows(c);
}
