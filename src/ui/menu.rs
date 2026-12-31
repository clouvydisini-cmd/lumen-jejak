//! Layar masuk/daftar, menu utama, dan panel gabung room.

use super::*;
use crate::net::Room;

pub struct AuthIn<'a> {
    pub t: f32,
    pub name: &'a str,
    pub pass: &'a str,
    pub field: u8,
    pub reg: bool,
    pub busy: bool,
    pub err: &'a str,
    pub cloud: bool,
    pub touch: bool,
}

pub struct AuthOut {
    pub focus_name: Rect,
    pub focus_pass: Rect,
    pub login_rect: Rect,
    pub toggle_rect: Rect,
    pub offline_rect: Rect,
    pub kbd: Vec<(Rect, KKey)>,
}

impl Ui {
    pub fn draw_auth(&self, a: &AuthIn) -> AuthOut {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        let pulse = 0.94 + 0.06 * (a.t * 1.3).sin();
        self.tracked("LUMEN", cx, h * 0.075, 92.0, Color::new(0.45, 0.86, 1.0, 0.16 * pulse), true, 20.0, 1);
        self.tracked("LUMEN", cx, h * 0.075, 92.0, Color::new(0.94, 0.97, 1.0, 0.97), true, 20.0, 1);
        self.tracked("BENIH FAJAR", cx, h * 0.215, 25.0, C_GOLD, true, 11.0, 1);
        self.text("RPG SURVIVAL - FANTASY - DUNIA TERBUKA BER-SEED", cx, h * 0.262, 13.0, C_DIM, false, 1);

        let kbd_top = h - 236.0;
        let fy = if a.touch { h * 0.345 } else { h * 0.375 };
        let fw = 400.0;
        let fx = cx - fw * 0.5;
        let title = if a.reg { "DAFTAR AKUN BARU" } else { "MASUK" };
        self.tracked(title, cx, fy - 46.0, 16.0, C_GOLD, true, 5.0, 1);
        let focus_name = self.field(fx, fy, fw, 48.0, "USERNAME", a.name, a.field == 0 && (a.touch || true), false);
        let focus_pass = self.field(fx, fy + 82.0, fw, 48.0, "PASSWORD", a.pass, a.field == 1, true);
        let mode = if a.cloud { "AKUN AWAN SUPABASE AKTIF - akun & simpanan tersimpan di Supabase" } else { "MODE LOKAL - isi SUPABASE_URL + SUPABASE_ANON_KEY saat build untuk akun awan" };
        self.text(mode, cx, fy + 148.0, 12.0, if a.cloud { C_CYAN } else { C_DIM }, false, 1);

        let by = fy + 178.0;
        let bw = 280.0;
        let label = if a.busy { "MEMPROSES..." } else if a.reg { "DAFTAR & MASUK" } else { "MASUK" };
        let login_rect = self.button(cx - bw * 0.5, by, bw, 50.0, label, C_GOLD, true, !a.busy);
        let toggle_rect = self.button(cx - bw * 0.5, by + 62.0, bw, 38.0, if a.reg { "SUDAH PUNYA AKUN? MASUK" } else { "BELUM PUNYA AKUN? DAFTAR" }, C_CYAN, false, !a.busy);
        let offline_rect = self.button(cx - bw * 0.5, by + 110.0, bw, 38.0, "MAINKAN TANPA AKUN (LOKAL)", C_ROSE, false, !a.busy);
        let mut kbd = Vec::new();
        if a.touch {
            self.keyboard(&mut kbd, kbd_top);
        } else {
            self.text("Ketik langsung. TAB ganti kolom, ENTER masuk.", cx, by + 160.0, 13.0, C_DIM, false, 1);
        }
        if !a.err.is_empty() {
            let lines = self.wrap(a.err, 620.0, 14.0, true);
            let y = if a.touch { kbd_top - 40.0 } else { by + 184.0 };
            for (i, l) in lines.iter().enumerate() {
                self.text(l, cx, y + i as f32 * 18.0, 14.0, C_BAD, true, 1);
            }
        }
        self.text("Username: a-z, 0-9, _ atau titik. Password: minimal 6 karakter saat daftar.", cx, h - 18.0, 11.5, C_DIM, false, 1);
        AuthOut { focus_name, focus_pass, login_rect, toggle_rect, offline_rect, kbd }
    }

