//! HUD, prompt, catatan, dan banner zona.

use super::*;

impl Ui {
    pub fn draw_hud(&self, count: usize, objective: &str, touch: bool, t: f32) -> Rect {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        // Panel kiri atas.
        let (px, py, pw, ph) = (22.0, 20.0, 286.0, 74.0);
        self.panel(px, py, pw, ph, 0.46);
        draw_rectangle(px * s, py * s, 2.5 * s, ph * s, C_CYAN);
        self.tracked("PERCIKAN", px + 16.0, py + 11.0, 12.0, C_DIM, true, 3.0, 0);
        self.text(&format!("{count}/4"), px + pw - 14.0, py + 8.0, 17.0, C_CYAN, true, 2);
        // Empat belah ketupat.
        for i in 0..4 {
            let cx = (px + 24.0 + i as f32 * 30.0) * s;
            let cy = (py + 42.0) * s;
            let r = 8.5 * s;
            let col = if i < count {
                C_CYAN
            } else {
                Color::new(0.30, 0.36, 0.52, 0.95)
            };
            let p = vec![vec2(cx, cy - r), vec2(cx + r, cy), vec2(cx, cy + r), vec2(cx - r, cy)];
            for k in 0..4 {
                draw_triangle(p[k], p[(k + 1) % 4], vec2(cx, cy), col);
            }
            if i < count {
                draw_circle(cx, cy, 2.6 * s, Color::new(1.0, 1.0, 1.0, 0.85));
            }
        }
        let _ = t;
        self.text(objective, px + 150.0, py + 36.0, 15.0, Color::new(0.86, 0.90, 1.0, 0.95), false, 0);

        // Tombol jeda di kanan atas.
        let pr = 22.0;
        let bx = w - 30.0 - pr;
        let by = 22.0 + pr;
        draw_rectangle((bx - pr) * s, (by - pr) * s, pr * 2.0 * s, pr * 2.0 * s, Color::new(0.02, 0.03, 0.08, 0.5));
        self.border(bx - pr, by - pr, pr * 2.0, pr * 2.0, 1.5, Color::new(0.5, 0.58, 0.8, 0.8));
        draw_rectangle((bx - 8.0) * s, (by - 10.0) * s, 6.0 * s, 20.0 * s, C_FG);
        draw_rectangle((bx + 2.0) * s, (by - 10.0) * s, 6.0 * s, 20.0 * s, C_FG);
        let _ = touch;
        let _ = h;
        Rect::new((bx - pr) * s, (by - pr) * s, pr * 2.0 * s, pr * 2.0 * s)
    }

    /// Prompt interaksi di bawah tengah. Bila `touch`, juga gambar tombol bulat di kanan bawah.
    pub fn draw_prompt(&self, label: &str, touch: bool, t: f32) -> Rect {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let cy = h - 186.0;
        let text = if touch { label.to_string() } else { format!("[ E ]  {label}") };
        let tw = self.tw(&text, 19.0, true);
        let bw = tw + 56.0;
        self.panel(w * 0.5 - bw * 0.5, cy - 21.0, bw, 42.0, 0.55);
        let a = 0.75 + 0.25 * (t * 3.0).sin();
        draw_rectangle((w * 0.5 - bw * 0.5) * s, (cy - 21.0) * s, 2.5 * s, 42.0 * s, Color::new(C_AMBER.r, C_AMBER.g, C_AMBER.b, a));
        self.text(&text, w * 0.5 - tw * 0.5, cy - 12.0, 19.0, Color::new(1.0, 0.93, 0.82, 1.0), true, 0);
        if touch {
            let r = 46.0;
            let (x, y) = (w - 86.0, h - 118.0);
            draw_circle(x * s, y * s, (r + 5.0) * s, Color::new(C_AMBER.r, C_AMBER.g, C_AMBER.b, 0.18 * a));
            draw_circle(x * s, y * s, r * s, Color::new(0.06, 0.07, 0.14, 0.72));
            draw_circle_lines(x * s, y * s, r * s, 2.5 * s, C_AMBER);
            let d = 12.0 * s;
            let p = [vec2(x * s, (y - d) * s), vec2((x + d * 0.8) * s, y * s), vec2(x * s, (y + d) * s), vec2((x - d * 0.8) * s, y * s)];
            for k in 0..4 {
                draw_triangle(p[k], p[(k + 1) % 4], vec2(x * s, y * s), C_AMBER);
            }
            Rect::new((x - r - 6.0) * s, (y - r - 6.0) * s, (r + 6.0) * 2.0 * s, (r + 6.0) * 2.0 * s)
        } else {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        }
    }

    pub fn draw_note(&self, text: &str) {
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let tw = self.tw(text, 17.0, true);
        let bw = tw + 48.0;
        self.panel(w * 0.5 - bw * 0.5, h - 178.0, bw, 36.0, 0.5);
        self.border(w * 0.5 - bw * 0.5, h - 178.0, bw, 36.0, 1.2, Color::new(0.75, 0.55, 0.35, 0.7));
        self.text(text, w * 0.5 - tw * 0.5, h - 171.0, 17.0, C_AMBER, true, 0);
    }

    pub fn draw_zone_banner(&self, name: &str, a: f32) {
        if a <= 0.01 {
            return;
        }
        let s = self.s;
        let (w, h) = (self.w / s, self.h / s);
        let col = Color::new(0.92, 0.96, 1.0, a);
        let cy = h * 0.20;
        self.tracked(name, w * 0.5, cy, 30.0, col, true, 10.0, 1);
        let lw = 150.0;
        draw_rectangle((w * 0.5 - lw - 40.0) * s, (cy + 17.0) * s, lw * s, 1.4 * s, Color::new(C_CYAN.r, C_CYAN.g, C_CYAN.b, a * 0.8));
        draw_rectangle((w * 0.5 + 40.0) * s, (cy + 17.0) * s, lw * s, 1.4 * s, Color::new(C_CYAN.r, C_CYAN.g, C_CYAN.b, a * 0.8));
    }
}
