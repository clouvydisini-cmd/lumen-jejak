//! Efek 2D: langit dinamis (fajar/siang/senja/malam), matahari, bulan, bintang, awan,
//! siluet gunung, debu, kunang-kunang, hujan, kabut, dan lapisan sinematik.

use crate::world::{Mood, Palette, World};
use macroquad::prelude::*;
use std::f32::consts::TAU;

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    (((x >> 22) ^ x) & 0xffff) as f32 / 65535.0
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mixc(a: Color, b: Color, t: f32) -> Color {
    Color::new(mix(a.r, b.r, t), mix(a.g, b.g, t), mix(a.b, b.b, t), mix(a.a, b.a, t))
}

/// Gradasi vertikal.
pub fn grad_quad(x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    let (sw, sh) = (screen_width(), screen_height());
    let (x, y, w, h) = (x * sw, y * sh, w * sw, h * sh);
    let mesh = Mesh {
        vertices: vec![
            Vertex { position: vec3(x, y, 0.0), uv: vec2(0.0, 0.0), color: top.into(), normal: Vec4::ZERO },
            Vertex { position: vec3(x + w, y, 0.0), uv: vec2(1.0, 0.0), color: top.into(), normal: Vec4::ZERO },
            Vertex { position: vec3(x + w, y + h, 0.0), uv: vec2(1.0, 1.0), color: bot.into(), normal: Vec4::ZERO },
            Vertex { position: vec3(x, y + h, 0.0), uv: vec2(0.0, 1.0), color: bot.into(), normal: Vec4::ZERO },
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mesh);
}

/// Pendar bulat untuk lampu. `r` dalam piksel layar.
pub fn draw_glow(x: f32, y: f32, r: f32, c: Color, strength: f32) {
    if r < 0.5 || strength <= 0.01 {
        return;
    }
    let a = strength.clamp(0.0, 1.0);
    draw_circle(x, y, r, Color::new(c.r, c.g, c.b, 0.05 * a));
    draw_circle(x, y, r * 0.62, Color::new(c.r, c.g, c.b, 0.085 * a));
    draw_circle(x, y, r * 0.34, Color::new(c.r, c.g, c.b, 0.18 * a));
    draw_circle(x, y, r * 0.16, Color::new(c.r.lerp(1.0, 0.5), c.g.lerp(1.0, 0.5), c.b.lerp(1.0, 0.5), 0.5 * a));
    draw_circle(x, y, r * 0.05, Color::new(1.0, 1.0, 1.0, 0.8 * a));
}

/// Seberapa "siang" saat ini: 0 = malam, 1 = siang.
pub fn daylight(time: f32, dawn: f32) -> f32 {
    let s = (time * TAU).sin();
    let d = ((s - 0.02) / 0.34).clamp(0.0, 1.0);
    (d * d * (3.0 - 2.0 * d)).max(dawn)
}

/// Warna langit (atas, bawah) untuk waktu tertentu.
pub fn sky_colors(pal: &Palette, time: f32, dawn: f32) -> (Color, Color) {
    let s = (time * TAU).sin();
    let day = daylight(time, 0.0);
    let dusk = (1.0 - (s.abs() / 0.30).min(1.0)).powi(2);
    let mut top = mixc(pal.night_top, pal.day_top, day);
    let mut bot = mixc(pal.night_bot, pal.day_bot, day);
    top = mixc(top, pal.dusk_top, dusk * 0.85);
    bot = mixc(bot, pal.dusk_bot, dusk * 0.9);
    if dawn > 0.0 {
        let warm_t = Color::new(0.24, 0.36, 0.62, 1.0);
        let warm_b = Color::new(1.0, 0.80, 0.58, 1.0);
        top = mixc(top, warm_t, dawn);
        bot = mixc(bot, warm_b, dawn);
    }
    (top, bot)
}

/// Gambar langit lengkap. `phase` menggeser posisi awan/bintang per dunia.
pub fn draw_sky(w: f32, h: f32, t: f32, time: f32, pal: &Palette, m: Mood, phase: f32, dawn: f32) {
    let (top, bot) = sky_colors(pal, time, dawn);
    let horizon = h * 0.53;
    // Tiga pita gradasi supaya horizon terasa tebal.
    grad_quad(0.0, 0.0, 1.0, horizon / h, top, bot);
    grad_quad(0.0, horizon / h, 1.0, 1.0 - horizon / h, bot, mixc(bot, top, 0.35));

    let s = (time * TAU).sin();
    let day = daylight(time, 0.0);
    let night = 1.0 - day;

    // Bintang.
    if night > 0.05 {
        let count = if m == Mood::Starry { 170 } else { 100 };
        for i in 0..count {
            let x = hash(i * 3 + 1) * w;
            let y = hash(i * 3 + 2) * horizon * 0.92;
            let tw = 0.55 + 0.45 * (t * (0.8 + hash(i) * 2.2) + hash(i * 7) * 6.0).sin();
            let big = hash(i * 5 + 3) > 0.86;
            let r = if big { 2.0 } else { 1.1 };
            draw_circle(x, y, r, Color::new(0.86, 0.92, 1.0, night * tw * 0.9));
            if big {
                draw_circle(x, y, r * 3.0, Color::new(0.6, 0.75, 1.0, night * tw * 0.10));
            }
        }
        // Pita bintang (khusus suasana Malam Bintang).
        if m == Mood::Starry {
            for i in 0..70 {
                let k = i as f32 / 70.0;
                let x = w * (0.1 + 0.8 * k) + hash(i + 500) * 30.0;
                let y = horizon * (0.75 - 0.45 * (k * 3.1 + phase).sin().abs()) + hash(i + 600) * 14.0;
                draw_circle(x, y, 1.2, Color::new(0.8, 0.86, 1.0, night * 0.55));
            }
        }
    }

    // Matahari / bulan.
    let sun_x = w * 0.5 - (time * TAU).cos() * w * 0.42;
    let sun_y = horizon - s * h * 0.52;
    if s > -0.10 {
        let a = ((s + 0.10) / 0.22).clamp(0.0, 1.0);
        let c = mixc(pal.sun, Color::new(1.0, 0.62, 0.36, 1.0), (1.0 - s.abs() / 0.3).clamp(0.0, 1.0));
        draw_glow(sun_x, sun_y, h * 0.30, c, 0.9 * a);
        draw_circle(sun_x, sun_y, h * 0.030, Color::new(1.0, 0.97, 0.88, a));
        draw_circle(sun_x, sun_y, h * 0.042, Color::new(1.0, 0.9, 0.7, 0.25 * a));
    }
    let moon_x = w * 0.5 + (time * TAU).cos() * w * 0.42;
    let moon_y = horizon + s * h * 0.52;
    if s < 0.10 {
        let a = ((0.10 - s) / 0.22).clamp(0.0, 1.0) * night.max(0.35);
        draw_glow(moon_x, moon_y, h * 0.22, pal.moon, 0.55 * a);
        draw_circle(moon_x, moon_y, h * 0.034, Color::new(0.90, 0.94, 1.0, a));
        draw_circle(moon_x + h * 0.014, moon_y - h * 0.008, h * 0.030, mixc(top, pal.night_top, 0.5));
    }

    // Awan lembut bergerak.
    let cloud_col = if dawn > 0.3 { Color::new(1.0, 0.86, 0.78, 1.0) } else { mixc(bot, Color::new(1.0, 1.0, 1.0, 1.0), 0.35) };
    for i in 0..9 {
        let speed = 0.004 + hash(i + 70) * 0.006;
        let cx = fract(hash(i + 10) + t * speed + phase) * (w + 320.0) - 160.0;
        let cy = h * (0.10 + hash(i + 20) * 0.28);
        let cw = w * (0.10 + hash(i + 30) * 0.14);
        let ch = cw * 0.26;
        let a = (0.10 + hash(i + 40) * 0.12) * (0.55 + 0.45 * day);
        for k in 0..5 {
            let ox = (k as f32 - 2.0) * cw * 0.28;
            let oy = (hash(i * 13 + k) - 0.5) * ch * 0.7;
            let rw = cw * (0.32 + hash(i * 17 + k) * 0.25);
            draw_ellipse(cx + ox, cy + oy, rw, ch * (0.6 + hash(i * 19 + k) * 0.4), 0.0, Color::new(cloud_col.r, cloud_col.g, cloud_col.b, a));
        }
    }

    // Siluet gunung jauh (dua lapis).
    let far = mixc(bot, pal.night_top, 0.30 * night + 0.12);
    let near = mixc(bot, pal.night_top, 0.50 * night + 0.30);
    for layer in 0..2 {
        let n = 22;
        let base_y = horizon + if layer == 0 { 4.0 } else { 20.0 };
        let amp = if layer == 0 { h * 0.20 } else { h * 0.125 };
        let col = if layer == 0 { far } else { near };
        for i in 0..n {
            let x0 = w * i as f32 / n as f32;
            let x1 = w * (i + 1) as f32 / n as f32;
            let h0 = (hash(i as u32 + layer as u32 * 100 + (phase * 40.0) as u32) * 0.75 + 0.25) * amp;
            let h1 = (hash(i as u32 + 1 + layer as u32 * 100 + (phase * 40.0) as u32) * 0.75 + 0.25) * amp;
            let peak = base_y - (h0.max(h1) + (h0 - h1).abs() * 0.35);
            draw_triangle(vec2(x0, base_y - h0), vec2(x1, base_y - h1), vec2((x0 + x1) * 0.5, peak - if h0 > h1 { 12.0 } else { 4.0 }), col);
            draw_rectangle(x0, base_y - h0.min(h1), x1 - x0 + 1.0, h + 40.0, col);
        }
    }

    // Pendar hangat di horizon saat fajar/senja.
    let dusk = (1.0 - (s.abs() / 0.26).min(1.0)).powi(2);
    if dusk > 0.02 || dawn > 0.02 {
        let k = (dusk * 0.55 + dawn * 0.8).min(1.0);
        let c = mixc(Color::new(1.0, 0.62, 0.38, 1.0), Color::new(1.0, 0.86, 0.62, 1.0), dawn);
        draw_glow(w * 0.5, horizon, w * 0.55, c, 0.5 * k);
    }
}

/// Butir debu / serbuk sari yang melayang.
pub fn draw_dust(w: f32, h: f32, t: f32, tint: Color, amt: f32) {
    for i in 0..46 {
        let sx = fract(hash(i + 1) + t * (0.006 + hash(i + 2) * 0.01));
        let sy = fract(hash(i + 3) + t * (0.008 + hash(i + 4) * 0.008) + (t * 0.4 + i as f32).sin() * 0.01);
        let x = sx * w;
        let y = sy * h * 0.92;
        let a = (0.12 + hash(i + 5) * 0.30) * amt * (0.6 + 0.4 * (t * 1.7 + i as f32).sin());
        draw_circle(x, y, 1.2 + hash(i + 6) * 2.0, Color::new(tint.r, tint.g, tint.b, a.clamp(0.0, 1.0)));
    }
}

/// Kunang-kunang saat malam.
pub fn draw_fireflies(w: f32, h: f32, t: f32, amt: f32, col: Color) {
    if amt <= 0.02 {
        return;
    }
    for i in 0..30 {
        let bx = hash(i + 900) * w;
        let by = h * (0.42 + hash(i + 901) * 0.5);
        let x = bx + (t * (0.3 + hash(i + 2) * 0.5) + i as f32).sin() * 46.0;
        let y = by + (t * (0.4 + hash(i + 3) * 0.5) + i as f32 * 2.0).cos() * 28.0;
        let blink = ((t * (1.2 + hash(i + 4) * 1.8) + hash(i + 5) * 9.0).sin() * 0.5 + 0.5).powi(3);
        let a = blink * amt;
        draw_circle(x, y, 5.0, Color::new(col.r, col.g, col.b, 0.10 * a));
        draw_circle(x, y, 2.2, Color::new(col.r, col.g, 0.6, 0.30 * a));
        draw_circle(x, y, 1.1, Color::new(1.0, 1.0, 0.85, 0.9 * a));
    }
}

/// Hujan tipis untuk suasana Kabut.
pub fn draw_rain(w: f32, h: f32, t: f32, amt: f32, wind: f32) {
    if amt <= 0.02 {
        return;
    }
    for i in 0..90 {
        let sp = 900.0 + hash(i + 2) * 500.0;
        let x = fract(hash(i + 1) + t * wind * 0.02) * (w + 200.0) - 100.0;
        let y = fract(hash(i + 3) + t * sp / h) * h;
        let len = 16.0 + hash(i + 4) * 16.0;
        let a = (0.10 + hash(i + 5) * 0.16) * amt;
        draw_line(x, y, x + wind * len, y + len, 1.2, Color::new(0.72, 0.86, 0.95, a));
    }
}

/// Kabut tipis di dekat horizon.
pub fn draw_fog(w: f32, h: f32, c: Color, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    let top = Color::new(c.r, c.g, c.b, 0.0);
    let mid = Color::new(c.r, c.g, c.b, alpha);
    grad_quad(0.0, 0.36, 1.0, 0.26, top, mid);
    grad_quad(0.0, 0.62, 1.0, 0.38, mid, Color::new(c.r, c.g, c.b, alpha * 0.25));
}

/// Gelap malam: menutup dunia 3D dengan biru tua transparan. Digambar setelah dunia, sebelum lampu.
pub fn draw_night(w: f32, h: f32, c: Color, alpha: f32) {
    if alpha > 0.005 {
        draw_rectangle(0.0, 0.0, w, h, Color::new(c.r, c.g, c.b, alpha.min(0.85)));
    }
}

pub fn draw_vignette(w: f32, h: f32) {
    let a = Color::new(0.0, 0.0, 0.02, 0.36);
    let z = Color::new(0.0, 0.0, 0.02, 0.0);
    let bw = w * 0.16;
    let bh = h * 0.20;
    grad_quad(0.0, 0.0, 1.0, 0.2, Color::new(0.0, 0.0, 0.02, 0.42), z);
    grad_quad(0.0, 0.8, 1.0, 0.2, z, a);
    let _ = (bw, bh);
}

pub fn draw_flash(w: f32, h: f32, c: Color) {
    if c.a > 0.004 {
        draw_rectangle(0.0, 0.0, w, h, c);
    }
}

/// Tepi merah saat nyawa rendah.
pub fn draw_damage(w: f32, h: f32, amt: f32) {
    let a = amt.clamp(0.0, 1.0);
    if a <= 0.01 {
        return;
    }
    draw_rectangle(0.0, 0.0, w, h * 0.12, Color::new(0.7, 0.05, 0.06, 0.35 * a));
    draw_rectangle(0.0, h * 0.88, w, h * 0.12, Color::new(0.7, 0.05, 0.06, 0.35 * a));
    draw_rectangle(0.0, 0.0, w * 0.06, h, Color::new(0.7, 0.05, 0.06, 0.30 * a));
    draw_rectangle(w * 0.94, 0.0, w * 0.06, h, Color::new(0.7, 0.05, 0.06, 0.30 * a));
}

/// Untuk dunia tertentu: ambil palet dan suasana.
pub fn world_sky(world: &World, w: f32, h: f32, t: f32, time: f32, dawn: f32) {
    draw_sky(w, h, t, time, &world.pal, world.mood, world.seed as f32 * 0.001, dawn);
}
