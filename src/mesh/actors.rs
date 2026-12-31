//! Mesh dinamis: kristal berputar, makhluk, pemain lain, dan api unggun.

use super::props::{mixc, shard};
use super::*;

const TAU: f32 = std::f32::consts::TAU;

fn rot(yaw: f32, l: Vec3) -> Vec3 {
    vec3(l.x * yaw.cos() + l.z * yaw.sin(), l.y, -l.x * yaw.sin() + l.z * yaw.cos())
}

/// Kotak yang diputar mengelilingi sumbu Y pada titik `pos`.
pub fn lbox(b: &mut Builder, pos: Vec3, yaw: f32, c: Vec3, size: Vec3, col: Color) {
    let h = size * 0.5;
    let p = |x: f32, y: f32, z: f32| pos + rot(yaw, c + vec3(x * h.x, y * h.y, z * h.z));
    b.quad(p(-1., -1., -1.), p(1., -1., -1.), p(1., 1., -1.), p(-1., 1., -1.), col);
    b.quad(p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.), col);
    b.quad(p(-1., -1., -1.), p(-1., 1., -1.), p(-1., 1., 1.), p(-1., -1., 1.), col);
    b.quad(p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(1., -1., 1.), col);
    b.quad(p(-1., 1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(-1., 1., 1.), col);
    b.quad(p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.), col);
}

/// Kristal pendar tunggal (serpihan, inti menara, hiasan).
pub fn crystal_at(center: Vec3, w: f32, h: f32, yaw: f32, low: Color, high: Color) -> Vec<Mesh> {
    let mut b = Builder::new(&Env::flat());
    shard(&mut b, center - vec3(0.0, h * 0.38, 0.0), w, h, yaw, low, high);
    b.finish()
}

/// Api unggun: kayu bakar bersilang + lidah api berkedip.
pub fn campfire(env: &Env, t: f32, origin: Vec3) -> Vec<Mesh> {
    let mut b = Builder::at(env, origin);
    let log = Color::new(0.28, 0.19, 0.13, 1.0);
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0;
        lbox(&mut b, Vec3::ZERO, a, vec3(0.0, 0.11, 0.0), vec3(0.84, 0.14, 0.16), log);
    }
    let f1 = 0.50 + 0.14 * (t * 9.0).sin();
    let f2 = 0.42 + 0.16 * (t * 11.3 + 1.0).sin();
    let lo = Color::new(1.0, 0.42, 0.10, 1.0);
    let hi = Color::new(1.0, 0.88, 0.45, 1.0);
    for k in 0..3 {
        let a = k as f32 * std::f32::consts::FRAC_PI_3 + t * 0.6;
        let (dx, dz) = (a.cos() * 0.26, a.sin() * 0.26);
        b.tri_emit_cols(vec3(-dx, 0.20, -dz), vec3(dx, 0.20, dz), vec3(0.0, 0.45 + f1, 0.0), lo, lo, hi);
        b.tri_emit_cols(vec3(-dz, 0.22, dx), vec3(dz, 0.22, -dx), vec3(0.0, 0.40 + f2, 0.0), lo, lo, hi);
    }
    b.box_emit(vec3(-0.08, 0.46, -0.08), vec3(0.08, 0.74 + f1 * 0.22, 0.08), Color::new(1.0, 0.92, 0.60, 1.0));
    b.finish()
}

