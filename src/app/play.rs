//! Logika bermain: gerak, survival, fokus interaksi, kerajinan, makhluk, dan chunk.

use super::*;

impl Game {
    pub(super) fn player_chunk(&self) -> (i32, i32) {
        World::chunk_of(self.player.pos)
    }

    pub(super) fn dawn_k(&self) -> f32 {
        if self.finished {
            0.5
        } else {
            0.0
        }
    }

    /// Waktu yang dipakai untuk membakar cahaya chunk (titik tengah ember 1/12 hari).
    pub(super) fn bucket_time(&self) -> f32 {
        let q = 12.0;
        let b = (self.time * q).floor();
        ((b + 0.5) / q).rem_euclid(1.0)
    }

    pub(super) fn node_hidden(&self, id: u32) -> bool {
        match self.nodes.get(&id) {
            Some(s) => s.left == 0 && self.clock < s.regrow,
            None => false,
        }
    }

    /// Lampu titik untuk pencahayaan mesh (api unggun, serpihan, menara, obor).
    pub(super) fn lights(&self) -> Vec<PtLight> {
        let mut out = Vec::new();
        for f in &self.campfires {
            out.push(PtLight { pos: vec3(f.pos.x, f.y + 0.7, f.pos.y), col: [1.0, 0.62, 0.28], range: 11.0, power: 1.15 });
        }
        let pal = &self.world.pal;
        for i in 0..3 {
            if !self.shards[i] {
                let s = self.world.shards[i];
                let y = self.world.height(s.x, s.y) + 2.9;
                out.push(PtLight { pos: vec3(s.x, y, s.y), col: [pal.crystal_hi.r, pal.crystal_hi.g, pal.crystal_hi.b], range: 9.0, power: 0.85 });
            }
        }
        {
            let s = self.world.spire;
            let y = self.world.height(s.x, s.y);
            let sc = self.shards.iter().filter(|v| **v).count() as f32;
            let (range, power) = if self.finished { (20.0, 1.5) } else { (9.0, 0.5 + 0.2 * sc) };
            out.push(PtLight { pos: vec3(s.x, y + 8.6, s.y), col: [pal.crystal_hi.r, pal.crystal_hi.g, pal.crystal_hi.b], range, power });
        }
        if self.inv.has(Item::Obor, 1) {
            out.push(PtLight { pos: self.player.eye(), col: [1.0, 0.78, 0.45], range: 10.0, power: 0.85 });
        }
        out
    }

    /// Pendar 2D untuk lampu dan kristal.
    pub(super) fn glows(&self) -> Vec<Glow> {
        let mut out = Vec::new();
        for f in &self.campfires {
            out.push(Glow { pos: vec3(f.pos.x, f.y + 0.6, f.pos.y), col: Color::new(1.0, 0.62, 0.28, 1.0), size: 0.85, range: 26.0, power: 0.9 });
        }
        let pal = &self.world.pal;
        for i in 0..3 {
            if !self.shards[i] {
                let s = self.world.shards[i];
                let y = self.world.height(s.x, s.y) + 2.9;
                out.push(Glow { pos: vec3(s.x, y, s.y), col: pal.crystal_hi, size: 0.65, range: 36.0, power: 0.75 });
            }
        }
        let s = self.world.spire;
        let y = self.world.height(s.x, s.y) + 10.2;
        out.push(Glow { pos: vec3(s.x, y, s.y), col: pal.crystal_hi, size: if self.finished { 2.6 } else { 1.1 }, range: 80.0, power: if self.finished { 1.0 } else { 0.45 } });
        if self.inv.has(Item::Obor, 1) {
            let e = self.player.eye();
            let f = self.player.forward();
            out.push(Glow { pos: vec3(e.x + f.x * 0.9, e.y - 0.25, e.z + f.y * 0.9), col: Color::new(1.0, 0.78, 0.45, 1.0), size: 0.45, range: 5.0, power: 0.5 });
        }
        out
    }

    pub(super) fn build_env(&self, time: f32, dawn: f32) -> Env {
        render::lighting(&self.world, time, dawn, self.lights(), self.player.eye())
    }

    pub(super) fn env_at(&self, time: f32, dawn: f32, origin: Vec3) -> Env {
        render::lighting(&self.world, time, dawn, self.lights(), origin)
    }

