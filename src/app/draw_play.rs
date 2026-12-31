//! Tampilan saat bermain: dunia, efek, HUD, dan overlay.

use super::*;

impl Game {
    pub(super) fn draw_play(&mut self, f: &Frame, dt: f32) {
        let (w, h) = (screen_width(), screen_height());
        let zone = self.zone;
        let warm = (self.beacon_t * 0.95).clamp(0.0, 1.0);
        fx::draw_sky(w, h, self.t, warm, 0.5);

        // Dunia 3D.
        {
            let eye = self.player.eye();
            let view = View::new(eye, self.player.yaw, self.player.pitch, 72.0);
            let focus_shard = match self.focus {
                Focus::Shard(i) => Some(i),
                _ => None,
            };
            let ctx = DrawCtx {
                scene: &self.scene,
                progress: &self.progress,
                solids: &self.solids,
                view: &view,
                gate_anim: &self.gate_anim,
                taken_age: &self.taken_age,
                beacon_t: self.beacon_t,
                focus_shard,
                t: self.t,
                w,
                h,
            };
            render::draw_world(&ctx);
        }

        // Efek suasana.
        let rain = [0.45_f32, 0.0, 0.9, 0.55][zone];
        fx::draw_rain(w, h, self.t, rain, -0.22);
        let dust_tint = match zone {
            1 => Color::new(0.55, 0.85, 1.0, 1.0),
            2 => Color::new(0.85, 0.8, 1.0, 1.0),
            _ => Color::new(0.65, 0.82, 1.0, 1.0),
        };
        fx::draw_dust(w, h, self.t, dust_tint, 1.0);
        let (fog_c, fog_a) = match zone {
            1 => (Color::new(0.05, 0.04, 0.14, 1.0), 0.42),
            2 => (Color::new(0.08, 0.10, 0.30, 1.0), 0.22),
            3 => (Color::new(0.07, 0.09, 0.28, 1.0), 0.26),
            _ => (Color::new(0.08, 0.10, 0.28, 1.0), 0.2),
        };
        fx::draw_fog(w, h, fog_c, fog_a);
        fx::draw_vignette(w, h);

        // Fade masuk dari hitam.
        if self.flash > 0.0 {
            fx::draw_flash(w, h, Color::new(0.0, 0.0, 0.02, self.flash.powf(1.6)));
        }
        // Kilau hangat saat menara mulai menyala.
        if self.beacon_t > 0.0 {
            let k = ((self.beacon_t - 0.55) / 0.45).clamp(0.0, 1.0);
            if k > 0.0 {
                fx::draw_flash(w, h, Color::new(0.92, 0.95, 1.0, k * k));
            }
        }

        // Panel kenangan lebih dulu: menutupi HUD dan subtitle.
        if let Some((idx, rt)) = self.reading {
            let cont = self.ui.draw_memory(idx, &MEMORIES[idx], rt, self.touch);
            if rt > 0.45 && (self.ui.hit(cont, &f.taps) || f.interact) {
                self.reading = None;
                self.cur_sub = None;
                self.input.set_capture(true);
            }
            return;
        }

        if self.paused {
            let (resume, quit) = self.ui.draw_pause();
            if self.ui.hit(resume, &f.taps) || f.back || f.interact {
                self.paused = false;
                self.input.set_capture(true);
            } else if self.ui.hit(quit, &f.taps) {
                self.to_title();
            }
            return;
        }

        // Banner zona.
        if self.banner_t < 3.8 {
            let bt = self.banner_t;
            let a = if bt < 0.6 { bt / 0.6 } else if bt > 2.9 { (3.8 - bt) / 0.9 } else { 1.0 };
            self.ui.draw_zone_banner(self.banner_name, a.clamp(0.0, 1.0) * 0.95);
        }

        // HUD.
        let objective = story::objective(self.progress.count(), self.progress.beacon_on);
        let pause_rect = self.ui.draw_hud(self.progress.count(), objective, self.touch, self.t);

        // Crosshair.
        let cx = w * 0.5;
        let cy = h * 0.5;
        let focus_ok = matches!(self.focus, Focus::Shard(_) | Focus::Beacon);
        if focus_ok {
            draw_circle_lines(cx, cy, 9.0 * self.ui.s, 1.6 * self.ui.s, Color::new(1.0, 0.85, 0.6, 0.75));
            draw_circle(cx, cy, 2.0 * self.ui.s, Color::new(1.0, 0.9, 0.7, 0.95));
        } else {
            draw_circle(cx, cy, 2.0 * self.ui.s, Color::new(0.9, 0.95, 1.0, 0.45));
        }

        // Prompt interaksi.
        let mut touch_btn = Rect::new(0.0, 0.0, 0.0, 0.0);
        let label = match self.focus {
            Focus::Shard(_) => Some("AMBIL PERCIKAN"),
            Focus::Beacon => Some("NYALAKAN MENARA"),
            _ => None,
        };
        if let Some(text) = label {
            touch_btn = self.ui.draw_prompt(text, self.touch, self.t);
        }

        // Catatan (gerbang terkunci / menara menyala).
        if self.note_t > 0.0 {
            self.ui.draw_note(&self.note);
        }

        // Subtitle.
        if let Some((line, age)) = &self.cur_sub {
            self.ui.draw_subtitle(line.speaker, line.text, *age);
        }

        let _ = dt;
        // Aksi UI.
        if self.ui.hit(pause_rect, &f.taps) || f.back {
            self.paused = true;
            self.input.set_capture(false);
            return;
        }
        let tapped_interact = self.touch && self.ui.hit(touch_btn, &f.taps);
        if tapped_interact || (self.focus != Focus::None && f.interact) {
            self.interact();
            return;
        }
        // Ketuk di mana saja untuk melewati subtitle.
        if let Some((line, age)) = &mut self.cur_sub {
            if !f.taps.is_empty() && *age > 0.35 {
                *age = line.secs + 10.0;
            }
        }
    }
}
