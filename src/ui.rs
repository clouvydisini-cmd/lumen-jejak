//! Teks, tombol, keyboard layar, dan layar-layar UI. Semua label memakai ASCII.

use macroquad::prelude::*;
use macroquad::text::{load_ttf_font_from_bytes, measure_text, Font, TextParams};

pub const C_CYAN: Color = Color::new(0.55, 0.92, 1.0, 1.0);
pub const C_GOLD: Color = Color::new(1.0, 0.82, 0.52, 1.0);
pub const C_ROSE: Color = Color::new(1.0, 0.50, 0.62, 1.0);
pub const C_FG: Color = Color::new(0.94, 0.96, 1.0, 1.0);
pub const C_DIM: Color = Color::new(0.64, 0.70, 0.84, 1.0);
pub const C_BAD: Color = Color::new(1.0, 0.42, 0.40, 1.0);

pub mod hud;
pub mod menu;
pub mod panels;

use menu::*;
use panels::*;

/// Tombol keyboard layar.
#[derive(Clone, Copy, Debug)]
pub enum KKey {
    Ch(char),
    Back,
    Done,
}

pub struct Ui {
    pub w: f32,
    pub h: f32,
    pub s: f32,
    bold: Font,
    semi: Font,
}

impl Ui {
    pub fn new() -> Self {
        let bold = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Rajdhani-Bold.ttf")).expect("font bold");
        let semi = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Rajdhani-SemiBold.ttf")).expect("font semi");
        Self { w: screen_width(), h: screen_height(), s: 1.0, bold, semi }
    }

    pub fn begin_frame(&mut self) {
        self.w = screen_width();
        self.h = screen_height();
        self.s = (self.h / 720.0).max(0.4);
    }

    pub fn uw(&self) -> f32 {
        self.w / self.s
    }

    pub fn uh(&self) -> f32 {
        self.h / self.s
    }

    fn font(&self, bold: bool) -> &Font {
        if bold {
            &self.bold
        } else {
            &self.semi
        }
    }

    fn px(&self, size: f32) -> u16 {
        ((size * self.s).round()).max(1.0) as u16
    }

    pub fn tw(&self, text: &str, size: f32, bold: bool) -> f32 {
        measure_text(text, Some(self.font(bold)), self.px(size), 1.0).width / self.s
    }