/// Rusa Fajar: makhluk jinak, tanduk bercahaya.
pub fn stag(env: &Env, pos: Vec3, yaw: f32, phase: f32, tint: Color, hit: bool) -> Vec<Mesh> {
    let mut b = Builder::new(env);
    let body = if hit { mixc(tint, Color::new(1.0, 0.45, 0.4, 1.0), 0.55) } else { tint };
    let dark = mixc(tint, Color::new(0.18, 0.12, 0.10, 1.0), 0.55);
    lbox(&mut b, pos, yaw, vec3(0.0, 1.02, 0.0), vec3(0.62, 0.60, 1.36), body);
    lbox(&mut b, pos, yaw, vec3(0.0, 1.44, -0.62), vec3(0.26, 0.62, 0.30), body);
    lbox(&mut b, pos, yaw, vec3(0.0, 1.84, -0.84), vec3(0.30, 0.28, 0.48), body);
    lbox(&mut b, pos, yaw, vec3(0.0, 0.94, 0.74), vec3(0.16, 0.22, 0.22), body);
    for (i, (lx, lz)) in [(-0.2, -0.5), (0.2, -0.5), (-0.2, 0.5), (0.2, 0.5)].iter().enumerate() {
        let swing = (phase + i as f32 * 1.7).sin() * 0.16;
        lbox(&mut b, pos, yaw, vec3(*lx, 0.37, lz + swing), vec3(0.12, 0.76, 0.13), dark);
    }
    let horn = Color::new(0.72, 0.96, 1.0, 1.0);
    lbox(&mut b, pos, yaw, vec3(-0.18, 2.18, -0.72), vec3(0.07, 0.44, 0.07), horn);
    lbox(&mut b, pos, yaw, vec3(0.18, 2.18, -0.72), vec3(0.07, 0.44, 0.07), horn);
    lbox(&mut b, pos, yaw, vec3(-0.31, 2.13, -0.72), vec3(0.32, 0.07, 0.07), horn);
    lbox(&mut b, pos, yaw, vec3(0.31, 2.13, -0.72), vec3(0.32, 0.07, 0.07), horn);
    b.finish()
}

/// Bayang Kelaparan: jubah gelap melayang dengan dua mata menyala.
pub fn wisp(env: &Env, pos: Vec3, yaw: f32, t: f32, phase: f32, hit: bool) -> Vec<Mesh> {
    let mut b = Builder::new(env);
    let bob = (t * 2.2 + phase).sin() * 0.16;
    let p = pos + vec3(0.0, bob, 0.0);
    let dark = if hit { Color::new(0.48, 0.34, 0.54, 1.0) } else { Color::new(0.10, 0.07, 0.19, 1.0) };
    let edge = Color::new(0.32, 0.17, 0.46, 1.0);
    let top = p + vec3(0.0, 1.90, 0.0);
    let segs = 7;
    for k in 0..segs {
        let a0 = k as f32 * TAU / segs as f32;
        let a1 = (k + 1) as f32 * TAU / segs as f32;
        let r = 0.58;
        let wob = (t * 3.0 + k as f32).sin() * 0.12;
        let b0 = p + vec3(a0.cos() * r, 0.55 + wob, a0.sin() * r);
        let b1 = p + vec3(a1.cos() * r, 0.55 + wob, a1.sin() * r);
        let tail = p + vec3((a0 + a1).cos() * r * 0.55, -0.18 + (t * 2.4 + k as f32 * 1.3).sin() * 0.12, (a0 + a1).sin() * r * 0.55);
        b.tri(top, b1, b0, edge);
        b.tri(b0, b1, tail, dark);
    }
    b.octa(p + vec3(0.0, 1.18, 0.0), 0.34, 0.55, 0.34, dark);
    let eye = Color::new(1.0, 0.35, 0.55, 1.0);
    let f = p + rot(yaw, vec3(0.0, 1.46, -0.45));
    b.box_emit(f + vec3(-0.20, -0.05, 0.0), f + vec3(-0.08, 0.05, 0.06), eye);
    b.box_emit(f + vec3(0.08, -0.05, 0.0), f + vec3(0.20, 0.05, 0.06), eye);
    b.finish()
}

/// Pengembara lain (pemain remote): jubah, tudung, lampion.
pub fn traveler(env: &Env, pos: Vec3, yaw: f32, phase: f32, tint: Color) -> Vec<Mesh> {
    let mut b = Builder::new(env);
    let cloak = mixc(tint, Color::new(0.10, 0.11, 0.18, 1.0), 0.55);
    let bob = (phase * 2.0).sin() * 0.03;
    b.cone(pos, 0.44, 1.45, 8, cloak);
    b.cyl(pos + vec3(0.0, 0.92, 0.0), 0.31, 0.27, 0.10, 8, tint, tint);
    lbox(&mut b, pos, yaw, vec3(0.0, 1.24, 0.0), vec3(0.64, 0.22, 0.36), cloak);
    b.octa(pos + vec3(0.0, 1.62 + bob, 0.0), 0.25, 0.30, 0.25, cloak);
    let hand = pos + rot(yaw, vec3(0.44, 1.02, -0.24));
    let lamp = Color::new(1.0, 0.82, 0.5, 1.0);
    b.box_emit(hand - vec3(0.09, 0.09, 0.09), hand + vec3(0.09, 0.09, 0.09), lamp);
    b.finish()
}
