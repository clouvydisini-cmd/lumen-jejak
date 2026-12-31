//! Subtitle narasi.

use super::*;

impl Ui {
    // ---------- Subtitle ----------

    pub fn draw_subtitle(&self, speaker: &str, text: &str, age: f32) {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let size = 23.0;
        let lines = self.wrap(text, w * 0.68, size, true);
        let shown = (age * 46.0) as usize;
        let mut budget = shown;
        let lh = size * 1.28;
        let total_h = lines.len() as f32 * lh + 2.0 * 0.0;
        let top = h - 74.0 - total_h;
        let sp_col = match speaker {
            "LUMEN" | "KOTA" => C_CYAN,
            "IBU" => C_AMBER,
            _ => C_MAGENTA,
        };
        let sw = self.tw(speaker, 13.0, true);
        self.panel(w * 0.5 - sw * 0.5 - 22.0, top - 30.0, sw + 44.0, 22.0, 0.0);
        self.tracked(speaker, w * 0.5, top - 30.0, 13.0, sp_col, true, 4.0, 1);
        for (i, line) in lines.iter().enumerate() {
            let n = line.chars().count();
            let take = budget.min(n);
            budget = budget.saturating_sub(n);
            if take == 0 {
                break;
            }
            let part: String = line.chars().take(take).collect();
            let lw = self.tw(line, size, true);
            let x = w * 0.5 - lw * 0.5;
            let y = top + i as f32 * lh;
            // Latar gelap tipis per baris.
            draw_rectangle((w * 0.5 - lw * 0.5 - 16.0) * s, (y + 1.0) * s, (lw + 32.0) * s, (size * 1.05) * s, Color::new(0.0, 0.0, 0.02, 0.42));
            self.text(&part, x, y, size, Color::new(0.97, 0.98, 1.0, 1.0), true, 0);
        }
        if budget > 0 && age > 0.3 {
            let a = 0.45 + 0.45 * (age * 4.0).sin().abs();
            self.text(">>", w * 0.5, top + lines.len() as f32 * lh + 4.0, 14.0, Color::new(C_CYAN.r, C_CYAN.g, C_CYAN.b, a), true, 1);
        }
    }

}

