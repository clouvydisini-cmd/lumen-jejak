//! Teks, tombol, HUD, dan layar-layar cerita. Semua label memakai ASCII.

use macroquad::prelude::*;
use macroquad::text::{load_ttf_font_from_bytes, measure_text, Font, TextParams};

pub const C_CYAN: Color = Color::new(0.45, 0.92, 1.0, 1.0);
pub const C_MAGENTA: Color = Color::new(1.0, 0.45, 0.72, 1.0);
pub const C_AMBER: Color = Color::new(1.0, 0.78, 0.45, 1.0);
pub const C_FG: Color = Color::new(0.93, 0.95, 1.0, 1.0);
pub const C_DIM: Color = Color::new(0.62, 0.68, 0.84, 1.0);

#[path = "ui/hud.rs"]
mod hud;
#[path = "ui/screens.rs"]
mod screens;
#[path = "ui/overlay.rs"]
mod overlay;
#[path = "ui/panels.rs"]
mod panels;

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
            (y + size * 0.70) * self.s,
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
            draw_text_ex(&*piece, cur, (y + size * 0.70) * self.s, TextParams { font: Some(font), font_size: px, font_scale: 1.0, color, ..Default::default() });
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
        draw_rectangle(x * self.s, y * self.s, w * self.s, h * self.s, Color::new(0.02, 0.03, 0.08, alpha));
    }

    pub fn border(&self, x: f32, y: f32, w: f32, h: f32, thick: f32, c: Color) {
        let s = self.s;
        draw_rectangle(x * s, y * s, w * s, thick * s, c);
        draw_rectangle(x * s, (y + h - thick) * s, w * s, thick * s, c);
        draw_rectangle(x * s, y * s, thick * s, h * s, c);
        draw_rectangle((x + w - thick) * s, y * s, thick * s, h * s, c);
    }

    pub fn hit(&self, r: Rect, taps: &[Vec2]) -> bool {
        taps.iter().any(|p| p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h)
    }

    fn button(&self, x: f32, y: f32, w: f32, h: f32, label: &str, accent: Color, primary: bool) {
        let s = self.s;
        let (px, py, pw, ph) = (x * s, y * s, w * s, h * s);
        let fill = if primary { Color::new(accent.r, accent.g, accent.b, 0.20) } else { Color::new(0.04, 0.06, 0.12, 0.62) };
        draw_rectangle(px, py, pw, ph, fill);
        let t = 1.6 * s;
        let line = if primary { accent } else { Color::new(0.45, 0.52, 0.72, 0.75) };
        draw_rectangle(px, py, pw, t, line);
        draw_rectangle(px, py + ph - t, pw, t, line);
        draw_rectangle(px, py, t, ph, line);
        draw_rectangle(px + pw - t, py, t, ph, line);
        if primary {
            draw_rectangle(px + 10.0 * s, py + 10.0 * s, 3.0 * s, ph - 20.0 * s, accent);
        }
        let size = if primary { 26.0 } else { 20.0 };
        let tw = self.tw(label, size, true);
        self.text(label, x + w * 0.5 - tw * 0.5, y + (h - size * 0.98) * 0.5, size, if primary { C_FG } else { C_DIM }, true, 0);
    }

}