    pub fn draw_join(&self, j: &JoinIn) -> JoinOut {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        self.panel(0.0, 0.0, w, h, 0.62);
        self.tracked("GABUNG ROOM", cx, h * 0.055, 34.0, C_FG, true, 8.0, 1);
        self.text("Satu HP jadi host (listen server), yang lain ikut room yang sama.", cx, h * 0.115, 14.0, C_DIM, false, 1);

        let lx = w * 0.06;
        let colw = w * 0.42;
        self.tracked("ROOM DI WI-FI YANG SAMA", lx, h * 0.175, 13.0, C_CYAN, true, 3.0, 0);
        let mut y = h * 0.21;
        let mut room_rects = Vec::new();
        if j.searching {
            self.text("Mencari room di jaringan lokal...", lx, y, 18.0, C_GOLD, true, 0);
            y += 34.0;
        } else if j.rooms.is_empty() {
            self.text("Belum ada room terlihat.", lx, y, 17.0, C_DIM, false, 0);
            self.text("Minta host menekan HOST CO-OP, lalu cari lagi.", lx, y + 24.0, 14.0, C_DIM, false, 0);
            y += 60.0;
        }
        for r in j.rooms.iter().take(4) {
            let rect = self.button(lx, y, colw, 46.0, &format!("{}  -  seed {}  -  {} pemain", r.room, r.seed, r.players), C_CYAN, false, true);
            room_rects.push(rect);
            y += 54.0;
        }
        let refresh_rect = self.button(lx, y + 8.0, colw * 0.60, 42.0, "CARI ULANG ROOM LAN", C_CYAN, false, !j.searching);

        let rx = w * 0.54;
        self.tracked("LEWAT INTERNET (KODE ROOM)", rx, h * 0.175, 13.0, C_GOLD, true, 3.0, 0);
        let code_box = self.field(rx, h * 0.215, 230.0, 46.0, "KODE ROOM (4 HURUF)", j.code, j.field == 0, false);
        let lbl = if j.relay { "GABUNG VIA RELAY" } else { "RELAY BELUM DIATUR" };
        let relay_rect = self.button(rx + 246.0, h * 0.215, colw - 246.0, 46.0, lbl, C_GOLD, true, j.relay && j.code.len() >= 3);
        if !j.relay {
            self.text("Isi LUMEN_RELAY_URL dari folder relay/ agar bisa lintas jaringan.", rx, h * 0.315, 12.0, C_DIM, false, 0);
        }
        self.tracked("ATAU IP HOST LAN LANGSUNG", rx, h * 0.375, 13.0, C_CYAN, true, 3.0, 0);
        let ip_box = self.field(rx, h * 0.415, 230.0, 46.0, "IP:PORT HOST", j.ip, j.field == 1, false);
        let lan_rect = self.button(rx + 246.0, h * 0.415, colw - 246.0, 46.0, "GABUNG LAN", C_CYAN, true, j.ip.contains('.') || j.ip.contains(':'));
        if !j.status.is_empty() {
            self.text(j.status, rx, h * 0.495, 14.0, C_GOLD, true, 0);
        }
        let back_rect = self.button(cx - 120.0, h * 0.89, 240.0, 44.0, "KEMBALI", C_ROSE, false, true);
        let mut kbd = Vec::new();
        if j.kbd_open {
            self.keyboard(&mut kbd, h - 232.0);
        }
        JoinOut { refresh_rect, back_rect, room_rects, relay_rect, lan_rect, code_box, ip_box, kbd }
    }

