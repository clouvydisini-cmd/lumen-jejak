//! Menggambar dunia 3D, HUD, panel modal, dan layar akhir.

use super::*;

const PEER_COLORS: [Color; 4] = [
    Color::new(0.45, 0.85, 1.0, 1.0),
    Color::new(1.0, 0.78, 0.45, 1.0),
    Color::new(1.0, 0.52, 0.66, 1.0),
    Color::new(0.62, 0.95, 0.62, 1.0),
];

impl Game {
    fn waypoints(&self) -> Vec<(Vec2, Color)> {
        let mut out = Vec::new();
        if self.finished {
            return out;
        }
        if self.shards.iter().any(|s| !*s) {
            for i in 0..3 {
                if !self.shards[i] {
                    out.push((self.world.shards[i], Color::new(0.55, 0.92, 1.0, 1.0)));
                }
            }
        } else {
            out.push((self.world.spire, Color::new(1.0, 0.82, 0.52, 1.0)));
        }
        out
    }

    /// Gambar dunia 3D lengkap + pendar + nama pemain lain (kamera masih 3D di dalam).
    fn draw_scene_3d(&self, view: &View, env_bake: &Env, env_live: &Env, w: f32, h: f32) {
        let ck = self.player_chunk();
        let near = |k: &(i32, i32)| (k.0 - ck.0).abs() <= world::VIEW && (k.1 - ck.1).abs() <= world::VIEW;
        render::begin_3d(view);
        for (k, c) in &self.chunks {
            if near(k) {
                render::draw_meshes(&c.opaque);
            }
        }
        for (k, c) in &self.chunks {
            if near(k) {
                render::draw_meshes(&c.shadow);
            }
        }
        for m in &self.altar_meshes {
            render::draw_meshes(m);
        }
        render::draw_meshes(&self.spire_meshes);

        // Serpihan yang belum diambil & inti menara.
        let pal = self.world.pal;
        for i in 0..3 {
            if self.shards[i] {
                continue;
            }
            let s = self.world.shards[i];
            let y = self.world.height(s.x, s.y) + 2.75 + (self.t * 1.5 + i as f32 * 1.3).sin() * 0.16;
            let ms = actors::crystal_at(vec3(s.x, y, s.y), 0.30, 1.05, self.t * 1.1 + i as f32, pal.crystal_lo, pal.crystal_hi);
            render::draw_meshes(&ms);
        }
        {
            let s = self.world.spire;
            let y = self.world.height(s.x, s.y) + 10.4 + (self.t * 1.2).sin() * 0.2;
            let boost = if self.finished { 1.5 } else { 1.0 };
            let ms = actors::crystal_at(vec3(s.x, y, s.y), 0.85 * boost, 3.0 * boost, self.t * 0.45, pal.crystal_lo, pal.crystal_hi);
            render::draw_meshes(&ms);
        }
        for cf in &self.campfires {
            let ms = actors::campfire(env_live, self.t, vec3(cf.pos.x, cf.y + 0.02, cf.pos.y));
            render::draw_meshes(&ms);
        }

        // Makhluk.
        if self.screen == Screen::Play {
            let tint = fx::mixc(pal.sand, Color::new(1.0, 0.97, 0.88, 1.0), 0.55);
            for c in &self.critters {
                let p = vec3(c.pos.x, c.y, c.pos.y);
                let hit = c.hurt > 0.0;
                let ms = if c.kind == 0 {
                    actors::stag(env_live, p, c.yaw, self.clock * 6.0 + c.phase, tint, hit)
                } else {
                    actors::wisp(env_live, vec3(p.x, p.y + 0.2, p.z), c.yaw, self.t, c.phase, hit)
                };
                render::draw_meshes(&ms);
            }
        }

        // Pemain lain (co-op).
        let remotes: &[Remote] = self.net.as_ref().map(|n| n.remotes.as_slice()).unwrap_or(&[]);
        for r in remotes {
            if r.age > 6.5 || (r.pos - self.player.pos).length() > 80.0 {
                continue;
            }
            let tint = PEER_COLORS[(r.id as usize) % PEER_COLORS.len()];
            let ms = actors::traveler(env_live, vec3(r.pos.x, r.y, r.pos.y), -r.yaw, self.t * (0.6 + r.anim as f32 * 0.8) + r.id as f32, tint);
            render::draw_meshes(&ms);
        }

        // Air transparan paling akhir.
        for (k, c) in &self.chunks {
            if near(k) {
                render::draw_meshes(&c.water);
            }
        }
        render::end_3d();
        let _ = env_bake;

        render::draw_glows(view, &self.glows(), w, h, self.t);

        // Nama pemain lain.
        let s = self.ui.s;
        for r in remotes {
            if r.age > 6.5 {
                continue;
            }
            if let Some((sx, sy, d)) = view.project(vec3(r.pos.x, r.y + 2.3, r.pos.y), w, h) {
                if d < 58.0 {
                    let name = r.name.to_uppercase();
                    let tw = self.ui.tw(&name, 14.0, true);
                    let x = sx / s - tw * 0.5;
                    let y = sy / s - 30.0;
                    self.ui.panel(x - 8.0, y - 3.0, tw + 16.0, 23.0, 0.45);
                    self.ui.text(&name, x, y, 14.0, PEER_COLORS[(r.id as usize) % PEER_COLORS.len()], true, 0);
                }
            }
        }
    }

