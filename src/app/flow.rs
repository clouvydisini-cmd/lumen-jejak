//! Transisi layar: masuk/daftar, menu, gabung room, mulai dunia, dan simpanan awan.

use super::*;

impl Game {
    pub(super) fn to_menu(&mut self) {
        self.screen = Screen::Menu;
        self.screen_t = 0.0;
        self.paused = false;
        self.bag_open = false;
        self.dialog = None;
        self.dead = false;
        self.kbd_open = false;
        self.seed_focus = false;
        self.net = None;
        self.input.set_capture(false);
        if self.seed.trim().is_empty() {
            self.seed = noise::random_seed().to_string();
        }
        self.preview = None;
        self.join = JoinState::new();
    }

    fn display_name(&self) -> String {
        self.auth.session.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| "Penjaga".to_owned())
    }

    fn submit_auth(&mut self) {
        if self.auth.busy {
            return;
        }
        let n = self.name.trim().to_owned();
        let n = if n.is_empty() { "tamu".to_owned() } else { n };
        if let Err(e) = auth::check_name(&n) {
            self.auth_err = e;
            return;
        }
        if let Err(e) = auth::check_pass(&self.pass, self.reg) {
            self.auth_err = e;
            return;
        }
        self.auth_err.clear();
        self.name = n.clone();
        self.auth.login(&n, &self.pass, self.reg);
    }

    fn type_char(&mut self, c: char) {
        match self.kbd_target {
            0 => {
                if (c.is_ascii_alphanumeric() || c == '_' || c == '-') && self.seed.chars().count() < 24 {
                    self.seed.push(c);
                }
            }
            1 => {
                if c.is_ascii_alphanumeric() && self.join.code.len() < 4 {
                    self.join.code.push(c.to_ascii_uppercase());
                }
            }
            2 => {
                if (c.is_ascii_digit() || c == '.' || c == ':') && self.join.ip.len() < 24 {
                    self.join.ip.push(c);
                }
            }
            3 => {
                if (c.is_ascii_alphanumeric() || c == '_' || c == '.') && self.name.chars().count() < 18 {
                    self.name.push(c);
                }
            }
            _ => {
                if !c.is_whitespace() && c.is_ascii_graphic() && self.pass.chars().count() < 40 {
                    self.pass.push(c);
                }
            }
        }
    }

    fn backspace(&mut self) {
        match self.kbd_target {
            0 => {
                self.seed.pop();
            }
            1 => {
                self.join.code.pop();
            }
            2 => {
                self.join.ip.pop();
            }
            3 => {
                self.name.pop();
            }
            _ => {
                self.pass.pop();
            }
        }
    }

    fn apply_key(&mut self, k: KKey) {
        match k {
            KKey::Ch(c) => self.type_char(c),
            KKey::Back => self.backspace(),
            KKey::Done => self.key_done(),
        }
    }

    fn key_done(&mut self) {
        self.kbd_open = false;
        self.seed_focus = false;
        if self.kbd_target == 3 || self.kbd_target == 4 {
            self.submit_auth();
        }
    }

    // ---------- Layar masuk ----------

    pub(super) fn frame_auth(&mut self, f: &Frame, _dt: f32) {
        let cloud = auth::config().is_some();
        let out = self.ui.draw_auth(&AuthIn {
            t: self.t,
            name: &self.name,
            pass: &self.pass,
            field: self.field,
            reg: self.reg,
            busy: self.auth.busy,
            err: &self.auth_err,
            cloud,
            touch: self.touch,
        });
        if self.touch {
            let mut key = None;
            for (r, k) in &out.kbd {
                if self.ui.hit(*r, &f.taps) {
                    key = Some(*k);
                }
            }
            if let Some(k) = key {
                self.kbd_target = if self.field == 0 { 3 } else { 4 };
                self.apply_key(k);
            }
            if self.ui.hit(out.focus_name, &f.taps) {
                self.field = 0;
            }
            if self.ui.hit(out.focus_pass, &f.taps) {
                self.field = 1;
            }
        } else {
            for ch in get_char_pressed() {
                if ch == '\t' {
                    self.field = 1 - self.field;
                } else if !ch.is_control() {
                    self.kbd_target = if self.field == 0 { 3 } else { 4 };
                    self.type_char(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.kbd_target = if self.field == 0 { 3 } else { 4 };
                self.backspace();
            }
            if is_key_pressed(KeyCode::Enter) {
                self.submit_auth();
            }
        }
        if self.ui.hit(out.login_rect, &f.taps) {
            self.submit_auth();
        }
        if self.ui.hit(out.toggle_rect, &f.taps) {
            self.reg = !self.reg;
            self.auth_err.clear();
            self.field = 1;
        }
        if self.ui.hit(out.offline_rect, &f.taps) {
            if self.name.trim().is_empty() {
                self.name = "tamu".to_owned();
            }
            if self.pass.is_empty() {
                self.pass = "lokal".to_owned();
            }
            self.reg = false;
            self.submit_auth();
        }
    }

    // ---------- Menu ----------

    pub(super) fn frame_menu(&mut self, f: &Frame, _dt: f32) {
        let need = self.preview.as_ref().map(|(s, _)| s != &self.seed).unwrap_or(true);
        if need {
            let w = World::from_text(&self.seed);
            self.preview = Some((self.seed.clone(), w));
        }
        let (mood, tag, variant) = {
            let w = &self.preview.as_ref().unwrap().1;
            (w.mood.name(), w.mood.tagline(), w.variant)
        };
        let user = self.display_name();
        let seed_focus = self.seed_focus || (self.kbd_open && self.kbd_target == 0);
        let out = self.ui.draw_menu(&MenuIn {
            t: self.t,
            seed: &self.seed,
            mood,
            tag,
            variant,
            user: &user,
            cloud: self.auth.is_cloud(),
            has_save: self.has_save.is_some(),
            touch: self.touch,
            status: &self.status,
            seed_focus,
            kbd_open: self.kbd_open,
        });
        if self.touch {
            if self.kbd_open {
                let mut key = None;
                for (r, k) in &out.kbd {
                    if self.ui.hit(*r, &f.taps) {
                        key = Some(*k);
                    }
                }
                if let Some(k) = key {
                    self.kbd_target = 0;
                    self.apply_key(k);
                }
            }
        } else if self.seed_focus {
            for ch in get_char_pressed() {
                if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                    self.type_char(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.seed.pop();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                self.seed_focus = false;
            }
        }
        if self.ui.hit(out.seed_box, &f.taps) {
            self.seed_focus = true;
            if self.touch {
                self.kbd_open = true;
                self.kbd_target = 0;
            }
        }
        if self.ui.hit(out.random, &f.taps) {
            self.seed = noise::random_seed().to_string();
            self.seed_focus = false;
        }
        if self.ui.hit(out.start_rect, &f.taps) {
            self.kbd_open = false;
            self.start_solo();
            return;
        }
        if self.ui.hit(out.host_rect, &f.taps) {
            self.kbd_open = false;
            self.start_host();
            return;
        }
        if self.ui.hit(out.join_rect, &f.taps) {
            self.kbd_open = false;
            self.enter_join();
            return;
        }
        if !self.has_save.is_none() && self.ui.hit(out.cont_rect, &f.taps) {
            if let Some(data) = self.has_save.clone() {
                self.apply_save(&data);
                return;
            }
        }
        if self.ui.hit(out.logout_rect, &f.taps) {
            self.auth.session = None;
            self.has_save = None;
            self.pass.clear();
            self.field = 0;
            self.auth_err.clear();
            self.screen = Screen::Auth;
            self.screen_t = 0.0;
            self.kbd_open = false;
            self.input.set_capture(false);
            return;
        }
        if self.ui.hit(out.quit_rect, &f.taps) {
            std::process::exit(0);
        }
    }

    // ---------- Mulai dunia ----------

    fn start_world(&mut self, world: World) {
        self.story = story::story(world.variant);
        let spawn = Vec2::new(0.0, 3.4);
        let y = world.height(spawn.x, spawn.y);
        self.player = Player::new(spawn, y);
        self.stats = Stats::new();
        self.inv = Inventory::new();
        self.inv.add(Item::Beri, 2);
        self.inv.add(Item::Kayu, 2);
        self.inv.add(Item::Serat, 1);
        self.shards = [false; 3];
        self.finished = false;
        self.time = 0.07;
        self.day = 0;
        self.clock = 0.0;
        self.campfires.clear();
        self.respawn = spawn;
        self.nodes.clear();
        self.focus = Focus::None;
        self.critters.clear();
        self.critter_seq = 1;
        self.spawn_t = 1.5;
        self.chunks.clear();
        self.chunk_queue.clear();
        self.env_sig = (-1, 0, false, 0, false);
        self.last_chunk = (9999, 9999);
        self.altar_meshes.clear();
        self.altar_lit = [false; 3];
        self.spire_meshes.clear();
        self.spire_state = (0, false);
        self.dialog = None;
        self.toast_t = 0.0;
        self.paused = false;
        self.bag_open = false;
        self.dead = false;
        self.swing = 0.0;
        self.attack_cd = 0.0;
        self.hurt = 0.0;
        self.hp_flash = 0.0;
        self.save_t = 0.0;
        self.kbd_open = false;
        self.seed_focus = false;
        self.ending_t = 0.0;
        self.flash = 1.0;
        self.world = world;
        self.screen = Screen::Play;
        self.screen_t = 0.0;
        self.input.set_capture(true);
    }

    pub(super) fn show_dialog(&mut self, title: &'static str, speaker: &'static str, lines: Vec<&'static str>, after: DialogAfter) {
        self.dialog = Some(Dialog { title, speaker, lines, idx: 0, age: 0.0, after });
        self.bag_open = false;
        self.dead = false;
        self.paused = false;
    }

    fn start_solo(&mut self) {
        self.net = None;
        let world = World::from_text(&self.seed);
        self.start_world(world);
        let lines = self.story.intro.to_vec();
        self.show_dialog("PROLOG", "LUMEN", lines, DialogAfter::None);
    }

    fn make_room_code() -> String {
        const ALPHA: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut r = noise::random_seed();
        let mut s = String::new();
        for _ in 0..4 {
            s.push(ALPHA[(r as usize) % ALPHA.len()] as char);
            r = noise::hash_u32(r as i32, 7, 0x9a1);
        }
        s
    }

    fn make_host_net(&mut self, room: &str, seed: &str, name: &str) -> Option<NetSession> {
        let lan = Lan::host_on(net::PORT, room);
        let url = relay::relay_url();
        let who = format!("{:08x}", noise::random_seed());
        let relay = url.map(|u| relay::start(&u, room, &who));
        if lan.is_none() && relay.is_none() {
            return None;
        }
        Some(NetSession {
            role: Role::Host,
            me: 0,
            who,
            name: name.to_owned(),
            room: room.to_owned(),
            seed: seed.to_owned(),
            lan,
            relay,
            host_addr: None,
            remotes: Vec::new(),
            connecting: false,
            connect_t: 0.0,
            status: String::new(),
            pending_seed: None,
            t_announce: 0.0,
            t_state: 0.0,
            t_time: 0.0,
            t_hello: 0.0,
        })
    }

    fn start_host(&mut self) {
        self.net = None;
        let world = World::from_text(&self.seed);
        let seed_clean = net::clean_seed(&self.seed);
        let room = Self::make_room_code();
        let name = self.display_name();
        let Some(ns) = self.make_host_net(&room, &seed_clean, &name) else {
            self.status = "Gagal membuka room. Coba lagi.".to_owned();
            return;
        };
        self.net = Some(ns);
        self.start_world(world);
        self.toast(&format!("ROOM {} siap! Teman pilih GABUNG ROOM.", room));
        let lines = self.story.intro.to_vec();
        self.show_dialog("PROLOG", "LUMEN", lines, DialogAfter::None);
    }

    fn start_client(&mut self, seed: String, time: f32) {
        let world = World::from_text(&seed);
        self.start_world(world);
        self.seed = seed;
        self.time = time.clamp(0.0, 0.99);
        self.dialog = None;
        let room = self.net.as_ref().map(|n| n.room.clone()).unwrap_or_default();
        self.toast(&format!("Tersambung ke room {}.", room));
    }

    // ---------- Gabung room ----------

    fn enter_join(&mut self) {
        self.screen = Screen::Join;
        self.screen_t = 0.0;
        self.join = JoinState::new();
        self.input.set_capture(false);
        self.start_discovery();
    }

    fn start_discovery(&mut self) {
        let (tx, rx) = channel();
        self.join.rx = Some(rx);
        self.join.searching = true;
        self.join.rooms.clear();
        std::thread::spawn(move || {
            let rooms = net::discover(1300);
            let _ = tx.send(rooms);
        });
    }

    pub(super) fn frame_join(&mut self, f: &Frame, dt: f32) {
        self.update_net(dt);
        if let Some(ns) = &self.net {
            if let Some((seed, time)) = ns.pending_seed.clone() {
                if let Some(n) = self.net.as_mut() {
                    n.pending_seed = None;
                }
                self.start_client(seed, time);
                return;
            }
        }
        if let Some(rx) = &self.join.rx {
            if let Ok(rooms) = rx.try_recv() {
                self.join.rooms = rooms;
                self.join.rx = None;
                self.join.searching = false;
            }
        }
        let relay_on = relay::relay_url().is_some();
        let status = self.net.as_ref().map(|n| n.status.clone()).unwrap_or_default();
        let searching = self.join.searching;
        let out = self.ui.draw_join(&JoinIn {
            t: self.t,
            rooms: &self.join.rooms,
            code: &self.join.code,
            ip: &self.join.ip,
            field: self.join.field,
            relay: relay_on,
            touch: self.touch,
            searching,
            status: &status,
            kbd_open: self.kbd_open,
        });
        if self.touch && self.kbd_open {
            let mut key = None;
            for (r, k) in &out.kbd {
                if self.ui.hit(*r, &f.taps) {
                    key = Some(*k);
                }
            }
            if let Some(k) = key {
                self.kbd_target = if self.join.field == 0 { 1 } else { 2 };
                self.apply_key(k);
            }
        } else if self.seed_focus {
            for ch in get_char_pressed() {
                self.type_char(ch);
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.backspace();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                self.seed_focus = false;
            }
        }
        if self.ui.hit(out.code_box, &f.taps) {
            self.join.field = 0;
            self.seed_focus = true;
            self.kbd_target = 1;
            if self.touch {
                self.kbd_open = true;
            }
        }
        if self.ui.hit(out.ip_box, &f.taps) {
            self.join.field = 1;
            self.seed_focus = true;
            self.kbd_target = 2;
            if self.touch {
                self.kbd_open = true;
            }
        }
        if self.ui.hit(out.refresh_rect, &f.taps) && self.join.rx.is_none() {
            self.start_discovery();
        }
        if self.ui.hit(out.relay_rect, &f.taps) && relay_on && self.join.code.len() >= 3 {
            self.join_relay(&self.join.code.clone());
        }
        if self.ui.hit(out.lan_rect, &f.taps) {
            let ip = self.join.ip.clone();
            if let Some(addr) = parse_addr(&ip) {
                let room = if self.join.code.trim().is_empty() { "LAN".to_owned() } else { self.join.code.clone() };
                self.join_lan(room, addr);
            } else if let Some(n) = self.net.as_mut() {
                n.status = "Alamat tidak valid. Contoh: 192.168.1.7:45454".to_owned();
            }
        }
        for (i, r) in out.room_rects.iter().enumerate() {
            if self.ui.hit(*r, &f.taps) {
                if let Some(rm) = self.join.rooms.get(i) {
                    let (room, addr) = (rm.room.clone(), rm.addr);
                    self.join_lan(room, addr);
                }
            }
        }
        if self.ui.hit(out.back_rect, &f.taps) || f.back {
            self.to_menu();
        }
    }

    fn join_lan(&mut self, room: String, addr: SocketAddr) {
        let Some(mut lan) = Lan::client() else { return };
        lan.host_addr = Some(addr);
        let who = format!("{:08x}", noise::random_seed());
        let me = 1 + (noise::hash_u32(3, 4, noise::random_seed()) % 4) as u8;
        let name = self.display_name();
        self.net = Some(NetSession {
            role: Role::Guest,
            me,
            who,
            name,
            room,
            seed: self.seed.clone(),
            lan: Some(lan),
            relay: None,
            host_addr: Some(addr),
            remotes: Vec::new(),
            connecting: true,
            connect_t: 0.0,
            status: "Menyambung ke host di LAN...".to_owned(),
            pending_seed: None,
            t_announce: 0.0,
            t_state: 0.0,
            t_time: 0.0,
            t_hello: 0.0,
        });
    }

    fn join_relay(&mut self, code: &str) {
        let Some(url) = relay::relay_url() else { return };
        let room = code.trim().to_uppercase();
        if room.len() < 3 {
            return;
        }
        let who = format!("{:08x}", noise::random_seed());
        let me = 1 + (noise::hash_u32(5, 6, noise::random_seed()) % 4) as u8;
        let name = self.display_name();
        let relay = relay::start(&url, &room, &who);
        self.net = Some(NetSession {
            role: Role::Guest,
            me,
            who,
            name,
            room,
            seed: self.seed.clone(),
            lan: None,
            relay: Some(relay),
            host_addr: None,
            remotes: Vec::new(),
            connecting: true,
            connect_t: 0.0,
            status: "Menyambung lewat relay...".to_owned(),
            pending_seed: None,
            t_announce: 0.0,
            t_state: 0.0,
            t_time: 0.0,
            t_hello: 0.0,
        });
    }

    // ---------- Simpanan awan ----------

    pub(super) fn save_json(&self) -> String {
        let inv: Vec<u32> = self.inv.n.to_vec();
        let fires: Vec<[f32; 2]> = self.campfires.iter().map(|c| [c.pos.x, c.pos.y]).collect();
        serde_json::json!({
            "seed": self.world.seed_text,
            "x": self.player.pos.x,
            "z": self.player.pos.y,
            "yaw": self.player.yaw,
            "pitch": self.player.pitch,
            "hp": self.stats.hp,
            "max_hp": self.stats.max_hp,
            "hunger": self.stats.hunger,
            "stamina": self.stats.stamina,
            "level": self.stats.level,
            "xp": self.stats.xp,
            "inv": inv,
            "shards": self.shards,
            "finished": self.finished,
            "time": self.time,
            "day": self.day,
            "campfires": fires,
            "respawn": [self.respawn.x, self.respawn.y],
        })
        .to_string()
    }

    pub(super) fn save_cloud(&mut self) {
        if !self.auth.is_cloud() {
            self.toast("Mode lokal: simpanan awan tidak aktif.");
            return;
        }
        if self.auth.busy {
            self.toast("Masih memproses, coba sebentar lagi.");
            return;
        }
        let data = self.save_json();
        self.auth.save(data);
        self.toast("Menyimpan ke awan...");
    }

    fn apply_save(&mut self, data: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else {
            self.status = "Simpanan rusak.".to_owned();
            return;
        };
        let seed = v["seed"].as_str().unwrap_or("fajar").to_owned();
        let world = World::from_text(&seed);
        self.net = None;
        self.start_world(world);
        self.seed = seed;
        self.player.pos = Vec2::new(v["x"].as_f64().unwrap_or(0.0) as f32, v["z"].as_f64().unwrap_or(3.4) as f32);
        self.player.y = self.world.height(self.player.pos.x, self.player.pos.y);
        self.player.yaw = v["yaw"].as_f64().unwrap_or(0.0) as f32;
        self.player.pitch = v["pitch"].as_f64().unwrap_or(0.0) as f32;
        self.stats.hp = (v["hp"].as_f64().unwrap_or(100.0) as f32).max(1.0);
        self.stats.max_hp = v["max_hp"].as_f64().unwrap_or(100.0) as f32;
        self.stats.hunger = v["hunger"].as_f64().unwrap_or(80.0) as f32;
        self.stats.stamina = v["stamina"].as_f64().unwrap_or(100.0) as f32;
        self.stats.level = v["level"].as_u64().unwrap_or(1) as u32;
        self.stats.xp = v["xp"].as_f64().unwrap_or(0.0) as f32;
        if let Some(arr) = v["inv"].as_array() {
            for (i, x) in arr.iter().take(10).enumerate() {
                self.inv.n[i] = x.as_u64().unwrap_or(0) as u32;
            }
        }
        if let Some(arr) = v["shards"].as_array() {
            for (i, x) in arr.iter().take(3).enumerate() {
                self.shards[i] = x.as_bool().unwrap_or(false);
            }
        }
        self.finished = v["finished"].as_bool().unwrap_or(false);
        self.time = v["time"].as_f64().unwrap_or(0.07) as f32;
        self.day = v["day"].as_u64().unwrap_or(0) as u32;
        if let Some(arr) = v["campfires"].as_array() {
            for c in arr {
                if let Some(p) = c.as_array() {
                    if p.len() == 2 {
                        let pos = Vec2::new(p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(0.0) as f32);
                        let y = self.world.height(pos.x, pos.y);
                        self.campfires.push(Campfire { pos, y });
                    }
                }
            }
        }
        if let Some(p) = v["respawn"].as_array() {
            if p.len() == 2 {
                self.respawn = Vec2::new(p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(3.4) as f32);
            }
        }
        self.show_dialog(
            "SIMPAAN DIMUAT",
            "LUMEN",
            vec![
                "Perjalananmu berlanjut dari tempat terakhir.",
                "Ikuti kompas. Dunia ini masih sama seperti saat kau pergi.",
            ],
            DialogAfter::None,
        );
    }

    /// Kembali ke menu dari jeda/akhir: simpan awan bila akun awan.
    pub(super) fn quit_to_menu(&mut self) {
        if self.screen == Screen::Play && self.auth.is_cloud() && !self.auth.busy {
            let data = self.save_json();
            self.auth.save(data);
        }
        self.to_menu();
    }
}

fn parse_addr(s: &str) -> Option<SocketAddr> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(a) = t.parse::<SocketAddr>() {
        return Some(a);
    }
    format!("{}:{}", t, net::PORT).parse::<SocketAddr>().ok()
}