    pub(super) fn enqueue_all(&mut self) {
        let ck = self.player_chunk();
        let mut keys: Vec<(f32, (i32, i32))> = Vec::new();
        for dz in -world::VIEW..=world::VIEW {
            for dx in -world::VIEW..=world::VIEW {
                keys.push(((dx * dx + dz * dz) as f32, (ck.0 + dx, ck.1 + dz)));
            }
        }
        // Urut menurun supaya pop() mengeluarkan chunk terdekat lebih dulu.
        keys.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        self.chunk_queue = keys.into_iter().map(|(_, k)| k).collect();
    }

    pub(super) fn rebuild_structures(&mut self, env: &Env) {
        let palette = self.world.pal;
        self.altar_meshes.clear();
        for i in 0..3 {
            let s = self.world.shards[i];
            let y = self.world.height(s.x, s.y);
            let lit = !self.shards[i];
            self.altar_lit[i] = lit;
            self.altar_meshes.push(structs::altar(env, &palette, if lit { 1.0 } else { 0.35 }, vec3(s.x, y, s.y)));
        }
        let s = self.world.spire;
        let y = self.world.height(s.x, s.y);
        let sc = self.shards.iter().filter(|v| **v).count();
        self.spire_state = (sc, self.finished);
        self.spire_meshes = structs::spire(env, &palette, sc, self.finished, vec3(s.x, y, s.y));
    }

    /// Sinkronkan chunk & pencahayaan dengan waktu, posisi, dan progres.
    pub(super) fn sync_world(&mut self) {
        let ck = self.player_chunk();
        let sc = self.shards.iter().filter(|v| **v).count() as u8;
        let torch = self.inv.has(Item::Obor, 1);
        let bucket = (self.time * 12.0).floor() as i32 % 12;
        let sig = (bucket, sc, self.finished, self.campfires.len(), torch);
        let chunk_changed = ck != self.last_chunk;
        if chunk_changed || sig != self.env_sig {
            self.last_chunk = ck;
            self.env_sig = sig;
            let env = self.build_env(self.bucket_time(), self.dawn_k());
            self.rebuild_structures(&env);
            self.enqueue_all();
        }
        let env = self.build_env(self.bucket_time(), self.dawn_k());
        let mut built = 0;
        while built < 10 {
            let Some(k) = self.chunk_queue.pop() else { break };
            if (k.0 - ck.0).abs() > world::VIEW || (k.1 - ck.1).abs() > world::VIEW {
                continue;
            }
            let c = {
                let nodes = &self.nodes;
                let clock = self.clock;
                crate::mesh::terrain::chunk(&self.world, k.0, k.1, &env, &|id| match nodes.get(&id) {
                    Some(s) => s.left == 0 && clock < s.regrow,
                    None => false,
                })
            };
            self.chunks.insert(k, c);
            built += 1;
        }
        if chunk_changed {
            self.chunks.retain(|k, _| (k.0 - ck.0).abs() <= world::VIEW + 1 && (k.1 - ck.1).abs() <= world::VIEW + 1);
        }
    }

    /// Benda paling dekat yang bisa dipakai.
    pub(super) fn focus_at(&self) -> Focus {
        let p = self.player.pos;
        let fwd = self.player.forward();
        let mut best = Focus::None;
        let mut best_d = f32::MAX;
        for i in 0..3 {
            if self.shards[i] {
                continue;
            }
            let d = (self.world.shards[i] - p).length();
            if d < 3.1 && d < best_d {
                best_d = d;
                best = Focus::Shard(i);
            }
        }
        if best != Focus::None {
            return best;
        }
        if (self.world.spire - p).length() < 7.2 {
            return Focus::Spire;
        }
        let ck = self.player_chunk();
        for dz in -1..=1 {
            for dx in -1..=1 {
                for pr in self.world.props(ck.0 + dx, ck.1 + dz) {
                    if self.node_hidden(pr.id) {
                        continue;
                    }
                    let d = pr.pos - p;
                    let dist = d.length();
                    let reach = match pr.kind {
                        PropKind::Pine | PropKind::Oak => 3.7,
                        PropKind::Rock => 3.3,
                        _ => 2.9,
                    } + pr.scale * 0.3;
                    if dist > reach || dist < 0.05 {
                        continue;
                    }
                    if (d / dist).dot(fwd) < 0.10 {
                        continue;
                    }
                    if dist < best_d {
                        best_d = dist;
                        best = Focus::Node { id: pr.id, kind: pr.kind, pos: pr.pos };
                    }
                }
            }
        }
        best
    }

