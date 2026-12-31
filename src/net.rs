//! Protokol co-op listen server: host = pemain yang memulai dunia.
//! Transport: UDP untuk satu Wi-Fi (LAN), atau relay HTTP untuk lintas internet.

use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const PORT: u16 = 45454;
pub const DISCOVERY_PORT: u16 = 45455;
pub const MAX_PLAYERS: usize = 5;
pub const WORLD_SEED_CLEAN: usize = 24;

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Hello { id: u8, name: String },
    Welcome { id: u8, seed: String, time: f32, name: String },
    State { id: u8, name: String, x: f32, z: f32, y: f32, yaw: f32, anim: u8 },
    Time(f32),
    Bye(u8),
}

fn clean_name(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == ' ')
        .take(14)
        .collect()
}

pub fn clean_seed(s: &str) -> String {
    let t: String = s
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(WORLD_SEED_CLEAN)
        .collect();
    if t.is_empty() {
        "fajar".to_owned()
    } else {
        t
    }
}

pub fn encode(m: &Msg) -> String {
    match m {
        Msg::Hello { id, name } => format!("H|{}|{}", id, clean_name(name)),
        Msg::Welcome { id, seed, time, name } => {
            let seed = clean_seed(seed);
            let seed = if seed.is_empty() { "fajar".to_owned() } else { seed };
            format!("W|{}|{}|{:.3}|{}", id, seed, time, clean_name(name))
        }
        Msg::State { id, name, x, z, y, yaw, anim } => {
            format!("P|{}|{}|{:.2}|{:.2}|{:.2}|{:.2}|{}", id, clean_name(name), x, z, y, yaw, anim)
        }
        Msg::Time(t) => format!("T|{:.4}", t),
        Msg::Bye(id) => format!("B|{}", id),
    }
}

pub fn decode(s: &str) -> Option<Msg> {
    let p: Vec<&str> = s.trim().split('|').collect();
    match *p.first()? {
        "H" if p.len() >= 3 => Some(Msg::Hello { id: p[1].parse().ok()?, name: p[2].to_owned() }),
        "W" if p.len() >= 5 => Some(Msg::Welcome {
            id: p[1].parse().ok()?,
            seed: p[2].to_owned(),
            time: p[3].parse().ok()?,
            name: p[4].to_owned(),
        }),
        "P" if p.len() >= 8 => Some(Msg::State {
            id: p[1].parse().ok()?,
            name: p[2].to_owned(),
            x: p[3].parse().ok()?,
            z: p[4].parse().ok()?,
            y: p[5].parse().ok()?,
            yaw: p[6].parse().ok()?,
            anim: p[7].parse().ok()?,
        }),
        "T" if p.len() >= 2 => Some(Msg::Time(p[1].parse().ok()?)),
        "B" if p.len() >= 2 => Some(Msg::Bye(p[1].parse().ok()?)),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Room {
    pub room: String,
    pub addr: SocketAddr,
    pub seed: String,
    pub players: u8,
}

/// Socket UDP untuk host (guests terdaftar) atau client (host_addr terisi).
pub struct Lan {
    pub sock: UdpSocket,
    pub is_host: bool,
    pub guests: Vec<SocketAddr>,
    pub host_addr: Option<SocketAddr>,
    pub room: String,
}

impl Lan {
    fn wrap(sock: UdpSocket, is_host: bool, room: &str) -> Option<Lan> {
        sock.set_nonblocking(true).ok()?;
        let _ = sock.set_broadcast(true);
        Some(Lan { sock, is_host, guests: Vec::new(), host_addr: None, room: room.to_owned() })
    }

    pub fn host() -> Option<Lan> {
        Self::host_on(PORT, "LUMEN")
    }

    pub fn host_on(port: u16, room: &str) -> Option<Lan> {
        let sock = UdpSocket::bind(("0.0.0.0", port)).ok()?;
        Self::wrap(sock, true, room)
    }

    pub fn client() -> Option<Lan> {
        let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
        Self::wrap(sock, false, "")
    }

    pub fn port(&self) -> u16 {
        self.sock.local_addr().map(|a| a.port()).unwrap_or(PORT)
    }

    /// Umumkan room di LAN (broadcast). Dipanggil berkala oleh host.
    pub fn announce(&self, seed: &str) {
        let msg = format!("LUMEN|{}|{}|{}|{}", self.room, self.port(), clean_seed(seed), self.guests.len() + 1);
        let _ = self.sock.send_to(msg.as_bytes(), ("255.255.255.255", DISCOVERY_PORT));
    }

    pub fn send(&self, addr: SocketAddr, m: &Msg) {
        let _ = self.sock.send_to(encode(m).as_bytes(), addr);
    }

    pub fn send_guests(&self, m: &Msg, except: Option<SocketAddr>) {
        let s = encode(m);
        for g in &self.guests {
            if Some(*g) != except {
                let _ = self.sock.send_to(s.as_bytes(), g);
            }
        }
    }

    /// Ambil semua paket yang masuk: (pengirim, pesan).
    pub fn poll(&mut self) -> Vec<(SocketAddr, Msg)> {
        let mut out = Vec::new();
        let mut buf = [0u8; 256];
        loop {
            match self.sock.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if let Ok(s) = std::str::from_utf8(&buf[..n]) {
                        if let Some(m) = decode(s) {
                            out.push((addr, m));
                        }
                    }
                }
                Err(_) => break,
            }
        }
        out
    }

    /// Daftarkan guest baru (host). `false` bila room penuh.
    pub fn add_guest(&mut self, addr: SocketAddr) -> bool {
        if self.guests.contains(&addr) {
            return true;
        }
        if self.guests.len() + 2 > MAX_PLAYERS {
            return false;
        }
        self.guests.push(addr);
        true
    }

    pub fn remove_guest(&mut self, addr: SocketAddr) {
        self.guests.retain(|g| *g != addr);
    }
}