    /// `align`: 0 = kiri, 1 = tengah, 2 = kanan. `y` = tepi atas baris.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool, align: u8) -> f32 {
        let width = self.tw(text, size, bold);
        let left = match align {
            1 => x - width * 0.5,
            2 => x - width,
            _ => x,
        };
        draw_text_ex(
            text,
            left * self.s,
            (y + size * 0.72) * self.s,
            TextParams { font: Some(self.font(bold)), font_size: self.px(size), font_scale: 1.0, color, ..Default::default() },
        );
        width
    }

    /// Teks dengan jarak antar huruf, untuk logo dan label kecil.
    pub fn tracked(&self, text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool, tracking: f32, align: u8) -> f32 {
        let font = self.font(bold);
        let px = self.px(size);
        let track = tracking * self.s;
        let mut total = 0.0;
        for ch in text.chars() {
            let mut buf = [0u8; 4];
            total += measure_text(ch.encode_utf8(&mut buf), Some(font), px, 1.0).width + track;
        }
        if !text.is_empty() {
            total -= track;
        }
        let mut cur = x * self.s
            - match align {
                1 => total * 0.5,
                2 => total,
                _ => 0.0,
            };
        for ch in text.chars() {
            let mut buf = [0u8; 4];
            let piece = ch.encode_utf8(&mut buf);
            let w = measure_text(&*piece, Some(font), px, 1.0).width;
            draw_text_ex(&*piece, cur, (y + size * 0.72) * self.s, TextParams { font: Some(font), font_size: px, font_scale: 1.0, color, ..Default::default() });
            cur += w + track;
        }
        total / self.s
    }

    pub fn wrap(&self, text: &str, max_w: f32, size: f32, bold: bool) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in text.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if self.tw(&cand, size, bold) > max_w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        draw_rectangle(x * self.s, y * self.s, w * self.s, h * self.s, Color::new(0.025, 0.03, 0.07, alpha));
    }

    pub fn border(&self, x: f32, y: f32, w: f32, h: f32, thick: f32, c: Color) {
        let s = self.s;
        draw_rectangle(x * s, y * s, w * s, thick * s, c);
        draw_rectangle(x * s, (y + h - thick) * s, w * s, thick * s, c);
        draw_rectangle(x * s, y * s, thick * s, h * s, c);
        draw_rectangle((x + w - thick) * s, y * s, thick * s, h * s, c);
    }

    pub fn hit(&self, r: Rect, taps: &[Vec2]) -> bool {
        r.w > 0.0 && r.h > 0.0 && taps.iter().any(|p| p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h)
    }

    /// Tombol teks. Mengembalikan Rect dalam koordinat piksel layar.
    pub fn button(&self, x: f32, y: f32, w: f32, h: f32, label: &str, accent: Color, primary: bool, enabled: bool) -> Rect {
        let s = self.s;
        let (px, py, pw, ph) = (x * s, y * s, w * s, h * s);
        let fill = if primary { Color::new(accent.r, accent.g, accent.b, 0.20) } else { Color::new(0.04, 0.06, 0.12, 0.66) };
        draw_rectangle(px, py, pw, ph, fill);
        let t = 1.6 * s;
        let line = if !enabled {
            Color::new(0.36, 0.40, 0.52, 0.55)
        } else if primary {
            accent
        } else {
            Color::new(0.48, 0.55, 0.75, 0.8)
        };
        draw_rectangle(px, py, pw, t, line);
        draw_rectangle(px, py + ph - t, pw, t, line);
        draw_rectangle(px, py, t, ph, line);
        draw_rectangle(px + pw - t, py, t, ph, line);
        if primary && enabled {
            draw_rectangle(px + 10.0 * s, py + 10.0 * s, 3.0 * s, ph - 20.0 * s, accent);
        }
        let size = if primary { 24.0 } else { 19.0 };
        let tw = self.tw(label, size, true);
        let col = if !enabled { Color::new(0.5, 0.54, 0.64, 0.8) } else if primary { C_FG } else { C_DIM };
        self.text(label, x + w * 0.5 - tw * 0.5, y + (h - size * 0.98) * 0.5, size, col, true, 0);
        Rect::new(px, py, pw, ph)
    }

    /// Kotak teks (input). `focused` memberi garis aksen.
    pub fn field(&self, x: f32, y: f32, w: f32, h: f32, label: &str, value: &str, focused: bool, secret: bool) -> Rect {
        let s = self.s;
        self.panel(x, y, w, h, 0.62);
        self.border(x, y, w, h, if focused { 2.0 } else { 1.2 }, if focused { C_GOLD } else { Color::new(0.40, 0.46, 0.64, 0.7) });
        self.tracked(label, x + 12.0, y - 18.0, 12.0, if focused { C_GOLD } else { C_DIM }, true, 2.5, 0);
        let shown = if secret { "*".repeat(value.chars().count()) } else { value.to_owned() };
        let shown = if shown.is_empty() && !focused { "(kosong)".to_owned() } else { shown };
        let cursor = if focused && ((get_time() * 2.0) as i32) % 2 == 0 { "_" } else { "" };
        let col = if value.is_empty() && !focused { Color::new(0.5, 0.55, 0.68, 0.7) } else { C_FG };
        self.text(&format!("{shown}{cursor}"), x + 14.0, y + (h - 22.0) * 0.5, 22.0, col, true, 0);
        Rect::new(x * s, y * s, w * s, h * s)
    }

    /// Gambar keyboard layar (untuk Android / sentuh). Mengisi `out` dengan tombol.
    pub fn keyboard(&self, out: &mut Vec<(Rect, KKey)>, top: f32) {
        let s = self.s;
        let (w, h) = (self.uw(), self.uh());
        let rows: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm_.-"];
        let kw = ((w * 0.86) / 10.0).min(58.0);
        let kh = 38.0;
        let gap = 6.0;
        let total_h = 4.0 * (kh + gap) + 18.0;
        self.panel(w * 0.5 - (kw * 10.0 + gap * 9.0) * 0.5 - 14.0, top - 8.0, kw * 10.0 + gap * 9.0 + 28.0, total_h, 0.72);
        for (r, row) in rows.iter().enumerate() {
            let n = row.chars().count() as f32;
            let rw = n * kw + (n - 1.0) * gap;
            let x0 = w * 0.5 - rw * 0.5;
            let y = top + r as f32 * (kh + gap);
            for (i, ch) in row.chars().enumerate() {
                let x = x0 + i as f32 * (kw + gap);
                let rect = self.button(x, y, kw, kh, &ch.to_ascii_uppercase().to_string(), C_CYAN, false, true);
                out.push((rect, KKey::Ch(ch)));
            }
        }
        // Baris bawah: HAPUS dan SELESAI.
        let y = top + 3.0 * (kh + gap);
        let bw = (kw * 4.0 + gap * 3.0);
        let x0 = w * 0.5 - bw - gap * 0.5;
        out.push((self.button(x0, y, bw, kh, "HAPUS", C_ROSE, false, true), KKey::Back));
        out.push((self.button(x0 + bw + gap, y, bw, kh, "SELESAI", C_GOLD, true, true), KKey::Done));
        let _ = (h, s);
    }
}