    pub(super) fn focus_label(&self) -> Option<String> {
        match self.focus {
            Focus::None => None,
            Focus::Node { kind, .. } => Some(kind.label().to_owned()),
            Focus::Shard(i) => Some(format!("AMBIL SERPIHAN {}", self.world.shard_name(i))),
            Focus::Spire => {
                let sc = self.shards.iter().filter(|v| **v).count();
                if self.finished {
                    Some("MENARA FAJAR MENYALA".to_owned())
                } else if sc >= 3 {
                    Some("NYALAKAN MENARA FAJAR".to_owned())
                } else {
                    Some(format!("MENARA FAJAR (BUTUH 3 SERPIHAN: {}/3)", sc))
                }
            }
        }
    }

    pub(super) fn do_interact(&mut self) {
        match self.focus {
            Focus::Shard(i) => {
                if self.shards[i] {
                    return;
                }
                self.shards[i] = true;
                let name = self.world.shard_name(i);
                let title: &'static str = match i {
                    0 => "SERPIHAN PERTAMA",
                    1 => "SERPIHAN KEDUA",
                    _ => "SERPIHAN KETIGA",
                };
                let lines = self.story.shard_lines[i].to_vec();
                self.focus = Focus::None;
                self.swing = 1.0;
                self.stats.gain_xp(25.0);
                self.toast(&format!("Serpihan {} didapat!", name));
                self.show_dialog(title, "LUMEN", lines, DialogAfter::None);
            }
            Focus::Spire => {
                if self.finished {
                    self.toast("Fajar sudah kembali. Jelajahi duniamu dengan bebas.");
                    return;
                }
                let sc = self.shards.iter().filter(|v| **v).count();
                if sc < 3 {
                    let msg = self.story.spire_locked;
                    self.toast(msg);
                    self.show_dialog("MENARA FAJAR", "LUMEN", vec![msg, "Kumpulkan tiga serpihan Fajar, lalu kembali ke sini."], DialogAfter::None);
                } else {
                    self.start_ending();
                }
            }
            Focus::Node { id, kind, pos } => {
                let Some((item, amount, max_uses, xp)) = kind.node() else { return };
                let ck = World::chunk_of(pos);
                let entry = self.nodes.entry(id).or_insert(NodeState { left: max_uses, regrow: 0.0, pos, chunk: ck });
                if entry.left == 0 {
                    return;
                }
                entry.left -= 1;
                let left = entry.left;
                if left == 0 {
                    entry.regrow = self.clock + 70.0 + (id % 50) as f32;
                }
                self.inv.add(item, amount);
                self.swing = 1.0;
                let up = self.stats.gain_xp(xp);
                let mut msg = format!("+{} {}", amount, item.name());
                if up {
                    msg.push_str(&format!("  -  NAIK KE LEVEL {}", self.stats.level));
                }
                self.toast(&msg);
                self.chunk_queue.push(ck);
            }
            Focus::None => {}
        }
    }

    pub(super) fn start_ending(&mut self) {
        self.finished = true;
        self.screen = Screen::Ending;
        self.screen_t = 0.0;
        self.ending_t = 0.0;
        self.time = 0.04;
        self.focus = Focus::None;
        self.dialog = None;
        self.bag_open = false;
        self.paused = false;
        self.critters.clear();
        self.input.set_capture(false);
        let s = self.world.spire;
        let origin = vec3(s.x, self.world.height(s.x, s.y) + 6.0, s.y);
        let env = self.env_at(0.04, 0.55, origin);
        self.rebuild_structures(&env);
        self.last_chunk = self.player_chunk();
        self.env_sig = ((self.time * 12.0).floor() as i32 % 12, 3, true, self.campfires.len(), self.inv.has(Item::Obor, 1));
        self.enqueue_all();
    }

    pub(super) fn do_attack(&mut self) {
        if self.attack_cd > 0.0 {
            return;
        }
        self.attack_cd = 0.45;
        self.swing = 1.0;
        let dmg = if self.inv.has(Item::Bilah, 1) { 42.0 } else { 22.0 };
        let fwd = self.player.forward();
        let p = self.player.pos;
        let mut best: Option<(usize, f32)> = None;
        for (i, c) in self.critters.iter().enumerate() {
            let d = c.pos - p;
            let dist = d.length();
            if dist > 3.7 || dist < 0.05 {
                continue;
            }
            if dist > 1.7 && (d / dist).dot(fwd) < 0.2 {
                continue;
            }
            if best.map(|b| dist < b.1).unwrap_or(true) {
                best = Some((i, dist));
            }
        }
        let Some((i, _)) = best else { return };
        let c = &mut self.critters[i];
        c.hp -= dmg;
        c.hurt = 0.3;
        let away = (c.pos - p).normalize_or_zero();
        c.pos += away * 0.9;
        c.state = if c.kind == 0 { 2 } else { 1 };
        c.timer = 1.4;
        let killed = c.hp <= 0.0;
        let kind = c.kind;
        if killed {
            if kind == 0 {
                self.inv.add(Item::Daging, 2);
                self.stats.gain_xp(10.0);
                self.toast("Daging +2  (XP +10)");
            } else {
                self.inv.add(Item::Kristal, 1);
                self.stats.gain_xp(16.0);
                self.toast("Kristal +1  (XP +16)");
            }
            self.critters.remove(i);
        } else {
            self.toast(if kind == 0 { "Rusa lari!" } else { "Bayang terpukul mundur." });
        }
    }

    pub(super) fn damage_player(&mut self, dmg: f32) {
        if dmg > 0.0 {
            self.stats.hp -= dmg;
            self.stats.stamina = (self.stats.stamina - 18.0).max(0.0);
        }
        if self.stats.hp < 0.0 {
            self.stats.hp = 0.0;
        }
        self.hurt = 1.0;
        self.hp_flash = 1.0;
        if self.stats.hp <= 0.0 {
            self.dead = true;
            self.bag_open = false;
            self.dialog = None;
            self.paused = false;
        }
    }

    pub(super) fn revive(&mut self) {
        self.dead = false;
        self.stats.revive();
        let p = self.respawn;
        self.player.pos = p;
        self.player.y = self.world.height(p.x, p.y);
        self.player.vy = 0.0;
        self.player.on_ground = true;
        self.hurt = 0.0;
        self.hp_flash = 0.0;
        self.toast("Kau bangkit di titik pulih.");
        self.input.set_capture(true);
    }

    pub(super) fn quick_eat(&mut self) {
        let pick = if self.stats.hp < self.stats.max_hp * 0.6 && self.inv.has(Item::Ramuan, 1) {
            Some(Item::Ramuan)
        } else if self.inv.has(Item::DagingBakar, 1) {
            Some(Item::DagingBakar)
        } else if self.inv.has(Item::Beri, 1) {
            Some(Item::Beri)
        } else if self.inv.has(Item::Ramuan, 1) {
            Some(Item::Ramuan)
        } else {
            None
        };
        match pick {
            Some(it) => {
                if let Some((food, heal)) = self.inv.consume(it) {
                    self.stats.eat(food, heal);
                    self.toast(&format!("{} dipakai.", it.name()));
                }
            }
            None => self.toast("Tidak ada makanan. Cari beri atau panggang daging."),
        }
    }

    fn spawn_critters(&mut self, daylight: f32) {
        if self.spawn_t > 0.0 || self.critters.len() >= 6 {
            return;
        }
        self.spawn_t = 2.4;
        let seq = self.critter_seq;
        let r = noise::hash_f(seq as i32, 1, self.world.seed);
        let a = noise::hash_f(seq as i32, 2, self.world.seed ^ 0x99) * std::f32::consts::TAU;
        let dist = 18.0 + 20.0 * r;
        let p = self.player.pos + Vec2::new(a.cos(), a.sin()) * dist;
        let h = self.world.height(p.x, p.y);
        if h < world::SEA + 0.4 {
            return;
        }
        if (p - self.world.spire).length() < 14.0 || p.length() < 12.0 {
            return;
        }
        let night = 1.0 - daylight;
        let kind = if night > 0.5 && noise::hash_f(seq as i32, 9, 3) < 0.78 { 1 } else { 0 };
        let have = self.critters.iter().filter(|c| c.kind == kind).count();
        if have >= if kind == 1 { 4 } else { 3 } {
            return;
        }
        self.critter_seq += 1;
        let max_hp = if kind == 0 { 38.0 } else { 30.0 };
        self.critters.push(Critter {
            id: seq,
            kind,
            pos: p,
            y: h,
            yaw: a + std::f32::consts::PI,
            hp: max_hp,
            max_hp,
            phase: r * 6.0,
            hurt: 0.0,
            cd: 0.6,
            state: 0,
            timer: 1.5,
            dir: Vec2::ZERO,
            home: p,
        });
    }

    fn update_critters(&mut self, dt: f32, daylight: f32) {
        let t = self.clock;
        let player = self.player.pos;
        let seed = self.world.seed;
        let world = &self.world;
        let mut dmg = 0.0;
        for c in &mut self.critters {
            c.hurt = (c.hurt - dt).max(0.0);
            c.cd = (c.cd - dt).max(0.0);
            c.timer -= dt;
            let to_p = player - c.pos;
            let d = to_p.length();
            if c.kind == 0 {
                // Rusa: jinak, menjelajah, lari bila dekat atau dipukul.
                if d < 7.5 || c.state == 2 {
                    let away = if d > 0.01 { -to_p / d } else { Vec2::X };
                    c.dir = away;
                    c.state = 2;
                    if c.timer > 3.2 {
                        c.timer = 3.2;
                    }
                    if c.timer <= 0.0 && d > 7.5 {
                        c.state = 0;
                        c.timer = 2.0;
                        c.dir = Vec2::ZERO;
                    }
                    c.pos += c.dir * 4.9 * dt;
                } else {
                    if c.timer <= 0.0 {
                        if c.state == 0 {
                            let a = noise::hash_f(c.id as i32, (t * 3.0) as i32, seed ^ 0x11) * std::f32::consts::TAU;
                            c.dir = Vec2::new(a.cos(), a.sin());
                            c.state = 1;
                            c.timer = 2.0 + 2.5 * noise::hash_f(c.id as i32, 5, 0x22);
                        } else {
                            c.state = 0;
                            c.timer = 1.5 + 2.0 * noise::hash_f(c.id as i32, 6, 0x33);
                            c.dir = Vec2::ZERO;
                        }
                    }
                    if c.state == 1 {
                        c.pos += c.dir * 1.5 * dt;
                    }
                }
                if c.dir.length_squared() > 0.01 {
                    c.yaw = (-c.dir.x).atan2(-c.dir.y);
                }
            } else {
                // Bayang: mengejar saat gelap, terbakar cahaya matahari.
                if daylight > 0.72 {
                    c.hp -= dt * 7.0;
                }
                if daylight < 0.5 && d < 28.0 {
                    if d > 0.05 {
                        c.dir = to_p / d;
                    }
                    c.pos += c.dir * 3.05 * dt;
                    c.yaw = (-c.dir.x).atan2(-c.dir.y);
                    if d < 1.8 && c.cd <= 0.0 {
                        c.cd = 1.4;
                        dmg += 9.0;
                        c.pos -= c.dir * 0.8;
                    }
                } else {
                    if c.timer <= 0.0 {
                        let a = noise::hash_f(c.id as i32, (t * 2.0) as i32, seed ^ 0x44) * std::f32::consts::TAU;
                        c.dir = Vec2::new(a.cos(), a.sin());
                        c.timer = 2.5 + 2.0 * noise::hash_f(c.id as i32, 7, 0x55);
                    }
                    let back = c.home - c.pos;
                    let bd = back.length();
                    if bd > 10.0 {
                        c.dir = back / bd;
                    }
                    c.pos += c.dir * 0.9 * dt;
                }
            }
            c.y = world.height(c.pos.x, c.pos.y).max(world::SEA + 0.05);
        }
        self.critters.retain(|c| c.hp > 0.0 && (c.pos - self.player.pos).length() < 75.0);
        if dmg > 0.0 {
            self.damage_player(dmg);
        }
    }

    // ---------- Frame bermain ----------

    pub(super) fn frame_play(&mut self, f: &Frame, dt: f32) {
        self.toast_t = (self.toast_t - dt).max(0.0);
        self.flash = (self.flash - dt * 1.6).max(0.0);
        self.hurt = (self.hurt - dt * 1.8).max(0.0);
        self.hp_flash = (self.hp_flash - dt * 3.0).max(0.0);
        self.swing = (self.swing - dt * 4.5).max(0.0);
        self.attack_cd = (self.attack_cd - dt).max(0.0);
        if let Some(d) = &mut self.dialog {
            d.age += dt;
        }

        self.update_net(dt);
        if self.screen != Screen::Play {
            return;
        }

        let is_guest = self.net.as_ref().map(|n| n.role == Role::Guest).unwrap_or(false);
        if !is_guest {
            self.time += dt / DAY_LEN;
            if self.time >= 1.0 {
                self.time -= 1.0;
                self.day += 1;
            }
        }
        self.clock += dt;

        // Modal: dialog cerita.
        if self.dialog.is_some() {
            self.moving = false;
            let advance = {
                let d = self.dialog.as_ref().unwrap();
                d.age > 0.3 && (f.interact || !f.taps.is_empty())
            };
            if advance {
                let d = self.dialog.as_mut().unwrap();
                d.idx += 1;
                d.age = 0.0;
                if d.idx >= d.lines.len() {
                    let after = d.after;
                    self.dialog = None;
                    if after == DialogAfter::Spire {
                        self.start_ending();
                        self.frame_ending(f, dt);
                        return;
                    }
                }
            }
            self.sync_world();
            self.draw_play(f, dt);
            return;
        }
        if self.bag_open || self.paused {
            self.moving = false;
            self.draw_play(f, dt);
            return;
        }
        if self.dead {
            self.moving = false;
            if f.interact {
                self.revive();
            }
            self.sync_world();
            self.draw_play(f, dt);
            return;
        }

        // Gerak & survival.
        let want_sprint = f.run && f.mv.length() > 0.25 && self.stats.stamina > 1.0;
        let jump_tap = self.touch && self.ui.hit(self.hud.jump, &f.taps);
        let moved = if jump_tap && self.player.on_ground {
            let speed = self.player.update(dt, f.mv, f.look, want_sprint, true, &self.world);
            speed
        } else {
            self.player.update(dt, f.mv, f.look, want_sprint, f.jump, &self.world)
        };
        self.moving = f.mv.length() > 0.25;
        let _ = moved;
        if self.stats.tick(dt, want_sprint && self.moving) {
            self.damage_player(0.0);
        }

        // Properti yang pulih.
        let now = self.clock;
        let mut restore: Vec<(i32, i32)> = Vec::new();
        self.nodes.retain(|_, s| {
            if s.left == 0 && now >= s.regrow {
                restore.push(s.chunk);
                false
            } else {
                true
            }
        });
        for ck in restore {
            self.chunk_queue.push(ck);
        }

        self.focus = self.focus_at();

        let tap_interact = self.touch && self.ui.hit(self.hud.interact, &f.taps);
        let tap_attack = self.touch && self.ui.hit(self.hud.attack, &f.taps);
        let tap_bag = self.touch && self.ui.hit(self.hud.bag, &f.taps);
        let tap_pause = self.ui.hit(self.hud.pause, &f.taps);
        let tap_eat = self.touch && self.ui.hit(self.hud.eat, &f.taps);

        if f.interact || tap_interact {
            self.do_interact();
        }
        if self.screen != Screen::Play {
            self.frame_ending(f, dt);
            return;
        }
        if self.dialog.is_some() {
            self.sync_world();
            self.draw_play(f, dt);
            return;
        }
        if f.attack || tap_attack {
            self.do_attack();
        }
        if tap_eat {
            self.quick_eat();
        }
        if f.bag || tap_bag {
            self.bag_open = true;
            self.bag_note.clear();
            self.input.set_capture(false);
        }
        if f.back || tap_pause {
            self.paused = true;
            self.pause_fresh = true;
            self.input.set_capture(false);
        }

        if self.dialog.is_none() && !self.bag_open && !self.paused {
            let dl = fx::daylight(self.time, self.dawn_k());
            self.spawn_critters(dl);
            self.update_critters(dt, dl);
            self.spawn_t -= dt;
        }

        if self.auth.is_cloud() && !self.auth.busy {
            self.save_t += dt;
            if self.save_t > 90.0 {
                self.save_t = 0.0;
                let data = self.save_json();
                self.auth.save(data);
            }
        }

        self.sync_world();
        self.draw_play(f, dt);
    }
}
