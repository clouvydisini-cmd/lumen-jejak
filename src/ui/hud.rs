//! HUD: bar survival, tujuan, kompas + penanda, jam, joystick, dan tombol sentuh.

use super::*;
use crate::items::Stats;
use std::f32::consts::TAU;

pub struct HudIn<'a> {
    pub stats: &'a Stats,
    pub time: f32,
    pub day: u32,
    pub objective: &'a str,
    pub shards: [bool; 3],
    pub finished: bool,
    pub yaw: f32,
    pub pos: Vec2,
    pub targets: &'a [(Vec2, Color)],
    pub mood: &'a str,
    pub seed: &'a str,
    pub net: Option<&'a (String, usize, bool)>,
    pub touch: bool,
    pub t: f32,
    pub joy_active: bool,
    pub joy_origin: Vec2,
    pub joy_pos: Vec2,
    pub focus_label: Option<&'a str>,
    pub bag_open: bool,
    pub hp_flash: f32,
}

pub struct HudOut {
    pub pause: Rect,
    pub bag: Rect,
    pub interact: Rect,
    pub attack: Rect,
    pub jump: Rect,
    pub eat: Rect,
}

fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI
}

impl Ui {
    pub fn draw_hud(&self, h: &HudIn) -> HudOut {
        let s = self.s;
        let (w, hh) = (self.uw(), self.uh());
        let mut out = HudOut {
            pause: Rect::new(0.0, 0.0, 0.0, 0.0),
            bag: Rect::new(0.0, 0.0, 0.0, 0.0),
            interact: Rect::new(0.0, 0.0, 0.0, 0.0),
            attack: Rect::new(0.0, 0.0, 0.0, 0.0),
            jump: Rect::new(0.0, 0.0, 0.0, 0.0),
            eat: Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        let st = h.stats;

        // ---------- Panel kiri atas: bar survival ----------
        let (px, py, pw) = (18.0, 16.0, 246.0);
        self.panel(px, py, pw, 92.0, 0.46);
        draw_rectangle(px * s, py * s, 2.5 * s, 92.0 * s, C_GOLD);
        self.text(&format!("LV {}", st.level), px + 12.0, py + 8.0, 16.0, C_GOLD, true, 0);
        // XP tipis.
        let xp_k = (st.xp / st.need()).clamp(0.0, 1.0);
        draw_rectangle((px + 66.0) * s, (py + 15.0) * s, 166.0 * s, 4.0 * s, Color::new(0.16, 0.19, 0.28, 0.9));
        draw_rectangle((px + 66.0) * s, (py + 15.0) * s, 166.0 * xp_k * s, 4.0 * s, C_CYAN);
        let bars = [
            ("NYAWA", st.hp / st.max_hp, C_ROSE, py + 28.0, st.hp.max(0.0).min(st.max_hp)),
            ("KENYANG", st.hunger / 100.0, C_GOLD, py + 48.0, st.hunger),
            ("STAMINA", st.stamina / 100.0, C_CYAN, py + 68.0, st.stamina),
        ];
        for (name, k, col, y, val) in bars {
            let k = k.clamp(0.0, 1.0);
            self.text(name, px + 12.0, y - 1.0, 10.5, C_DIM, true, 0);
            draw_rectangle((px + 72.0) * s, y * s, 132.0 * s, 10.0 * s, Color::new(0.10, 0.12, 0.20, 0.9));
            let mut c = col;
            if name == "NYAWA" && h.hp_flash > 0.0 {
                c = crate::fx::mixc(c, Color::new(1.0, 1.0, 1.0, 1.0), h.hp_flash.clamp(0.0, 1.0) * 0.7);
            }
            draw_rectangle((px + 72.0) * s, y * s, 132.0 * k * s, 10.0 * s, c);
            self.text(&format!("{:.0}", val.max(0.0)), px + pw - 10.0, y - 2.0, 11.0, C_FG, true, 2);
        }

        // Tujuan + serpihan.
        let oy = py + 100.0;
        let ow = 300.0;
        let lines = self.wrap(h.objective, ow - 24.0, 14.0, true);
        let oh = 46.0 + lines.len() as f32 * 17.0;
        self.panel(px, oy, ow, oh, 0.40);
        draw_rectangle(px * s, oy * s, 2.5 * s, oh * s, C_CYAN);
        for i in 0..3 {
            let cx = (px + 22.0 + i as f32 * 26.0) * s;
            let cy = (oy + 20.0) * s;
            let r = 7.5 * s;
            let col = if h.finished {
                C_GOLD
            } else if h.shards[i] {
                C_CYAN
            } else {
                Color::new(0.32, 0.38, 0.54, 0.95)
            };
            let p = [vec2(cx, cy - r), vec2(cx + r, cy), vec2(cx, cy + r), vec2(cx - r, cy)];
            for k in 0..4 {
                draw_triangle(p[k], p[(k + 1) % 4], vec2(cx, cy), col);
            }
            if h.shards[i] || h.finished {
                draw_circle(cx, cy, 2.4 * s, Color::new(1.0, 1.0, 1.0, 0.9));
            }
        }
        self.text("SERPIHAN FAJAR", px + 100.0, oy + 12.0, 11.0, C_DIM, true, 0);
        for (i, l) in lines.iter().enumerate() {
            self.text(l, px + 12.0, oy + 36.0 + i as f32 * 17.0, 14.0, C_FG, true, 0);
        }

        // Info dunia kecil.
        let hour_f = (h.time * 24.0 + 6.0).rem_euclid(24.0);
        let hour = hour_f as u32;
        let minute = ((hour_f - hour as f32) * 60.0) as u32;
        let period = if hour >= 5 && hour < 11 { "PAGI" } else if hour < 16 { "SIANG" } else if hour < 19 { "SORE" } else { "MALAM" };
        self.text(&format!("HARI {}  {:02}:{:02} {}", h.day + 1, hour, minute, period), px, oy + oh + 8.0, 12.0, Color::new(0.82, 0.86, 0.96, 0.9), true, 0);
        self.text(&format!("{}  -  seed {}", h.mood, h.seed), px, oy + oh + 24.0, 11.5, Color::new(0.66, 0.72, 0.86, 0.85), false, 0);

        // ---------- Kompas + penanda ----------
        let cx = w * 0.5;
        let cy = 30.0;
        let half = 196.0;
        let scale = half / 2.55;
        self.panel(cx - half, 14.0, half * 2.0, 32.0, 0.42);
        draw_rectangle((cx - half) * s, 14.0 * s, half * 2.0 * s, 1.2 * s, Color::new(0.55, 0.62, 0.85, 0.5));
        draw_rectangle((cx - half) * s, 44.8 * s, half * 2.0 * s, 1.2 * s, Color::new(0.55, 0.62, 0.85, 0.5));
        draw_rectangle((cx - 1.0) * s, 12.0 * s, 2.0 * s, 36.0 * s, C_GOLD);
        for (ang, name) in [(0.0_f32, "U"), (std::f32::consts::FRAC_PI_2, "T"), (std::f32::consts::PI, "S"), (-std::f32::consts::FRAC_PI_2, "B")] {
            let rel = wrap_angle(ang - h.yaw);
            if rel.abs() < 2.55 {
                let x = cx + rel * scale;
                let col = if name == "U" { C_GOLD } else { C_DIM };
                self.text(name, x, cy - 9.0, 15.0, col, true, 1);
            }
        }
        for (tp, col) in h.targets {
            let col = *col;
            let dx = tp.x - h.pos.x;
            let dz = tp.y - h.pos.y;
            let dist = (dx * dx + dz * dz).sqrt();
            let bearing = dx.atan2(-dz);
            let rel = wrap_angle(bearing - h.yaw);
            let x = cx + rel.clamp(-2.5, 2.5) * scale;
            let y = cy + 2.0;
            let r = 6.0;
            let p = [vec2(x * s, (y - r) * s), vec2((x + r) * s, y * s), vec2(x * s, (y + r) * s), vec2((x - r) * s, y * s)];
            for k in 0..4 {
                draw_triangle(p[k], p[(k + 1) % 4], vec2(x * s, y * s), col);
            }
            self.text(&format!("{:.0}m", dist), x, 49.0, 11.0, col, true, 1);
        }

        // ---------- Kanan atas: jeda & tas ----------
        let pr = 20.0;
        let pxc = w - 30.0 - pr;
        let pyc = 22.0 + pr;
        draw_rectangle((pxc - pr) * s, (pyc - pr) * s, pr * 2.0 * s, pr * 2.0 * s, Color::new(0.03, 0.04, 0.09, 0.55));
        self.border(pxc - pr, pyc - pr, pr * 2.0, pr * 2.0, 1.5, Color::new(0.55, 0.62, 0.85, 0.8));
        draw_rectangle((pxc - 7.0) * s, (pyc - 9.0) * s, 5.0 * s, 18.0 * s, C_FG);
        draw_rectangle((pxc + 2.0) * s, (pyc - 9.0) * s, 5.0 * s, 18.0 * s, C_FG);
        out.pause = Rect::new((pxc - pr) * s, (pyc - pr) * s, pr * 2.0 * s, pr * 2.0 * s);
        let bx = pxc - pr - 66.0;
        let bagr = Rect::new(bx * s, (pyc - 18.0) * s, 56.0 * s, 36.0 * s);
        let bcol = if h.bag_open { C_GOLD } else { Color::new(0.55, 0.62, 0.85, 0.85) };
        self.panel(bx, pyc - 18.0, 56.0, 36.0, 0.55);
        self.border(bx, pyc - 18.0, 56.0, 36.0, 1.4, bcol);
        self.text("TAS", bx + 28.0, pyc - 11.0, 15.0, bcol, true, 1);
        out.bag = bagr;

        if let Some((room, players, relay)) = h.net {
            let txt = format!("ROOM {}  -  {} pemain  -  {}", room, players, if *relay { "RELAY" } else { "LAN" });
            let tw = self.tw(&txt, 12.5, true);
            self.panel(w - tw - 40.0, 70.0, tw + 26.0, 24.0, 0.45);
            self.text(&txt, w - tw - 27.0, 75.0, 12.5, C_CYAN, true, 0);
        }

        // ---------- Kontrol sentuh ----------
        if h.touch {
            // Joystick selalu terlihat di kiri bawah; pindah ke posisi sentuh saat aktif.
            let base_default = vec2(112.0, hh - 112.0);
            let base = if h.joy_active { vec2(h.joy_origin.x / s, h.joy_origin.y / s) } else { base_default };
            let knob = if h.joy_active { vec2(h.joy_pos.x / s, h.joy_pos.y / s) } else { base_default };
            let r = 62.0;
            draw_circle(base.x * s, base.y * s, (r + 5.0) * s, Color::new(0.02, 0.03, 0.08, 0.38));
            draw_circle_lines(base.x * s, base.y * s, r * s, 2.4 * s, Color::new(0.72, 0.80, 1.0, if h.joy_active { 0.85 } else { 0.55 }));
            draw_circle_lines(base.x * s, base.y * s, (r * 0.42) * s, 1.4 * s, Color::new(0.72, 0.80, 1.0, 0.30));
            // Panah arah.
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2;
                let (dx, dy) = (a.cos(), a.sin());
                let tip = base + vec2(dx, dy) * (r - 10.0);
                let side = vec2(-dy, dx) * 6.0;
                draw_triangle(
                    vec2((tip.x + dx * 6.0) * s, (tip.y + dy * 6.0) * s),
                    vec2((tip.x + side.x - dx * 4.0) * s, (tip.y + side.y - dy * 4.0) * s),
                    vec2((tip.x - side.x - dx * 4.0) * s, (tip.y - side.y - dy * 4.0) * s),
                    Color::new(0.80, 0.86, 1.0, 0.55),
                );
            }
            let kr = if h.joy_active { 30.0 } else { 26.0 };
            let kc = if h.joy_active { C_GOLD } else { Color::new(0.78, 0.84, 1.0, 0.85) };
            draw_circle(knob.x * s, knob.y * s, (kr + 3.0) * s, Color::new(0.02, 0.03, 0.08, 0.55));
            draw_circle(knob.x * s, knob.y * s, kr * s, Color::new(0.20, 0.24, 0.38, 0.88));
            draw_circle_lines(knob.x * s, knob.y * s, kr * s, 2.2 * s, kc);
            draw_circle(knob.x * s, knob.y * s, (kr * 0.34) * s, Color::new(kc.r, kc.g, kc.b, 0.55));
            if !h.joy_active {
                self.text("GERAK", base.x - 20.0, hh - 26.0, 11.0, Color::new(0.78, 0.84, 1.0, 0.7), true, 0);
            }

            // Tombol aksi kanan bawah.
            let ib = vec2(w - 82.0, hh - 86.0);
            let focused = h.focus_label.is_some();
            let icol = if focused { C_GOLD } else { Color::new(0.72, 0.78, 0.95, 0.8) };
            draw_circle(ib.x * s, ib.y * s, 44.0 * s, Color::new(0.03, 0.04, 0.09, 0.55));
            draw_circle_lines(ib.x * s, ib.y * s, 44.0 * s, 2.6 * s, icol);
            self.text(if focused { "PAKAI" } else { "PAKAI" }, ib.x, ib.y - 10.0, 15.0, icol, true, 1);
            out.interact = Rect::new((ib.x - 48.0) * s, (ib.y - 48.0) * s, 96.0 * s, 96.0 * s);

            let ab = vec2(w - 186.0, hh - 70.0);
            draw_circle(ab.x * s, ab.y * s, 34.0 * s, Color::new(0.03, 0.04, 0.09, 0.5));
            draw_circle_lines(ab.x * s, ab.y * s, 34.0 * s, 2.2 * s, Color::new(1.0, 0.62, 0.55, 0.85));
            self.text("SERANG", ab.x, ab.y - 9.0, 12.5, Color::new(1.0, 0.72, 0.64, 0.95), true, 1);
            out.attack = Rect::new((ab.x - 38.0) * s, (ab.y - 38.0) * s, 76.0 * s, 76.0 * s);

            let jb = vec2(w - 96.0, hh - 188.0);
            draw_circle(jb.x * s, jb.y * s, 29.0 * s, Color::new(0.03, 0.04, 0.09, 0.5));
            draw_circle_lines(jb.x * s, jb.y * s, 29.0 * s, 2.0 * s, Color::new(0.62, 0.9, 1.0, 0.85));
            self.text("LOMPAT", jb.x, jb.y - 8.0, 11.5, Color::new(0.75, 0.94, 1.0, 0.95), true, 1);
            out.jump = Rect::new((jb.x - 33.0) * s, (jb.y - 33.0) * s, 66.0 * s, 66.0 * s);

            // Tombol makan cepat (kanan atas bawah tas).
            if st.hunger < 80.0 || st.hp < st.max_hp - 5.0 {
                let eb = vec2(w - 52.0, 98.0);
                draw_circle(eb.x * s, eb.y * s, 24.0 * s, Color::new(0.05, 0.06, 0.10, 0.55));
                draw_circle_lines(eb.x * s, eb.y * s, 24.0 * s, 1.8 * s, Color::new(C_GOLD.r, C_GOLD.g, C_GOLD.b, 0.85));
                self.text("MAKAN", eb.x, eb.y - 7.0, 10.5, C_GOLD, true, 1);
                out.eat = Rect::new((eb.x - 28.0) * s, (eb.y - 28.0) * s, 56.0 * s, 56.0 * s);
            }
        } else {
            // Crosshair desktop.
            let ccx = w * 0.5 * s;
            let ccy = hh * 0.5 * s;
            draw_circle(ccx, ccy, 2.0 * s, Color::new(0.95, 0.97, 1.0, 0.55));
            if h.focus_label.is_some() {
                draw_circle_lines(ccx, ccy, 9.0 * s, 1.6 * s, Color::new(1.0, 0.86, 0.6, 0.8));
            }
        }
        out
    }
}
