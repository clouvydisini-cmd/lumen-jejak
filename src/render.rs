//! Kamera, pencahayaan waktu, penggambaran mesh 3D, dan pendar lampu 2D.

use crate::fx;
use crate::mesh::{Env, PtLight};
use crate::world::World;
use macroquad::prelude::*;
use std::f32::consts::TAU;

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
            z_near: 0.08,
            z_far: 220.0,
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
        if d <= 0.12 {
            return None;
        }
        let right = self.fwd.cross(vec3(0.0, 1.0, 0.0));
        let up = right.cross(self.fwd);
        let nx = rel.dot(right) / (d * self.tan_half * (w / h));
        let ny = rel.dot(up) / (d * self.tan_half);
        Some(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, d))
    }
}

/// Pendar 2D yang ditempel ke titik dunia (lampu, kristal, api).
#[derive(Clone, Copy)]
pub struct Glow {
    pub pos: Vec3,
    pub col: Color,
    pub size: f32,
    pub range: f32,
    pub power: f32,
}

/// Hitung pencahayaan dunia untuk waktu `time` (0..1, 0 = fajar, 0.25 = siang, 0.5 = senja, 0.75 = malam).
pub fn lighting(w: &World, time: f32, dawn: f32, lights: Vec<PtLight>, fog_origin: Vec3) -> Env {
    let pal = &w.pal;
    let ang = time * TAU;
    let sun = vec3(ang.cos() * 0.70, ang.sin(), 0.38).normalize();
    let day = fx::daylight(time, dawn);
    let (dir, mut power) = if sun.y > 0.05 {
        (sun, 0.15 + 0.78 * ((sun.y - 0.05) / 0.30).clamp(0.0, 1.0))
    } else {
        (vec3(-sun.x, (-sun.y).max(0.3), -sun.z).normalize(), 0.18)
    };
    let mut scol = if sun.y > 0.05 {
        [pal.sun.r, pal.sun.g, pal.sun.b]
    } else {
        [pal.moon.r * 0.75, pal.moon.g * 0.8, pal.moon.b * 0.95]
    };
    let mut amb = [0.0; 3];
    for i in 0..3 {
        amb[i] = pal.amb_night[i] + (pal.amb_day[i] - pal.amb_night[i]) * day;
    }
    if dawn > 0.0 {
        for i in 0..3 {
            amb[i] += 0.10 * dawn;
            scol[i] += (1.0 - scol[i]) * 0.35 * dawn;
        }
        power += 0.2 * dawn;
    }
    // Warna kabut mengikuti langit dekat horizon.
    let (_, bot) = fx::sky_colors(pal, time, dawn);
    let base = Color::new(pal.fog.r, pal.fog.g, pal.fog.b, 1.0);
    let dark = Color::new(pal.night_top.r * 1.5, pal.night_top.g * 1.5, pal.night_bot.b * 1.5, 1.0);
    let mut fog = fx::mixc(base, fx::mixc(base, bot, 0.40), day);
    fog = fx::mixc(fog, dark, (1.0 - day) * 0.85);
    if dawn > 0.0 {
        fog = fx::mixc(fog, Color::new(1.0, 0.86, 0.70, 1.0), dawn * 0.6);
    }
    let shadow_on = if sun.y > 0.12 { ((sun.y - 0.12) / 0.20).clamp(0.0, 1.0) } else { 0.0 };
    let mut sd = vec2(-sun.x, -sun.z);
    if sd.length_squared() < 1e-5 {
        sd = vec2(0.0, 1.0);
    }
    Env {
        amb,
        sun_dir: dir,
        sun_col: scol,
        sun_power: power,
        fog: [fog.r, fog.g, fog.b],
        fog_origin,
        fog_start: 30.0,
        fog_end: 76.0,
        lights,
        shadow_dir: sd.normalize(),
        shadow_alpha: 0.30 * shadow_on,
    }
}

pub fn begin_3d(view: &View) {
    set_camera(&view.cam);
    // Depth buffer tidak ikut dibersihkan macroquad; bersihkan sendiri sebelum 3D.
    crate::gl_raw::clear_depth();
}

pub fn end_3d() {
    set_default_camera();
}

pub fn draw_meshes(ms: &[Mesh]) {
    for m in ms {
        draw_mesh(m);
    }
}

/// Pendar lampu dan kristal, digambar di atas dunia 3D (kamera 2D).
pub fn draw_glows(view: &View, glows: &[Glow], w: f32, h: f32, t: f32) {
    for (i, g) in glows.iter().enumerate() {
        let Some((sx, sy, depth)) = view.project(g.pos, w, h) else { continue };
        if depth > g.range || depth < 0.3 {
            continue;
        }
        let fade = 1.0 - depth / g.range;
        let flick = 0.86 + 0.14 * (t * 5.0 + i as f32 * 1.7).sin();
        let r = (g.size * h / depth) * (0.75 + 0.25 * fade);
        if sx < -r || sx > w + r || sy < -r || sy > h + r {
            continue;
        }
        fx::draw_glow(sx, sy, r.max(4.0), g.col, (g.power * fade * flick).clamp(0.0, 1.0));
    }
}
