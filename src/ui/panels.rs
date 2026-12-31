//! Panel tas/kerajinan, dialog cerita, jeda, tumbang, epilog, dan toast.

use super::*;
use crate::items::{Inventory, Item, Stats, ITEMS, RECIPES};

pub struct BagIn<'a> {
    pub inv: &'a Inventory,
    pub stats: &'a Stats,
    pub touch: bool,
    pub note: &'a str,
}

pub struct BagOut {
    pub close: Rect,
    pub craft_rects: Vec<Rect>,
    pub eat_rects: Vec<(Rect, Item)>,
    pub close_rect: Rect,
}

impl Ui {
    pub fn draw_bag(&self, b: &BagIn) -> BagOut {
        let (w, h) = (self.uw(), self.uh());
        let x = w * 0.05;
        let y = h * 0.06;
        let bw = w * 0.90;
        let bh = h * 0.86;
        self.panel(0.0, 0.0, w, h, 0.55);
        self.panel(x, y, bw, bh, 0.86);
        self.border(x, y, bw, bh, 1.4, Color::new(0.55, 0.62, 0.85, 0.7));
        self.tracked("TAS & KERAJINAN", x + 22.0, y + 16.0, 20.0, C_FG, true, 5.0, 0);
        self.text(&format!("LV {}  -  NYAWA {:.0}/{:.0}  -  KENYANG {:.0}  -  STAMINA {:.0}", b.stats.level, b.stats.hp, b.stats.max_hp, b.stats.hunger, b.stats.stamina), x + bw - 22.0, y + 21.0, 14.0, C_DIM, true, 2);
        let mut out = BagOut {
            close: Rect::new(0.0, 0.0, 0.0, 0.0),
            craft_rects: Vec::new(),
            eat_rects: Vec::new(),
            close_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
        };

        // Kolom kiri: isi tas.
        let lx = x + 22.0;
        let colw = bw * 0.44;
        let mut ly = y + 62.0;
        self.tracked("BAWAAN", lx, ly, 12.0, C_CYAN, true, 3.0, 0);
        ly += 22.0;
        for it in ITEMS {
            let n = b.inv.count(it);
            let col = if n > 0 { C_FG } else { Color::new(0.45, 0.5, 0.62, 0.8) };
            self.text(it.name(), lx, ly, 18.0, col, true, 0);
            self.text(&format!("x{}", n), lx + 188.0, ly, 18.0, if n > 0 { C_GOLD } else { col }, true, 2);
            if it.edible() && n > 0 {
                let btn = self.button(lx + colw - 88.0, ly - 4.0, 88.0, 28.0, if it == Item::Ramuan { "MINUM" } else { "MAKAN" }, C_GOLD, false, true);
                out.eat_rects.push((btn, it));
            }
            self.text(it.note(), lx + 206.0, ly + 3.0, 11.0, C_DIM, false, 0);
            ly += 36.0;
        }

        // Kolom kanan: resep.
        let rx = x + bw * 0.50 + 10.0;
        let rw = bw * 0.47;
        let mut ry = y + 62.0;
        self.tracked("KERAJINAN", rx, ry, 12.0, C_GOLD, true, 3.0, 0);
        ry += 22.0;
        for (i, r) in RECIPES.iter().enumerate() {
            let ok = b.inv.can_craft(r);
            self.panel(rx, ry, rw, 74.0, if ok { 0.42 } else { 0.22 });
            if ok {
                draw_rectangle(rx * self.s, ry * self.s, 2.5 * self.s, 74.0 * self.s, C_GOLD);
            }
            self.text(r.name, rx + 14.0, ry + 8.0, 19.0, if ok { C_FG } else { C_DIM }, true, 0);
            self.text(r.note, rx + 14.0, ry + 30.0, 12.0, C_DIM, false, 0);
            let mut cost = String::new();
            for (it, c) in r.cost {
                if c > 0 {
                    let have = b.inv.count(it);
                    if !cost.is_empty() {
                        cost.push_str("  ");
                    }
                    cost.push_str(&format!("{} x{} ({})", it.name(), c, have));
                }
            }
            self.text(&cost, rx + 14.0, ry + 49.0, 12.5, if ok { C_CYAN } else { C_DIM }, true, 0);
            let btn = self.button(rx + rw - 96.0, ry + 20.0, 86.0, 36.0, if r.fire { "PASANG" } else { "BUAT" }, C_GOLD, ok, ok);
            out.craft_rects.push(btn);
            ry += 82.0;
        }
        if !b.note.is_empty() {
            self.text(b.note, rx, ry + 4.0, 14.0, C_GOLD, true, 0);
        }
        let close = self.button(x + bw - 150.0, y + bh - 52.0, 128.0, 38.0, "TUTUP", C_ROSE, false, true);
        out.close_rect = close;
        out.close = close;
        let hint = if b.touch { "Ketuk item untuk makan. Tutup dengan TUTUP." } else { "Tekan I / TAB / ESC untuk menutup." };
        self.text(hint, x + 22.0, y + bh - 42.0, 13.0, C_DIM, false, 0);
        out
    }