    pub(super) fn draw_play(&mut self, f: &Frame, _dt: f32) {
        let (w, h) = (screen_width(), screen_height());
        let dawn = if self.finished { 0.35 } else { 0.0 };
        fx::draw_sky(w, h, self.t, self.time, &self.world.pal, self.world.mood, self.world.seed as f32 * 0.001, dawn);

        let shake = self.hurt * 0.03;
        let yaw = self.player.yaw + (self.t * 37.0).sin() * shake;
        let pitch = self.player.pitch + (self.t * 43.0).sin() * shake;
        let view = View::new(self.player.eye(), yaw, pitch, FOV);
        let env_live = self.build_env(self.time, dawn);
        let env_bake = self.build_env(self.bucket_time(), self.dawn_k());
        self.draw_scene_3d(&view, &env_bake, &env_live, w, h);

        // Partikel & cuaca.
        let dl = fx::daylight(self.time, dawn);
        fx::draw_dust(w, h, self.t, fx::mixc(self.world.pal.sun, Color::new(1.0, 1.0, 1.0, 1.0), 0.3), 0.9);
        fx::draw_fireflies(w, h, self.t, (1.0 - dl) * 0.95, self.world.pal.crystal_hi);
        if self.world.mood == world::Mood::Mist {
            fx::draw_rain(w, h, self.t, 0.55, -0.28);
        }
        let fogc = Color::new(env_live.fog[0], env_live.fog[1], env_live.fog[2], 1.0);
        fx::draw_fog(w, h, fogc, 0.15 + 0.10 * (1.0 - dl));
        fx::draw_vignette(w, h);
        if self.inv.has(Item::Obor, 1) && dl < 0.6 {
            draw_rectangle(0.0, 0.0, w, h, Color::new(1.0, 0.62, 0.25, (1.0 - dl) * 0.06));
        }
        if self.hurt > 0.02 || self.stats.hp < self.stats.max_hp * 0.3 {
            let low = ((self.stats.max_hp * 0.3 - self.stats.hp) / (self.stats.max_hp * 0.3)).clamp(0.0, 1.0) * (0.55 + 0.25 * (self.t * 5.0).sin().abs());
            fx::draw_damage(w, h, self.hurt.max(low) * if self.dead { 1.0 } else { 0.8 });
        }
        fx::draw_flash(w, h, Color::new(0.01, 0.015, 0.03, self.flash.powf(1.7)));

        // HUD.
        let label = self.focus_label();
        let targets = self.waypoints();
        let net_info = self.net.as_ref().map(|n| (n.room.clone(), n.remotes.len() + 1, n.relay.is_some()));
        let stats_copy = self.stats;
        let objective = story::objective(self.shards.iter().filter(|v| **v).count(), self.finished);
        let hud_out = self.ui.draw_hud(&HudIn {
            stats: &stats_copy,
            time: self.time,
            day: self.day,
            objective: &objective,
            shards: self.shards,
            finished: self.finished,
            yaw,
            pos: self.player.pos,
            targets: &targets,
            mood: self.world.mood.name(),
            seed: &self.world.seed_text,
            net: net_info.as_ref(),
            touch: self.touch,
            t: self.t,
            joy_active: f.joy_active,
            joy_origin: f.joy_origin,
            joy_pos: f.joy_pos,
            focus_label: label.as_deref(),
            bag_open: self.bag_open,
            hp_flash: self.hp_flash,
        });
        self.hud = hud_out;
        if let Some(l) = &label {
            if !self.bag_open && self.dialog.is_none() && !self.paused && !self.dead {
                self.ui.draw_prompt(l, self.touch, self.t);
            }
        }
        let alpha = (self.toast_t / 0.5).clamp(0.0, 1.0);
        self.ui.draw_toast(&self.toast, alpha);

        // Dialog cerita.
        if let Some(d) = &self.dialog {
            let text = d.lines[d.idx];
            self.ui.draw_dialog(d.title, d.speaker, text, d.idx, d.lines.len(), self.touch);
        }

        // Panel tas & kerajinan.
        if self.bag_open {
            let inv = self.inv.clone();
            let stats = self.stats;
            let out = self.ui.draw_bag(&BagIn { inv: &inv, stats: &stats, touch: self.touch, note: &self.bag_note });
            let mut note = String::new();
            for (i, r) in out.craft_rects.iter().enumerate() {
                if !self.ui.hit(*r, &f.taps) {
                    continue;
                }
                let rec = &RECIPES[i];
                if !self.inv.can_craft(rec) {
                    note = "Bahan belum cukup.".to_owned();
                    continue;
                }
                if rec.fire {
                    let p = self.player.pos + self.player.forward() * 1.9;
                    let gy = self.world.height(p.x, p.y);
                    if gy < world::SEA + 0.15 {
                        note = "Tidak bisa memasang api unggun di air.".to_owned();
                    } else {
                        self.inv.craft(rec);
                        self.campfires.push(Campfire { pos: p, y: gy });
                        self.respawn = p;
                        note = "Api unggun menyala. Titik pulih disimpan.".to_owned();
                        self.env_sig = (self.env_sig.0, self.env_sig.1, self.env_sig.2, 999, self.env_sig.4);
                        self.chunk_queue.push(World::chunk_of(p));
                    }
                } else {
                    let name = rec.name;
                    self.inv.craft(rec);
                    note = format!("{name} dibuat.");
                }
            }
            for (r, it) in &out.eat_rects {
                if self.ui.hit(*r, &f.taps) {
                    if let Some((food, heal)) = self.inv.consume(*it) {
                        self.stats.eat(food, heal);
                        note = format!("{} dipakai.", it.name());
                    }
                }
            }
            self.bag_note = note;
            if self.ui.hit(out.close_rect, &f.taps) || f.bag || f.back {
                self.bag_open = false;
                self.bag_note.clear();
                self.input.set_capture(true);
            }
            return;
        }

        // Jeda.
        if self.paused {
            let (resume, save, menu) = self.ui.draw_pause(self.touch);
            if self.pause_fresh {
                self.pause_fresh = false;
                if f.back {
                    self.paused = false;
                    self.input.set_capture(true);
                }
                return;
            }
            if self.ui.hit(resume, &f.taps) || f.back {
                self.paused = false;
                self.input.set_capture(true);
            } else if self.ui.hit(save, &f.taps) {
                self.save_cloud();
            } else if self.ui.hit(menu, &f.taps) {
                self.quit_to_menu();
            }
            return;
        }

        // Tumbang.
        if self.dead {
            let btn = self.ui.draw_dead("Kau kehabisan tenaga atau dikalahkan Bayang Kelaparan.");
            if self.ui.hit(btn, &f.taps) {
                self.revive();
            }
        }
    }