/// Cari room di LAN selama `ms` milidetik. Memblokir; panggil dari thread.
pub fn discover(ms: u64) -> Vec<Room> {
    let Ok(sock) = UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT)) else {
        return Vec::new();
    };
    let _ = sock.set_nonblocking(false);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(100)));
    let _ = sock.set_broadcast(true);
    let _ = sock.send_to(b"LUMEN?", ("255.255.255.255", DISCOVERY_PORT));
    let end = Instant::now() + Duration::from_millis(ms);
    let mut out: Vec<Room> = Vec::new();
    let mut buf = [0u8; 512];
    while Instant::now() < end {
        if let Ok((n, addr)) = sock.recv_from(&mut buf) {
            let Ok(s) = std::str::from_utf8(&buf[..n]) else { continue };
            let p: Vec<&str> = s.trim().split('|').collect();
            if p.len() >= 5 && p[0] == "LUMEN" {
                let Some(port) = p[2].parse::<u16>().ok() else { continue };
                let room = p[1].to_owned();
                if out.iter().any(|r| r.room == room) {
                    continue;
                }
                out.push(Room {
                    room,
                    addr: SocketAddr::new(addr.ip(), port),
                    seed: p[3].to_owned(),
                    players: p[4].parse().unwrap_or(1),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_roundtrip() {
        let msgs = vec![
            Msg::Hello { id: 2, name: "Budi".into() },
            Msg::Welcome { id: 2, seed: "fajar-7".into(), time: 0.25, name: "Ani".into() },
            Msg::State { id: 1, name: "Ani".into(), x: 12.5, z: -3.25, y: 2.0, yaw: 1.5, anim: 1 },
            Msg::Time(0.75),
            Msg::Bye(3),
        ];
        for m in msgs {
            let s = encode(&m);
            let back = decode(&s).expect("decode");
            match (&m, &back) {
                (Msg::Welcome { seed: a, .. }, Msg::Welcome { seed: b, .. }) => assert_eq!(a, b),
                _ => assert_eq!(m, back, "roundtrip {s}"),
            }
        }
        assert!(decode("ngawur").is_none());
        assert_eq!(clean_seed("  Fajar 77!! "), "Fajar77");
    }

    #[test]
    fn udp_loopback_host_and_guest() {
        let mut host = Lan::host_on(0, "LUMEN").expect("host socket");
        let port = host.port();
        let mut guest = Lan::client().expect("client socket");
        let host_addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        guest.send(host_addr, &Msg::Hello { id: 1, name: "Tamu".into() });
        let mut got_hello = false;
        for _ in 0..40 {
            for (addr, m) in host.poll() {
                if matches!(m, Msg::Hello { id: 1, .. }) {
                    got_hello = true;
                    assert!(host.add_guest(addr));
                    host.send(addr, &Msg::Welcome { id: 1, seed: "benih".to_owned(), time: 0.1, name: "Host".into() });
                }
            }
            if got_hello {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(got_hello, "host menerima HELLO");
        let mut got_welcome = false;
        for _ in 0..40 {
            if guest.poll().iter().any(|(_, m)| matches!(m, Msg::Welcome { .. })) {
                got_welcome = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(got_welcome, "guest menerima WELCOME");
    }
}