    /// Panel dialog cerita di bawah layar. Mengembalikan Rect tombol lanjut.
    pub fn draw_dialog(&self, title: &str, speaker: &str, text: &str, idx: usize, total: usize, touch: bool) -> Rect {
        let (w, h) = (self.uw(), self.uh());
        let bw = w * 0.72;
        let bh = 148.0;
        let x = w * 0.5 - bw * 0.5;
        let y = h - bh - 34.0;
        self.panel(x, y, bw, bh, 0.80);
        self.border(x, y, bw, bh, 1.4, Color::new(0.60, 0.66, 0.9, 0.7));
        draw_rectangle(x * self.s, y * self.s, 3.0 * self.s, bh * self.s, C_GOLD);
        self.tracked(title, x + 22.0, y + 14.0, 12.0, C_GOLD, true, 3.0, 0);
        self.text(&format!("{}/{}", idx + 1, total), x + bw - 22.0, y + 14.0, 12.0, C_DIM, true, 2);
        self.tracked(speaker, x + 22.0, y + 36.0, 15.0, C_CYAN, true, 4.0, 0);
        let lines = self.wrap(text, bw - 190.0, 20.0, true);
        for (i, l) in lines.iter().take(3).enumerate() {
            self.text(l, x + 22.0, y + 62.0 + i as f32 * 25.0, 20.0, C_FG, true, 0);
        }
        self.button(x + bw - 150.0, y + bh - 52.0, 126.0, 36.0, if touch { "LANJUT" } else { "LANJUT [E]" }, C_GOLD, true, true)
    }

    pub fn draw_pause(&self, touch: bool) -> (Rect, Rect, Rect) {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        self.panel(0.0, 0.0, w, h, 0.62);
        self.tracked("JEDA", cx, h * 0.24, 40.0, C_FG, true, 10.0, 1);
        self.text("Dunia menunggu. Simpanan awan menyimpan posisi, tas, dan cerita.", cx, h * 0.33, 14.0, C_DIM, false, 1);
        let bw = 360.0;
        let resume = self.button(cx - bw * 0.5, h * 0.40, bw, 50.0, "LANJUTKAN", C_GOLD, true, true);
        let save = self.button(cx - bw * 0.5, h * 0.40 + 62.0, bw, 44.0, "SIMPAN KE AWAN", C_CYAN, false, true);
        let menu = self.button(cx - bw * 0.5, h * 0.40 + 118.0, bw, 44.0, if touch { "SIMPAN & KE MENU" } else { "SIMPAN & KE MENU [ESC]" }, C_ROSE, false, true);
        (resume, save, menu)
    }

    pub fn draw_dead(&self, hint: &str) -> Rect {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        draw_rectangle(0.0, 0.0, w * self.s, h * self.s, Color::new(0.10, 0.01, 0.02, 0.72));
        self.tracked("KAU TUMBANG", cx, h * 0.28, 44.0, C_ROSE, true, 9.0, 1);
        self.text(hint, cx, h * 0.40, 19.0, C_FG, true, 1);
        self.text("Tidak ada yang hilang. Fajar masih menunggumu.", cx, h * 0.46, 15.0, C_DIM, false, 1);
        self.button(cx - 170.0, h * 0.56, 340.0, 52.0, "BANGKIT DI TITIK PULIH", C_GOLD, true, true)
    }

