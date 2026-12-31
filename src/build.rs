//! Membangun dunia 3D Lumen: lantai, dinding, neon, lampu, pendar, dan siluet kota.

use crate::mesh::{hot, Builder, Light};
use macroquad::prelude::*;

mod plaza;
mod garden;
mod city;
mod lamps;
use plaza::*;
use garden::*;
use city::*;
use lamps::*;
fn wall() -> Color {
    Color::new(0.20, 0.22, 0.40, 1.0)
}
fn wall2() -> Color {
    Color::new(0.15, 0.17, 0.32, 1.0)
}
fn floor_a() -> Color {
    Color::new(0.21, 0.24, 0.42, 1.0)
}
fn floor_b() -> Color {
    Color::new(0.16, 0.19, 0.34, 1.0)
}
fn stone() -> Color {
    Color::new(0.27, 0.30, 0.52, 1.0)
}
fn cyan() -> Color {
    Color::new(0.25, 0.92, 1.00, 1.0)
}
fn magenta() -> Color {
    Color::new(1.00, 0.30, 0.66, 1.0)
}
fn amber() -> Color {
    Color::new(1.00, 0.66, 0.28, 1.0)
}
fn violet() -> Color {
    Color::new(0.64, 0.44, 1.00, 1.0)
}
fn ice() -> Color {
    Color::new(0.55, 0.95, 1.00, 1.0)
}

fn v3(c: Color) -> Vec3 {
    Vec3::new(c.r, c.g, c.b)
}

#[derive(Clone, Copy)]
pub struct Lamp {
    pub pos: Vec3,
    pub color: Vec3,
    pub range: f32,
    pub power: f32,
    pub glow: f32,
    pub pulse: f32,
    pub phase: f32,
}

impl Lamp {
    fn new(x: f32, y: f32, z: f32, c: Color, range: f32, power: f32, glow: f32, pulse: f32, phase: f32) -> Self {
        Self { pos: vec3(x, y, z), color: v3(c), range, power, glow, pulse, phase }
    }

    pub fn light(&self) -> Light {
        Light { pos: self.pos, color: self.color, range: self.range, power: self.power }
    }

    pub fn glow_color(&self) -> Color {
        let m = self.color.x.max(self.color.y).max(self.color.z).max(0.001);
        Color::new(self.color.x / m, self.color.y / m, self.color.z / m, 1.0)
    }
}

#[derive(Clone, Copy)]
pub struct Floater {
    pub pos: Vec3,
    pub size: f32,
    pub low: Color,
    pub high: Color,
    pub phase: f32,
}

pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub shafts: Mesh,
    pub lamps: Vec<Lamp>,
    pub floaters: Vec<Floater>,
}

fn shafts_mesh(lamps: &[Lamp]) -> Mesh {
    // Berkas cahaya lembut di bawah lampu langit-langit lorong.
    let mut b = Builder::new(Vec3::ZERO, &[]);
    for (i, z) in [-22.0_f32, -26.0, -30.0, -34.0, -38.0, -42.0, -46.0].iter().enumerate() {
        let c = if i % 2 == 0 { cyan() } else { magenta() };
        let col = Color::new(c.r, c.g, c.b, 0.055);
        let (yt, yb, wt, wb) = (3.6, 0.9, 0.5, 0.95);
        // Dua bidang vertikal yang bersilangan.
        b.quad_emit(vec3(-wt, yt, *z), vec3(wt, yt, *z), vec3(wb, yb, *z), vec3(-wb, yb, *z), col);
        b.quad_emit(vec3(0.0, yt, z - wt), vec3(0.0, yt, z + wt), vec3(0.0, yb, z + wb), vec3(0.0, yb, z - wb), col);
    }
    let _ = lamps;
    b.finish()
}

pub fn build_scene() -> Scene {
    let lamps = make_lamps();
    let light_defs: Vec<Light> = lamps.iter().map(|l| l.light()).collect();
    let amb = vec3(0.20, 0.23, 0.42);
    let mut meshes = Vec::new();
    {
        let mut b = Builder::new(amb, &light_defs);
        // Lantai tiap zona (tidak saling tumpang tindih).
        b.floor_grid(-10.0, -19.0, 10.0, 2.0, 0.0, 2.0, floor_a(), floor_b());
        b.floor_grid(-4.5, -47.0, 4.5, -19.0, 0.0, 2.0, Color::new(0.19, 0.21, 0.38, 1.0), Color::new(0.14, 0.16, 0.30, 1.0));
        b.floor_grid(-16.0, -77.0, 16.0, -47.0, 0.0, 2.6, floor_a(), floor_b());
        b.floor_grid(-8.0, -94.0, 8.0, -77.0, 0.0, 2.0, Color::new(0.19, 0.21, 0.38, 1.0), Color::new(0.14, 0.16, 0.30, 1.0));

        // Dinding plaza.
        b.box_sub(vec3(-10.0, 0.0, 1.0), vec3(10.0, 4.6, 2.0), 2.0, wall());
        b.box_sub(vec3(-10.0, 0.0, -19.0), vec3(-9.0, 4.6, 1.0), 2.0, wall());
        b.box_sub(vec3(9.0, 0.0, -19.0), vec3(10.0, 4.6, 1.0), 2.0, wall());
        b.box_sub(vec3(-9.5, 0.0, -20.0), vec3(-2.4, 4.6, -19.0), 2.0, wall());
        b.box_sub(vec3(2.4, 0.0, -20.0), vec3(9.5, 4.6, -19.0), 2.0, wall());
        trims_plaza(&mut b);
        pillars_plaza(&mut b);
        corridor(&mut b);
        meshes.extend(b.finish_chunks());
    }
    {
        let mut b = Builder::new(amb, &light_defs);
        garden(&mut b);
        tower(&mut b);
        meshes.extend(b.finish_chunks());
    }
    {
        let mut b = Builder::new(amb, &light_defs);
        ground_and_skyline(&mut b);
        meshes.extend(b.finish_chunks());
    }
    let shafts = shafts_mesh(&lamps);
    let mut floaters = Vec::new();
    let specs: [(f32, f32, f32, f32, Color, Color); 7] = [
        (5.4, 3.4, -58.5, 0.55, cyan(), ice()),
        (-5.2, 2.7, -58.8, 0.45, violet(), magenta()),
        (-4.8, 4.2, -65.4, 0.60, violet(), ice()),
        (4.9, 3.9, -65.6, 0.50, magenta(), amber()),
        (2.8, 4.6, -58.2, 0.38, cyan(), ice()),
        (-3.2, 4.4, -66.0, 0.42, cyan(), violet()),
        (5.6, 2.9, -63.4, 0.40, amber(), magenta()),
    ];
    for (i, (x, y, z, size, low, high)) in specs.iter().enumerate() {
        floaters.push(Floater { pos: vec3(*x, *y, *z), size: *size, low: *low, high: *high, phase: i as f32 * 0.9 });
    }
    Scene { meshes, shafts, lamps, floaters }
}
