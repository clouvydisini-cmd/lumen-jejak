//! Hujan, debu, kabut, vignette, dan kilatan layar.

use super::*;

/// Hujan diagonal tipis.
pub fn draw_rain(w: f32, h: f32, t: f32, amount: f32, slant: f32) {
    if amount <= 0.01 {
        return;
    }
    let count = (90.0 * amount) as u32;
    for i in 0..count {
        let seed = i * 7 + 13;
        let speed = 1.1 + hash(seed) * 0.9;
        let x0 = hash(seed + 1) * (w * 1.3) - w * 0.15;
        let y0 = ((hash(seed + 2) + t * speed) % 1.0) * h * 1.1 - h * 0.05;
        let len = 16.0 + hash(seed + 3) * 34.0;
        let dx = slant * len;
        draw_line(x0, y0, x0 + dx, y0 - len, 1.0, Color::new(0.62, 0.78, 1.0, 0.10 + 0.10 * hash(seed + 4)));
    }
}

/// Debu cahaya yang melayang di layar.
pub fn draw_dust(w: f32, h: f32, t: f32, tint: Color, amount: f32) {
    let count = (46.0 * amount) as u32;
    for i in 0..count {
        let seed = i * 11 + 5;
        let bx = hash(seed) * w;
        let by = hash(seed + 1) * h;
        let sp = 0.15 + hash(seed + 2) * 0.3;
        let x = (bx + (t * sp * 22.0 + (t * 0.7 + hash(seed + 3) * 6.28).sin() * 26.0)) % w;
        let y = (by - t * sp * 16.0 + h * 4.0) % h;
        let r = 1.0 + hash(seed + 4) * 1.8;
        let tw = 0.4 + 0.6 * (t * 1.3 + hash(seed + 5) * 6.28).sin().abs();
        draw_circle(x, y, r, Color::new(tint.r, tint.g, tint.b, 0.16 * tw * amount));
    }
}

/// Vignette gelap di keempat sudut + garis halus seperti kaca.
pub fn draw_vignette(w: f32, h: f32) {
    let d = Color::new(0.0, 0.0, 0.01, 0.62);
    let z = Color::new(0.0, 0.0, 0.01, 0.0);
    let bw = w * 0.22;
    let bh = h * 0.26;
    // Kiri.
    let v = [
        Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, d),
        Vertex::new(bw, 0.0, 0.0, 0.0, 0.0, z),
        Vertex::new(bw, h, 0.0, 0.0, 0.0, z),
        Vertex::new(0.0, h, 0.0, 0.0, 0.0, d),
    ];
    draw_mesh(&Mesh { vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    // Kanan.
    let v = [
        Vertex::new(w - bw, 0.0, 0.0, 0.0, 0.0, z),
        Vertex::new(w, 0.0, 0.0, 0.0, 0.0, d),
        Vertex::new(w, h, 0.0, 0.0, 0.0, d),
        Vertex::new(w - bw, h, 0.0, 0.0, 0.0, z),
    ];
    draw_mesh(&Mesh { vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    // Atas.
    let v = [
        Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, d),
        Vertex::new(w, 0.0, 0.0, 0.0, 0.0, d),
        Vertex::new(w, bh, 0.0, 0.0, 0.0, z),
        Vertex::new(0.0, bh, 0.0, 0.0, 0.0, z),
    ];
    draw_mesh(&Mesh { vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    // Bawah.
    let v = [
        Vertex::new(0.0, h - bh, 0.0, 0.0, 0.0, z),
        Vertex::new(w, h - bh, 0.0, 0.0, 0.0, z),
        Vertex::new(w, h, 0.0, 0.0, 0.0, d),
        Vertex::new(0.0, h, 0.0, 0.0, 0.0, d),
    ];
    draw_mesh(&Mesh { vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// Kabut tipis di bagian bawah layar untuk kesan kedalaman.
pub fn draw_fog(w: f32, h: f32, tint: Color, strength: f32) {
    let top = Color::new(tint.r, tint.g, tint.b, 0.0);
    let bot = Color::new(tint.r, tint.g, tint.b, strength);
    grad_quad(0.0, h * 0.62, w, h * 0.38, top, bot);
}

/// Kilatan layar penuh (fade masuk/keluar, ledakan cahaya).
pub fn draw_flash(w: f32, h: f32, c: Color) {
    if c.a > 0.002 {
        draw_rectangle(0.0, 0.0, w, h, c);
    }
}

/// Cahaya melingkar lembut di sekitar titik (mis. saat percikan diambil).
pub fn draw_ring_flash(cx: f32, cy: f32, radius: f32, c: Color) {
    if c.a <= 0.002 {
        return;
    }
    draw_circle(cx, cy, radius, Color::new(c.r, c.g, c.b, c.a * 0.25));
    draw_circle_lines(cx, cy, radius * 0.78, 2.0, Color::new(c.r, c.g, c.b, c.a * 0.7));
}