    pub(super) fn frame_ending(&mut self, f: &Frame, dt: f32) {
        let (w, h) = (screen_width(), screen_height());
        self.ending_t += dt;
        let et = self.ending_t;

        // Bangun chunk di sekitar menara dengan cahaya fajar.
        let s = self.world.spire;
        let sy = self.world.height(s.x, s.y);
        let origin = vec3(s.x, sy + 6.0, s.y);
        let env_final = self.env_at(0.04, 0.55, origin);
        let ck = self.player_chunk();
        let mut built = 0;
        while built < 12 {
            let Some(k) = self.chunk_queue.pop() else { break };
            if (k.0 - ck.0).abs() > world::VIEW || (k.1 - ck.1).abs() > world::VIEW {
                continue;
            }
            let c = {
                let world = &self.world;
                let nodes = &self.nodes;
                let clock = self.clock;
                crate::mesh::terrain::chunk(world, k.0, k.1, &env_final, &|id| match nodes.get(&id) {
                    Some(st) => st.left == 0 && clock < st.regrow,
                    None => false,
                })
            };
            self.chunks.insert(k, c);
            built += 1;
        }

        // Sinematik: kamera mengorbit menara sementara fajar menyingsing.
        let prog = (et / 4.2).clamp(0.0, 1.0);
        let r = 15.5 - 5.5 * prog;
        let ang = -0.7 + et * 0.20;
        let eye = vec3(s.x + ang.sin() * r, sy + 3.3 + 3.4 * prog, s.y + ang.cos() * r);
        let target = vec3(s.x, sy + 5.2 + 0.8 * prog, s.y);
        let dir = (target - eye).normalize();
        let yaw = dir.x.atan2(-dir.z);
        let pitch = dir.y.clamp(-0.99, 0.99).asin();
        let view = View::new(eye, yaw, pitch, 68.0);
        let dawn = (0.35 + 0.65 * (et / 3.0).clamp(0.0, 1.0)).min(1.0);
        fx::draw_sky(w, h, self.t, 0.04, &self.world.pal, self.world.mood, self.world.seed as f32 * 0.001, dawn);
        let env_live = self.env_at(0.05, 0.35 + 0.55 * prog, origin);
        self.draw_scene_3d(&view, &env_final, &env_live, w, h);
        fx::draw_dust(w, h, self.t, Color::new(1.0, 0.88, 0.66, 1.0), 1.2);
        fx::draw_fog(w, h, Color::new(1.0, 0.84, 0.66, 1.0), 0.10 + 0.12 * prog);
        fx::draw_vignette(w, h);
        let k = ((et - 1.6) / 1.6).clamp(0.0, 1.0);
        if k > 0.0 {
            fx::draw_flash(w, h, Color::new(1.0, 0.94, 0.82, k * k * 0.95));
        }

        // Epilog.
        if et > 3.6 {
            let st = et - 3.6;
            let story = self.story;
            if let Some((stay, menu)) = self.ui.draw_ending(st, "FAJAR KEMBALI", &story.ending, story.free_line, self.touch) {
                if self.ui.hit(stay, &f.taps) || f.interact {
                    self.screen = Screen::Play;
                    self.screen_t = 0.0;
                    self.time = 0.06;
                    self.dialog = None;
                    self.dead = false;
                    self.focus = Focus::None;
                    self.flash = 0.5;
                    self.env_sig = (-1, 0, false, 0, false);
                    self.input.set_capture(true);
                    self.toast("Fajar telah kembali. Jelajahi duniamu dengan bebas.");
                } else if self.ui.hit(menu, &f.taps) || f.back {
                    self.quit_to_menu();
                }
            }
        }
    }
}
