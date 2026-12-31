//! Efek 2D: langit berbintang, bulan, pendar lampu, hujan, debu, dan lapisan sinematik.

use macroquad::prelude::*;

#[path = "fx/weather.rs"]
mod weather;
pub use weather::*;

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    (((x >> 22) ^ x) & 0xffff) as f32 / 65535.0
}

/// Gradasi vertikal sederhana dengan mesh 2D.
pub fn grad_quad(x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    let v = [
        Vertex::new(x, y, 0.0, 0.0, 0.0, top),
        Vertex::new(x + w, y, 0.0, 1.0, 0.0, top),
        Vertex::new(x + w, y + h, 0.0, 1.0, 1.0, bot),
        Vertex::new(x, y + h, 0.0, 0.0, 1.0, bot),
    ];
    let idx = [0u16, 1, 2, 0, 2, 3];
    draw_mesh(&Mesh { vertices: v.to_vec(), indices: idx.to_vec(), texture: None });
}

/// Langit malam: gradasi, bintang berkelip, bulan bercincin, dan pita cahaya.
pub fn draw_sky(w: f32, h: f32, t: f32, warm: f32, horizon_y: f32) {
    let top = Color::new(0.015, 0.02, 0.06, 1.0);
    let mid = Color::new(0.055, 0.045, 0.15, 1.0);
    let low = Color::new(0.16 + 0.25 * warm, 0.08 + 0.16 * warm, 0.22 + 0.10 * warm, 1.0);
    grad_quad(0.0, 0.0, w, h * horizon_y * 0.62, top, mid);
    grad_quad(0.0, h * horizon_y * 0.62, w, h * horizon_y * 0.38, mid, low);
    // Pita horizon warna magenta/cyan.
    let band = Color::new(0.55, 0.22, 0.55, 0.20 + 0.10 * warm);
    grad_quad(0.0, h * horizon_y - h * 0.05, w, h * 0.05, Color::new(band.r, band.g, band.b, 0.0), band);
    draw_rectangle(0.0, h * horizon_y, w, h * (1.0 - horizon_y), Color::new(0.02, 0.025, 0.06, 1.0));

    // Bintang.
    for i in 0..110u32 {
        let sx = hash(i * 3 + 1) * w;
        let sy = hash(i * 3 + 2) * h * (horizon_y - 0.06);
        let tw = 0.45 + 0.55 * (t * (0.6 + hash(i * 3 + 3) * 1.8) + hash(i + 77) * 6.28).sin().abs();
        let r = 0.7 + hash(i + 501) * 1.4;
        let c = Color::new(0.82, 0.90, 1.0, 0.75 * tw);
        draw_circle(sx, sy, r, c);
    }

    // Bulan / planet bercincin.
    let mx = w * 0.74;
    let my = h * (horizon_y - 0.10);
    let mr = h * 0.085;
    draw_circle(mx, my, mr * 3.4, Color::new(0.35, 0.30, 0.75, 0.055));
    draw_circle(mx, my, mr * 1.9, Color::new(0.50, 0.42, 0.95, 0.08));
    draw_circle(mx, my, mr, Color::new(0.86, 0.86, 1.0, 0.95));
    draw_circle(mx - mr * 0.25, my - mr * 0.2, mr * 0.55, Color::new(0.96, 0.95, 1.0, 0.9));
    // Cincin.
    let ring_col = Color::new(0.68, 0.55, 1.0, 0.55);
    for k in 0..3 {
        let rx = mr * (1.55 + 0.18 * k as f32);
        let ry = mr * (0.34 + 0.05 * k as f32);
        let n = 46;
        for s in 0..n {
            let a0 = s as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (s + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let tilt: f32 = -0.28;
            let p = |a: f32| (mx + a.cos() * rx * tilt.cos() - a.sin() * ry * tilt.sin(), my + a.cos() * rx * tilt.sin() + a.sin() * ry * tilt.cos());
            let (x0, y0) = p(a0);
            let (x1, y1) = p(a1);
            draw_line(x0, y0, x1, y1, 1.6 * (h / 720.0).max(0.6), ring_col);
        }
    }
}

/// Pendar bulat untuk lampu. `r` dalam piksel layar.
pub fn draw_glow(x: f32, y: f32, r: f32, c: Color, strength: f32) {
    if r < 0.5 || strength <= 0.01 {
        return;
    }
    let a = strength.clamp(0.0, 1.0);
    draw_circle(x, y, r, Color::new(c.r, c.g, c.b, 0.055 * a));
    draw_circle(x, y, r * 0.62, Color::new(c.r, c.g, c.b, 0.085 * a));
    draw_circle(x, y, r * 0.34, Color::new(c.r, c.g, c.b, 0.20 * a));
    draw_circle(x, y, r * 0.16, Color::new(c.r.lerp(1.0, 0.55), c.g.lerp(1.0, 0.55), c.b.lerp(1.0, 0.55), 0.55 * a));
    draw_circle(x, y, r * 0.055, Color::new(1.0, 1.0, 1.0, 0.85 * a));
}