    pub fn draw_menu(&self, m: &MenuIn) -> MenuOut {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        self.panel(0.0, 0.0, w, h, 0.30);
        let pulse = 0.94 + 0.06 * (m.t * 1.3).sin();
        self.tracked("LUMEN", cx, h * 0.05, 80.0, Color::new(0.45, 0.86, 1.0, 0.16 * pulse), true, 18.0, 1);
        self.tracked("LUMEN", cx, h * 0.05, 80.0, Color::new(0.94, 0.97, 1.0, 0.97), true, 18.0, 1);
        self.tracked("BENIH FAJAR", cx, h * 0.178, 23.0, C_GOLD, true, 10.0, 1);
        self.text(&format!("MASUK SEBAGAI {}  -  {}", m.user, if m.cloud { "AKUN AWAN" } else { "MODE LOKAL" }), cx, h * 0.225, 13.0, C_DIM, false, 1);

        let pw = 520.0;
        let px = cx - pw * 0.5;
        let cy0 = h * 0.275;
        self.panel(px, cy0, pw, 92.0, 0.52);
        self.border(px, cy0, pw, 92.0, 1.2, Color::new(0.45, 0.55, 0.78, 0.6));
        draw_rectangle(px * self.s, cy0 * self.s, 3.0 * self.s, 92.0 * self.s, C_GOLD);
        self.tracked("DUNIA UNTUK SEED INI", px + 16.0, cy0 + 10.0, 11.0, C_DIM, true, 2.5, 0);
        self.text(m.mood, px + 16.0, cy0 + 26.0, 22.0, C_GOLD, true, 0);
        let tag = self.wrap(m.tag, pw - 190.0, 13.0, false);
        for (i, l) in tag.iter().take(2).enumerate() {
            self.text(l, px + 16.0, cy0 + 54.0 + i as f32 * 16.0, 13.0, C_DIM, false, 0);
        }
        let vname = ["EMBUN - BARA - KILAT", "GETAR - NYALA - GEMA", "TUNAS - PIJAR - LENTERA"][m.variant % 3];
        self.text("CERITA", px + pw - 16.0, cy0 + 12.0, 10.0, C_DIM, true, 2);
        self.text(vname, px + pw - 16.0, cy0 + 28.0, 14.0, C_CYAN, true, 2);

        let seed_box = self.field(px, cy0 + 124.0, pw - 96.0, 44.0, "SEED DUNIA", m.seed, m.seed_focus, false);
        let random = self.button(px + pw - 86.0, cy0 + 124.0, 86.0, 44.0, "ACAK", C_CYAN, false, true);
        self.text("Seed sama = dunia sama. Seed lain = suasana, tanah, dan cerita bisa lain.", px, cy0 + 176.0, 12.0, C_DIM, false, 0);

        let bw = 320.0;
        let bx = cx - bw * 0.5;
        let mut by = cy0 + 202.0;
        let start_rect = self.button(bx, by, bw, 50.0, "MULAI SENDIRI", C_GOLD, true, true);
        by += 60.0;
        let host_rect = self.button(bx, by, bw, 50.0, "HOST CO-OP (ROOM)", C_CYAN, true, true);
        by += 60.0;
        let join_rect = self.button(bx, by, bw, 46.0, "GABUNG ROOM TEMAN", C_CYAN, false, true);
        by += 58.0;
        let mut cont_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
        if m.has_save {
            cont_rect = self.button(bx, by, bw, 42.0, "LANJUTKAN SIMPANAN AWAN", C_ROSE, false, true);
        }
        let foot_y = h - 46.0;
        let logout_rect = self.button(24.0, foot_y, 150.0, 34.0, "KELUAR AKUN", C_ROSE, false, true);
        let quit_rect = self.button(w - 174.0, foot_y, 150.0, 34.0, "TUTUP GAME", C_ROSE, false, true);
        let hint = if m.touch { "JOYSTICK KIRI = GERAK (DORONG PENUH = LARI)  -  GESER KANAN = LIHAT  -  TOMBOL KANAN = PAKAI / SERANG / LOMPAT" } else { "WASD = GERAK  -  SHIFT = LARI  -  MOUSE = LIHAT  -  E = PAKAI  -  F = SERANG  -  SPASI = LOMPAT  -  I = TAS" };
        self.text(hint, cx, foot_y - 24.0, 11.5, Color::new(0.60, 0.66, 0.82, 0.85), false, 1);
        if !m.status.is_empty() {
            self.text(m.status, cx, foot_y + 44.0, 13.0, C_GOLD, true, 1);
        }
        let mut kbd = Vec::new();
        if m.kbd_open {
            self.keyboard(&mut kbd, h - 236.0);
        }
        MenuOut { start_rect, host_rect, join_rect, seed_box, random, cont_rect, logout_rect, quit_rect, kbd }
    }
}

pub struct JoinIn<'a> {
    pub t: f32,
    pub rooms: &'a [Room],
    pub code: &'a str,
    pub ip: &'a str,
    pub field: u8,
    pub relay: bool,
    pub touch: bool,
    pub searching: bool,
    pub status: &'a str,
    pub kbd_open: bool,
}

pub struct JoinOut {
    pub refresh_rect: Rect,
    pub back_rect: Rect,
    pub room_rects: Vec<Rect>,
    pub relay_rect: Rect,
    pub lan_rect: Rect,
    pub code_box: Rect,
    pub ip_box: Rect,
    pub kbd: Vec<(Rect, KKey)>,
}

pub struct MenuIn<'a> {
    pub t: f32,
    pub seed: &'a str,
    pub mood: &'a str,
    pub tag: &'a str,
    pub variant: usize,
    pub user: &'a str,
    pub cloud: bool,
    pub has_save: bool,
    pub touch: bool,
    pub status: &'a str,
    pub seed_focus: bool,
    pub kbd_open: bool,
}

pub struct MenuOut {
    pub start_rect: Rect,
    pub host_rect: Rect,
    pub join_rect: Rect,
    pub seed_box: Rect,
    pub random: Rect,
    pub cont_rect: Rect,
    pub logout_rect: Rect,
    pub quit_rect: Rect,
    pub kbd: Vec<(Rect, KKey)>,
}
