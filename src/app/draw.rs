//! Layar judul dan epilog.

use super::*;

impl Game {
    pub(super) fn draw_title(&mut self, f: &Frame) {
        let (w, h) = (screen_width(), screen_height());
        fx::draw_sky(w, h, self.t, 0.04, 0.52);
        {
            let a = 0.9 + self.t * 0.05;
            let eye = vec3(a.sin() * 8.4, 3.0 + (self.t * 0.2).sin() * 0.3, -62.0 + a.cos() * 8.4);
            let view = look_view(eye, vec3(0.0, 4.7, -62.0), 64.0);
            let empty = Progress::new();
            let solids = world::static_solids();
            let ctx = DrawCtx {
                scene: &self.scene,
                progress: &empty,
                solids: &solids,
                view: &view,
                gate_anim: &[0.0; 3],
                taken_age: &[-1.0; 4],
                beacon_t: 0.03,
                focus_shard: None,
                t: self.t,
                w,
                h,
            };
            render::draw_world(&ctx);
        }
        fx::draw_dust(w, h, self.t, Color::new(0.7, 0.85, 1.0, 1.0), 1.0);
        fx::draw_fog(w, h, Color::new(0.05, 0.06, 0.16, 1.0), 0.4);
        fx::draw_vignette(w, h);
        // Peredup tengah agar teks terbaca.
        self.ui.panel(0.0, 0.0, self.ui.w / self.ui.s, self.ui.h / self.ui.s, 0.18);
        let (start, quit) = self.ui.draw_title(self.t, self.touch);
        if self.ui.hit(start, &f.taps) || f.interact {
            self.start_game();
        } else if self.ui.hit(quit, &f.taps) || f.back {
            std::process::exit(0);
        }
    }
    pub(super) fn draw_ending(&mut self, f: &Frame) {
        let (w, h) = (screen_width(), screen_height());
        let st = self.screen_t;
        if st < 3.0 {
            // Sinematik: kamera naik mengelilingi menara, cahaya membanjir.
            let warm = (st / 2.4).clamp(0.0, 1.0);
            fx::draw_sky(w, h, self.t, warm, 0.5);
            {
                let a = 0.7 + st * 0.22;
                let r = (5.4 - st * 0.75).max(2.7);
                let eye = vec3(a.sin() * r, 2.1 + st * 0.62, -88.0 + a.cos() * r);
                let target = vec3(0.0, 3.4 + st * 0.35, -88.0);
                let view = look_view(eye, target, 70.0);
                let ctx = DrawCtx {
                    scene: &self.scene,
                    progress: &self.progress,
                    solids: &self.solids,
                    view: &view,
                    gate_anim: &self.gate_anim,
                    taken_age: &self.taken_age,
                    beacon_t: 1.0 + st * 0.3,
                    focus_shard: None,
                    t: self.t,
                    w,
                    h,
                };
                render::draw_world(&ctx);
            }
            fx::draw_dust(w, h, self.t, Color::new(0.95, 0.92, 1.0, 1.0), 1.0);
            fx::draw_vignette(w, h);
            let k = ((st - 1.5) / 1.4).clamp(0.0, 1.0);
            if k > 0.0 {
                fx::draw_flash(w, h, Color::new(0.95, 0.97, 1.0, k * k));
            }
            return;
        }

        // Epilog.
        fx::grad_quad(0.0, 0.0, w, h, Color::new(0.025, 0.03, 0.075, 1.0), Color::new(0.15, 0.09, 0.13, 1.0));
        fx::draw_dust(w, h, self.t, Color::new(1.0, 0.85, 0.65, 1.0), 0.8);
        fx::draw_vignette(w, h);
        let et = st - 3.0;
        let show_replay = et > 10.2;
        let replay = self.ui.draw_ending(et, &story::ENDING, show_replay, self.touch);
        if let Some(r) = replay {
            if self.ui.hit(r, &f.taps) || (show_replay && (f.interact || f.back)) {
                self.to_title();
            }
        }
}
}
