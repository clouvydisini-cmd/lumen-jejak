//! Layar judul dan epilog.

use super::*;

impl Ui {
    pub fn draw_title(&self, t: f32, on_android: bool) -> (Rect, Rect) {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let cx = w * 0.5;
        // Judul.
        let pulse = 0.92 + 0.08 * (t * 1.3).sin();
        self.tracked("LUMEN", cx, h * 0.17, 112.0, Color::new(0.45, 0.92, 1.0, 0.16 * pulse), true, 20.0 + 2.0, 1);
        self.tracked("LUMEN", cx, h * 0.17, 112.0, Color::new(0.93, 0.97, 1.0, 0.97), true, 20.0, 1);
        self.tracked("JEJAK TERAKHIR", cx, h * 0.345, 27.0, C_CYAN, true, 11.0, 1);
        let ly = h * 0.402;
        draw_rectangle((cx - 150.0) * s, ly * s, 96.0 * s, 1.5 * s, Color::new(1.0, 0.45, 0.72, 0.8));
        draw_rectangle((cx + 54.0) * s, ly * s, 96.0 * s, 1.5 * s, Color::new(1.0, 0.45, 0.72, 0.8));
        draw_circle(cx * s, (ly + 0.75) * s, 3.0 * s, C_MAGENTA);
        self.text("GAME CERITA ORANG PERTAMA - 3D", cx, h * 0.428, 14.0, C_DIM, false, 1);

        let bw = 330.0;
        let bh = 60.0;
        let start = Rect::new((cx - bw * 0.5) * s, h * 0.585 * s, bw * s, bh * s);
        self.button(cx - bw * 0.5, h * 0.585, bw, bh, "MULAI PERJALANAN", C_CYAN, true);
        let qw = 240.0;
        let quit = Rect::new((cx - qw * 0.5) * s, h * 0.725 * s, qw * s, 46.0 * s);
        self.button(cx - qw * 0.5, h * 0.725, qw, 46.0, "KELUAR", C_MAGENTA, false);

        let hint = if on_android { "JOYSTICK KIRI: GERAK   -   GESER KANAN: LIHAT   -   TOMBOL: AMBIL / PAKAI" } else { "W A S D: GERAK   -   MOUSE: LIHAT   -   E: AMBIL / PAKAI   -   SHIFT: LARI" };
        self.text(hint, cx, h * 0.83, 13.0, Color::new(0.62, 0.68, 0.84, 0.85), false, 1);
        self.text("Empat percikan kenangan menunggu di kota yang padam.", cx, h * 0.875, 15.0, Color::new(0.8, 0.86, 1.0, 0.75), false, 1);
        self.text("v1.0  -  Rust + macroquad", 24.0, h - 34.0, 12.0, Color::new(0.5, 0.56, 0.72, 0.7), false, 0);
        (start, quit)
    }

}


impl Ui {
    pub fn draw_ending(&self, t: f32, lines: &[&str], show_replay: bool, touch: bool) -> Option<Rect> {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let cx = w * 0.5;
        // Baris epilog muncul bergantian.
        let start = 1.2;
        let gap = 2.6;
        for (i, line) in lines.iter().enumerate() {
            let at = start + i as f32 * gap;
            if t < at {
                continue;
            }
            let a = ((t - at) * 1.4).min(1.0);
            let is_last = i == lines.len() - 1;
            let size = if is_last { 30.0 } else { 24.0 };
            let col = if is_last { Color::new(0.93, 0.97, 1.0, a) } else { Color::new(0.88, 0.92, 1.0, a * 0.95) };
            let y = h * 0.30 + i as f32 * 86.0;
            if is_last {
                self.tracked(line, cx, y, size, col, true, 8.0, 1);
            } else {
                for (k, wrapped) in self.wrap(line, w * 0.62, size, false).iter().enumerate() {
                    self.text(wrapped, cx, y + k as f32 * size * 1.3, size, col, false, 1);
                }
            }
        }
        if show_replay {
            let bw = 320.0;
            let bh = 52.0;
            let bx = cx - bw * 0.5;
            let by = h * 0.76;
            self.button(bx, by, bw, bh, if touch { "MAINKAN LAGI" } else { "MAINKAN LAGI  [ ENTER ]" }, C_CYAN, true);
            self.text("Terima kasih sudah bermain.", cx, h * 0.855, 15.0, Color::new(0.7, 0.76, 0.9, 0.85), false, 1);
            return Some(Rect::new(bx * s, by * s, bw * s, bh * s));
        }
        None
    }
}
