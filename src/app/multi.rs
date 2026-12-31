//! Jaringan co-op: host = listen server (dunia berjalan di HP host).
//! Transport: UDP untuk LAN, relay HTTP untuk lintas internet.

use super::*;

fn upsert_remote(remotes: &mut Vec<Remote>, id: u8, name: &str, x: f32, z: f32, y: f32, yaw: f32, anim: u8) {
    if let Some(r) = remotes.iter_mut().find(|r| r.id == id) {
        r.name = name.to_owned();
        r.pos = Vec2::new(x, z);
        r.y = y;
        r.yaw = yaw;
        r.anim = anim;
        r.age = 0.0;
    } else {
        remotes.push(Remote { id, name: name.to_owned(), pos: Vec2::new(x, z), y, yaw, anim, age: 0.0 });
    }
}

impl Game {
    pub(super) fn update_net(&mut self, dt: f32) {
        let Some(net0) = self.net.as_ref() else { return };
        let is_host = net0.role == Role::Host;
        let my_id = net0.me;
        let my_name = net0.name.clone();
        let my_state = Msg::State {
            id: my_id,
            name: my_name,
            x: self.player.pos.x,
            z: self.player.pos.y,
            y: self.player.y,
            yaw: self.player.yaw,
            anim: if self.moving { 1 } else { 0 },
        };
        let cur_time = self.time;
        let mut got_time: Option<f32> = None;

        let net = self.net.as_mut().unwrap();
        net.t_announce += dt;
        net.t_state += dt;
        net.t_time += dt;
        net.t_hello += dt;

        let mut incoming: Vec<(Option<SocketAddr>, Msg)> = Vec::new();
        if let Some(lan) = net.lan.as_mut() {
            for (addr, m) in lan.poll() {
                incoming.push((Some(addr), m));
            }
        }
        if let Some(relay) = net.relay.as_ref() {
            for s in relay.poll() {
                if let Some(m) = net::decode(&s) {
                    incoming.push((None, m));
                }
            }
        }

        let mut direct: Vec<(SocketAddr, Msg)> = Vec::new();
        for (addr, m) in incoming {
            match m {
                Msg::Hello { id, name } => {
                    if is_host {
                        let taken = net.remotes.iter().any(|r| r.id == id && r.name != name);
                        let rid = if (1..=4).contains(&id) && !taken {
                            id
                        } else {
                            (1..=4u8)
                                .find(|i| !net.remotes.iter().any(|r| r.id == *i && r.name != name))
                                .unwrap_or(id)
                        };
                        let welcome = Msg::Welcome { id: rid, seed: net.seed.clone(), time: cur_time, name: net.name.clone() };
                        if let Some(a) = addr {
                            if let Some(lan) = net.lan.as_mut() {
                                if lan.add_guest(a) {
                                    direct.push((a, welcome));
                                }
                            }
                        } else if let Some(r) = net.relay.as_ref() {
                            r.send(&net::encode(&welcome));
                        }
                        if !net.remotes.iter().any(|r| r.id == rid) {
                            net.remotes.push(Remote { id: rid, name: name.clone(), pos: Vec2::ZERO, y: 0.0, yaw: 0.0, anim: 0, age: 5.0 });
                        }
                    }
                }
                Msg::Welcome { id, seed, time, name } => {
                    if !is_host && net.connecting {
                        net.connecting = false;
                        net.me = id;
                        net.status = format!("Tersambung ke {}!", name);
                        net.pending_seed = Some((seed, time));
                    }
                }
                Msg::State { id, name, x, z, y, yaw, anim } => {
                    if id == my_id {
                        continue;
                    }
                    if is_host {
                        upsert_remote(&mut net.remotes, id, &name, x, z, y, yaw, anim);
                        let m2 = Msg::State { id, name, x, z, y, yaw, anim };
                        if let Some(lan) = net.lan.as_mut() {
                            lan.send_guests(&m2, addr);
                        }
                        if let Some(r) = net.relay.as_ref() {
                            r.send(&net::encode(&m2));
                        }
                    } else {
                        upsert_remote(&mut net.remotes, id, &name, x, z, y, yaw, anim);
                    }
                }
                Msg::Time(t) => {
                    if !is_host {
                        got_time = Some(t);
                    }
                }
                Msg::Bye(id) => {
                    net.remotes.retain(|r| r.id != id);
                    if let Some(a) = addr {
                        if let Some(lan) = net.lan.as_mut() {
                            lan.remove_guest(a);
                        }
                    }
                }
            }
        }
        for (a, m) in direct {
            if let Some(lan) = net.lan.as_ref() {
                lan.send(a, &m);
            }
        }
        for r in net.remotes.iter_mut() {
            r.age += dt;
        }
        net.remotes.retain(|r| r.age < 8.0);

        let enc = net::encode(&my_state);
        if is_host {
            if net.t_announce >= 1.0 {
                net.t_announce = 0.0;
                let seed = net.seed.clone();
                if let Some(lan) = net.lan.as_ref() {
                    lan.announce(&seed);
                }
            }
            if net.t_state >= 0.1 {
                net.t_state = 0.0;
                if let Some(lan) = net.lan.as_ref() {
                    lan.send_guests(&my_state, None);
                }
                if let Some(r) = net.relay.as_ref() {
                    r.send(&enc);
                }
            }
            if net.t_time >= 2.0 {
                net.t_time = 0.0;
                let tm = Msg::Time(cur_time);
                if let Some(lan) = net.lan.as_ref() {
                    lan.send_guests(&tm, None);
                }
                if let Some(r) = net.relay.as_ref() {
                    r.send(&net::encode(&tm));
                }
            }
        } else {
            net.connect_t += dt;
            if net.connecting {
                if net.t_hello >= 0.6 {
                    net.t_hello = 0.0;
                    let hello = Msg::Hello { id: net.me, name: net.name.clone() };
                    if let Some(lan) = net.lan.as_ref() {
                        if let Some(a) = net.host_addr {
                            lan.send(a, &hello);
                        }
                    }
                    if let Some(r) = net.relay.as_ref() {
                        r.send(&net::encode(&hello));
                    }
                }
                if net.connect_t > 9.0 && net.connect_t < 9.5 {
                    net.status = "Host belum menjawab. Pastikan kode/IP benar dan host masih membuka room.".to_owned();
                }
            } else if net.t_state >= 0.1 {
                net.t_state = 0.0;
                if let Some(lan) = net.lan.as_ref() {
                    if let Some(a) = net.host_addr {
                        lan.send(a, &my_state);
                    }
                }
                if let Some(r) = net.relay.as_ref() {
                    r.send(&enc);
                }
            }
        }
        if let Some(t) = got_time {
            if !is_host {
                self.time = t.clamp(0.0, 0.999);
            }
        }
    }
}
