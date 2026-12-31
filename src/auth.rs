//! Login username + password lewat Supabase Auth, dan simpan/muat awan di tabel `saves`.
//! Bila SUPABASE_URL / SUPABASE_ANON_KEY kosong, game memakai mode lokal (tanpa akun awan).

use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Duration;

pub struct Config {
    pub url: String,
    pub anon: String,
}

fn env_or_build(k: &str) -> Option<String> {
    if let Ok(v) = std::env::var(k) {
        if !v.trim().is_empty() {
            return Some(v.trim().to_owned());
        }
    }
    let v = match k {
        "SUPABASE_URL" => option_env!("SUPABASE_URL"),
        "SUPABASE_ANON_KEY" => option_env!("SUPABASE_ANON_KEY"),
        "LUMEN_RELAY_URL" => option_env!("LUMEN_RELAY_URL"),
        _ => None,
    }?;
    if v.trim().is_empty() {
        None
    } else {
        Some(v.trim().to_owned())
    }
}

/// Baca konfigurasi dari env saat jalan atau env saat build.
pub fn env_or_build_pub(k: &str) -> Option<String> {
    env_or_build(k)
}

/// Alamat Supabase. `None` = mode lokal.
pub fn config() -> Option<Config> {
    let url = env_or_build("SUPABASE_URL")?;
    let anon = env_or_build("SUPABASE_ANON_KEY")?;
    Some(Config { url: url.trim_end_matches('/').to_owned(), anon })
}

#[derive(Clone, Debug)]
pub struct Session {
    pub user_id: String,
    pub token: String,
    pub name: String,
}

#[derive(Debug)]
pub enum AuthMsg {
    Done(Result<Session, String>),
    Saved(Result<(), String>),
    Loaded(Result<Option<String>, String>),
}

pub struct Auth {
    tx: Sender<AuthMsg>,
    rx: Receiver<AuthMsg>,
    pub session: Option<Session>,
    pub busy: bool,
    pub last_error: String,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout(Duration::from_secs(12))
        .build()
}

/// Username menjadi email semu yang valid untuk Supabase Auth.
pub fn email_for(name: &str) -> String {
    format!("{}@lumen.game", norm_name(name))
}

pub fn norm_name(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
        .take(18)
        .collect()
}

/// Validasi nama & sandi. `Err` berisi pesan untuk pemain.
pub fn check_name(name: &str) -> Result<String, String> {
    let n = norm_name(name);
    if n.len() < 3 {
        return Err("Username minimal 3 huruf (a-z, 0-9, _).".to_owned());
    }
    Ok(n)
}

pub fn check_pass(pass: &str, register: bool) -> Result<(), String> {
    if register && pass.len() < 6 {
        return Err("Password minimal 6 karakter.".to_owned());
    }
    if !register && pass.is_empty() {
        return Err("Password belum diisi.".to_owned());
    }
    Ok(())
}

fn err_text(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let msg = v["msg"].as_str().or(v["error_description"].as_str()).or(v["message"].as_str()).or(v["error"].as_str()).unwrap_or("").to_lowercase();
            if msg.contains("invalid login") || msg.contains("invalid_grant") {
                "Username atau password salah.".to_owned()
            } else if msg.contains("email not confirmed") {
                "Email belum dikonfirmasi. Matikan 'Confirm email' di Supabase Auth.".to_owned()
            } else if msg.contains("already registered") || msg.contains("already been registered") {
                "Username sudah dipakai. Coba masuk.".to_owned()
            } else if msg.contains("rate limit") || code == 429 {
                "Terlalu banyak percobaan. Tunggu sebentar.".to_owned()
            } else if msg.contains("password") {
                "Password ditolak server (minimal 6 karakter).".to_owned()
            } else {
                format!("Supabase menolak ({code}): {msg}")
            }
        }
        ureq::Error::Transport(t) => format!("Tidak bisa menghubungi Supabase: {t}"),
    }
}

fn auth_call(cfg: &Config, name: &str, pass: &str, register: bool) -> Result<Session, String> {
    let email = email_for(name);
    if register {
        let body = json!({"email": email, "password": pass, "data": {"username": norm_name(name)}}).to_string();
        let r = agent()
            .post(&format!("{}/auth/v1/signup", cfg.url))
            .set("apikey", &cfg.anon)
            .set("Content-Type", "application/json")
            .send_string(&body);
        match r {
            Ok(resp) => {
                let v: Value = serde_json::from_str(&resp.into_string().unwrap_or_default()).unwrap_or(Value::Null);
                if let Some(tok) = v["access_token"].as_str() {
                    if let Some(uid) = v["user"]["id"].as_str() {
                        return Ok(Session { user_id: uid.to_owned(), token: tok.to_owned(), name: norm_name(name) });
                    }
                }
                // Konfirmasi email aktif, atau akun sudah ada: lanjut coba password grant.
            }
            Err(e) => {
                let t = err_text(e);
                if !t.contains("sudah dipakai") {
                    return Err(t);
                }
            }
        }
    }
    let body = json!({"email": email, "password": pass}).to_string();
    let r = agent()
        .post(&format!("{}/auth/v1/token?grant_type=password", cfg.url))
        .set("apikey", &cfg.anon)
        .set("Content-Type", "application/json")
        .send_string(&body)
        .map_err(err_text)?;
    let v: Value = serde_json::from_str(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null);
    let tok = v["access_token"].as_str().ok_or("Jawaban Supabase tidak berisi token.")?.to_owned();
    let uid = v["user"]["id"].as_str().ok_or("Jawaban Supabase tidak berisi user.")?.to_owned();
    Ok(Session { user_id: uid, token: tok, name: norm_name(name) })
}