    /// Epilog akhir. `st` = detik sejak teks mulai. Mengembalikan (terus jelajah, ke menu) bila tombol tampil.
    pub fn draw_ending(&self, st: f32, title: &str, lines: &[&'static str], free_line: &str, touch: bool) -> Option<(Rect, Rect)> {
        let (w, h) = (self.uw(), self.uh());
        let cx = w * 0.5;
        self.panel(0.0, 0.0, w, h, 0.30);
        let start = 0.7;
        let gap = 2.5;
        for (i, line) in lines.iter().enumerate() {
            let at = start + i as f32 * gap;
            if st < at {
                continue;
            }
            let a = ((st - at) * 1.3).min(1.0);
            let is_last = i == lines.len() - 1;
            let size = if is_last { 26.0 } else { 21.0 };
            let wrapped = self.wrap(line, w * 0.72, size, true);
            for (k, l) in wrapped.iter().enumerate() {
                self.text(l, cx, h * 0.17 + i as f32 * 68.0 + k as f32 * (size + 4.0), size, Color::new(if is_last { 1.0 } else { 0.93 }, if is_last { 0.92 } else { 0.95 }, 1.0, a), true, 1);
            }
        }
        let last_at = start + (lines.len().saturating_sub(1)) as f32 * gap + 1.4;
        if st < last_at {
            return None;
        }
        let a = ((st - last_at) * 1.2).min(1.0);
        self.tracked(title, cx, h * 0.09, 15.0, Color::new(C_GOLD.r, C_GOLD.g, C_GOLD.b, a), true, 8.0, 1);
        self.text(free_line, cx, h * 0.76, 16.0, Color::new(1.0, 0.9, 0.7, a), true, 1);
        let bw = 250.0;
        let stay = self.button(cx - bw - 12.0, h * 0.84, bw, 48.0, if touch { "TERUS JELAJAH" } else { "TERUS JELAJAH [E]" }, C_GOLD, true, true);
        let menu = self.button(cx + 12.0, h * 0.84, bw, 48.0, "KE MENU", C_CYAN, false, true);
        Some((stay, menu))
    }

    /// Toast kecil di bawah tengah.
    pub fn draw_toast(&self, text: &str, alpha: f32) {
        if alpha <= 0.01 || text.is_empty() {
            return;
        }
        let (w, h) = (self.uw(), self.uh());
        let tw = self.tw(text, 17.0, true);
        let bw = tw + 44.0;
        self.panel(w * 0.5 - bw * 0.5, h - 196.0, bw, 34.0, 0.55 * alpha);
        self.border(w * 0.5 - bw * 0.5, h - 196.0, bw, 34.0, 1.2, Color::new(0.85, 0.72, 0.45, 0.7 * alpha));
        self.text(text, w * 0.5 - tw * 0.5, h - 190.0, 17.0, Color::new(1.0, 0.9, 0.72, alpha), true, 0);
    }

    /// Prompt interaksi di bawah tengah (desktop). Di sentuh, tombol PAKAI sudah ada di HUD.
    pub fn draw_prompt(&self, label: &str, touch: bool, t: f32) -> Rect {
        if touch {
            return Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        let (w, h) = (self.uw(), self.uh());
        let text = format!("[ E ]  {label}");
        let tw = self.tw(&text, 19.0, true);
        let bw = tw + 52.0;
        let cy = h - 150.0;
        self.panel(w * 0.5 - bw * 0.5, cy - 21.0, bw, 42.0, 0.58);
        let a = 0.72 + 0.28 * (t * 3.0).sin();
        draw_rectangle((w * 0.5 - bw * 0.5) * self.s, (cy - 21.0) * self.s, 2.5 * self.s, 42.0 * self.s, Color::new(C_GOLD.r, C_GOLD.g, C_GOLD.b, a));
        self.text(&text, w * 0.5 - tw * 0.5, cy - 12.0, 19.0, Color::new(1.0, 0.93, 0.82, 1.0), true, 0);
        Rect::new(0.0, 0.0, 0.0, 0.0)
    }
}
