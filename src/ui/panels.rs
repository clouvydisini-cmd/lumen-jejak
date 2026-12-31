//! Panel kenangan dan layar jeda.

use super::*;
use crate::story::Memory;

impl Ui {
    pub fn draw_memory(&self, idx: usize, mem: &Memory, t: f32, touch: bool) -> Rect {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        draw_rectangle(0.0, 0.0, w * s, h * s, Color::new(0.0, 0.0, 0.02, 0.66));
        let cw = (w * 0.66).min(860.0);
        let ch = 430.0;
        let cx = w * 0.5 - cw * 0.5;
        let cy = h * 0.5 - ch * 0.5 - 6.0;
        let slide = (1.0 - (t * 4.0).min(1.0)) * 18.0;
        let cy = cy + slide;
        self.panel(cx, cy, cw, ch, 0.90);
        self.border(cx, cy, cw, ch, 1.4, Color::new(C_CYAN.r, C_CYAN.g, C_CYAN.b, 0.55));
        draw_rectangle(cx * s, cy * s, cw * s, 3.0 * s, C_CYAN);
        draw_rectangle((cx + 0.0) * s, (cy + ch - 3.0) * s, cw * s, 3.0 * s, C_MAGENTA);

        self.tracked(&format!("PERCIKAN {} / 4", idx + 1), cx + 46.0, cy + 34.0, 13.0, C_CYAN, true, 4.0, 0);
        self.tracked(mem.title, cx + 46.0, cy + 58.0, 40.0, C_FG, true, 3.0, 0);
        draw_rectangle((cx + 46.0) * s, (cy + 116.0) * s, (cw - 92.0) * s, 1.2 * s, Color::new(0.4, 0.48, 0.7, 0.6));
        self.tracked(&format!("KENANGAN: {}", mem.speaker), cx + 46.0, cy + 128.0, 13.0, C_AMBER, true, 3.0, 0);

        let mut y = cy + 166.0;
        let size = 22.0;
        for (i, raw) in mem.lines.iter().enumerate() {
            let lt = t - 0.25 - i as f32 * 0.45;
            if lt <= 0.0 {
                continue;
            }
            let a = (lt * 3.0).min(1.0);
            for line in self.wrap(raw, cw - 100.0, size, false) {
                self.text(&line, cx + 46.0, y, size, Color::new(0.94, 0.95, 1.0, a), false, 0);
                y += size * 1.30;
            }
            y += 8.0;
        }

        let bw = 230.0;
        let bh = 48.0;
        let bx = cx + cw * 0.5 - bw * 0.5;
        let by = cy + ch - 68.0;
        self.button(bx, by, bw, bh, if touch { "LANJUT" } else { "LANJUT  [ E ]" }, C_CYAN, true);
        Rect::new(bx * s, by * s, bw * s, bh * s)
    }

    // ---------- Jeda ----------

    pub fn draw_pause(&self) -> (Rect, Rect) {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        draw_rectangle(0.0, 0.0, w * s, h * s, Color::new(0.0, 0.0, 0.03, 0.72));
        let cw = 520.0;
        let ch = 330.0;
        let cx = w * 0.5 - cw * 0.5;
        let cy = h * 0.5 - ch * 0.5;
        self.panel(cx, cy, cw, ch, 0.92);
        self.border(cx, cy, cw, ch, 1.4, Color::new(0.45, 0.55, 0.8, 0.6));
        self.tracked("JEDA", w * 0.5, cy + 34.0, 34.0, C_FG, true, 8.0, 1);
        self.text("Cerita menunggumu.", w * 0.5, cy + 86.0, 16.0, C_DIM, false, 1);
        let bw = 360.0;
        let resume = Rect::new((w * 0.5 - bw * 0.5) * s, (cy + 140.0) * s, bw * s, 52.0 * s);
        self.button(w * 0.5 - bw * 0.5, cy + 140.0, bw, 52.0, "LANJUTKAN", C_CYAN, true);
        let quit = Rect::new((w * 0.5 - bw * 0.5) * s, (cy + 212.0) * s, bw * s, 46.0 * s);
        self.button(w * 0.5 - bw * 0.5, cy + 212.0, bw, 46.0, "KELUAR KE JUDUL", C_MAGENTA, false);
        self.text("Tidak ada simpan otomatis. Satu perjalanan sekitar 10 menit.", w * 0.5, cy + 274.0, 13.0, Color::new(0.55, 0.6, 0.75, 0.8), false, 1);
        (resume, quit)
    }

}