fn save_call(cfg: &Config, sess: &Session, data: String) -> Result<(), String> {
    let v: Value = serde_json::from_str(&data).map_err(|_| "Data simpan rusak.".to_owned())?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let body = json!({"user_id": sess.user_id, "data": v, "updated_at": now}).to_string();
    agent()
        .post(&format!("{}/rest/v1/saves?on_conflict=user_id", cfg.url))
        .set("apikey", &cfg.anon)
        .set("Authorization", &format!("Bearer {}", sess.token))
        .set("Content-Type", "application/json")
        .set("Prefer", "resolution=merge-duplicates,return=minimal")
        .send_string(&body)
        .map_err(|e| format!("Gagal simpan awan: {}", err_text(e)))?;
    Ok(())
}

fn load_call(cfg: &Config, sess: &Session) -> Result<Option<String>, String> {
    let url = format!("{}/rest/v1/saves?user_id=eq.{}&select=data", cfg.url, sess.user_id);
    let r = agent()
        .get(&url)
        .set("apikey", &cfg.anon)
        .set("Authorization", &format!("Bearer {}", sess.token))
        .call()
        .map_err(|e| format!("Gagal muat awan: {}", err_text(e)))?;
    let v: Value = serde_json::from_str(&r.into_string().unwrap_or_default()).unwrap_or(Value::Null);
    let data = v.as_array().and_then(|a| a.first()).map(|row| &row["data"]);
    match data {
        Some(d) if d.is_object() => Ok(Some(d.to_string())),
        _ => Ok(None),
    }
}

impl Default for Auth {
    fn default() -> Self {
        Self::new()
    }
}

impl Auth {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self { tx, rx, session: None, busy: false, last_error: String::new() }
    }

    /// Ambil pesan dari thread latar.
    pub fn poll(&mut self) -> Vec<AuthMsg> {
        self.rx.try_iter().collect()
    }

    /// Masuk atau daftar di thread latar.
    pub fn login(&mut self, name: &str, pass: &str, register: bool) {
        self.busy = true;
        self.last_error.clear();
        let tx = self.tx.clone();
        let (name, pass) = (name.to_owned(), pass.to_owned());
        thread::spawn(move || {
            let name = name.trim().to_owned();
            let res = match config() {
                Some(cfg) => auth_call(&cfg, &name, &pass, register),
                None => {
                    // Mode lokal: tidak ada awan, cukup periksa aturan dasar.
                    thread::sleep(Duration::from_millis(350));
                    match check_name(&name).and_then(|n| check_pass(&pass, register).map(|_| n)) {
                        Ok(n) => Ok(Session { user_id: format!("lokal:{}", n), token: String::new(), name: n }),
                        Err(e) => Err(e),
                    }
                }
            };
            let _ = tx.send(AuthMsg::Done(res));
        });
    }

    pub fn is_cloud(&self) -> bool {
        self.session.as_ref().map(|s| !s.token.is_empty()).unwrap_or(false)
    }

    /// Simpan data (JSON) ke Supabase. Diam bila mode lokal.
    pub fn save(&mut self, data: String) {
        let Some(cfg) = config() else { return };
        let Some(sess) = self.session.clone() else { return };
        if sess.token.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(AuthMsg::Saved(save_call(&cfg, &sess, data)));
        });
    }

    /// Muat data awan milik pemain yang sedang masuk.
    pub fn load(&mut self) {
        let Some(cfg) = config() else { return };
        let Some(sess) = self.session.clone() else { return };
        if sess.token.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(AuthMsg::Loaded(load_call(&cfg, &sess)));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_rules() {
        assert_eq!(norm_name("  Fajar_01 "), "fajar_01");
        assert_eq!(email_for("Budi"), "budi@lumen.game");
        assert!(check_name("ab").is_err());
        assert!(check_name("budi").is_ok());
        assert!(check_pass("123", true).is_err());
        assert!(check_pass("123456", true).is_ok());
    }
}
