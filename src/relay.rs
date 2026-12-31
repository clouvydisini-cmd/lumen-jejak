//! Klien relay HTTP untuk bermain lintas jaringan (internet) lewat server kecil di Replit.
//! Host tetap listen server (dunia berjalan di HP host); relay hanya meneruskan pesan.
//! Beberapa pesan digabung dengan baris baru supaya hemat permintaan.

use crate::auth::env_or_build_pub as env_or_build;
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Duration;

/// Alamat relay (mis. https://lumen-relay.namarepl.replit.dev). `None` = relay mati.
pub fn relay_url() -> Option<String> {
    env_or_build("LUMEN_RELAY_URL").map(|u| u.trim_end_matches('/').to_owned())
}

pub struct Relay {
    cmd: Sender<String>,
    pub rx: Receiver<String>,
    pub me: String,
}

/// Mulai klien relay untuk satu kode room. Thread latar mengirim & mengambil pesan.
pub fn start(url: &str, room: &str, me: &str) -> Relay {
    let (cmd_tx, cmd_rx) = channel::<String>();
    let (ev_tx, ev_rx) = channel::<String>();
    let base = format!("{}/room/{}", url.trim_end_matches('/'), room);
    let me_own = me.to_owned();
    let me_label = me.to_owned();
    thread::spawn(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(4))
            .timeout_read(Duration::from_secs(6))
            .build();
        let mut since: u64 = 0;
        loop {
            // Kuras antrean kirim dan gabungkan menjadi beberapa POST.
            let mut batch: Vec<String> = Vec::new();
            while let Ok(msg) = cmd_rx.try_recv() {
                batch.push(msg);
            }
            for group in batch.chunks(10) {
                let body = json!({"from": me_own, "data": group.join("\n")}).to_string();
                let _ = agent
                    .post(&format!("{base}/send"))
                    .set("Content-Type", "application/json")
                    .send_string(&body);
            }
            if let Ok(resp) = agent.get(&format!("{base}/recv?since={since}")).call() {
                if let Ok(txt) = resp.into_string() {
                    if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                        if let Some(s) = v["seq"].as_u64() {
                            since = s;
                        }
                        if let Some(arr) = v["msgs"].as_array() {
                            for m in arr {
                                if m["from"].as_str() == Some(me_own.as_str()) {
                                    continue;
                                }
                                if let Some(d) = m["data"].as_str() {
                                    for line in d.lines() {
                                        if !line.trim().is_empty() {
                                            let _ = ev_tx.send(line.to_owned());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            thread::sleep(Duration::from_millis(85));
        }
    });
    Relay { cmd: cmd_tx, rx: ev_rx, me: me_label }
}

impl Relay {
    pub fn send(&self, msg: &str) {
        let _ = self.cmd.send(msg.to_owned());
    }

    pub fn poll(&self) -> Vec<String> {
        self.rx.try_iter().collect()
    }
}
