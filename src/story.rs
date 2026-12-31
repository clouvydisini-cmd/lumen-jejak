//! Naskah cerita Lumen: Jejak Terakhir.

/// Satu baris narasi: pembicara, isi, lama tampil (detik).
#[derive(Clone, Copy)]
pub struct Line {
    pub speaker: &'static str,
    pub text: &'static str,
    pub secs: f32,
}

const fn l(speaker: &'static str, text: &'static str, secs: f32) -> Line {
    Line { speaker, text, secs }
}

/// Kenangan yang tersimpan di setiap percikan.
#[derive(Clone, Copy)]
pub struct Memory {
    pub title: &'static str,
    pub speaker: &'static str,
    pub lines: [&'static str; 3],
}

pub const MEMORIES: [Memory; 4] = [
    Memory {
        title: "LAMPU KECIL",
        speaker: "IBU",
        lines: [
            "Malam itu listrik padam lagi. Anakku menangis, katanya gelap itu menakutkan.",
            "Aku menyalakan lampu jalan di depan rumah dengan lilin terakhir yang tersisa.",
            "Cahaya kecil itu cukup. Ia tidur, dan aku tahu besok ia akan baik-baik saja.",
        ],
    },
    Memory {
        title: "PENJAGA TERAKHIR",
        speaker: "PENJAGA LAMA",
        lines: [
            "Empat puluh hari aku menjaga menara ini sendirian.",
            "Orang-orang pergi ke selatan. Aku bilang aku menyusul. Aku bohong.",
            "Selama masih ada satu orang yang butuh cahaya, penjaga tidak boleh ikut padam.",
        ],
    },
    Memory {
        title: "BINTANG KERTAS",
        speaker: "LUMEN",
        lines: [
            "Ada anak yang dulu datang ke taman ini setiap malam.",
            "Ia menggantung bintang-bintang kertas di dahan, supaya langit tidak terasa kosong.",
            "Kau tahu anak itu, kan? Ia tidak pernah berhenti percaya kau akan bangun.",
        ],
    },
    Memory {
        title: "YANG MENYALAKAN",
        speaker: "KOTA",
        lines: [
            "Cahaya bukan tentang lampu.",
            "Cahaya adalah siapa yang mau menyalakannya, bahkan saat tidak ada yang melihat.",
            "Aku menunggumu empat puluh hari, Penjaga. Sekarang nyalakan aku sekali lagi.",
        ],
    },
];

pub const INTRO: [Line; 3] = [
    l("LUMEN", "Kota Lumen padam empat puluh hari lalu. Tidak ada yang tersisa kecuali aku.", 4.0),
    l("LUMEN", "Kau Penjaga terakhir. Hanya kau yang bisa menyalakanku lagi.", 3.6),
    l("LUMEN", "Empat percikan kenangan tersebar di kota. Kumpulkan, lalu datang ke menara.", 4.2),
];

/// Baris saat pertama kali masuk ke zona 1..3 (zona 0 = Gerbang, sudah ada di intro).
pub const ZONE_LINES: [Option<Line>; 4] = [
    None,
    Some(l("LUMEN", "Lorong Cahaya. Penjaga lama berjalan di sini setiap malam, sendirian.", 3.6)),
    Some(l("LUMEN", "Taman Bintang. Dulu tempat ini paling ramai saat gelap tiba.", 3.4)),
    Some(l("LUMEN", "Menara. Aku bisa mendengar langkahmu dari sini.", 3.0)),
];

/// Baris setelah percikan ke-0..3 diambil.
pub const AFTER_PICKUP: [Line; 4] = [
    l("LUMEN", "Kenangan seorang ibu. Kau pasti masih ingat lampu kecil itu.", 3.4),
    l("LUMEN", "Penjaga lama tidak pernah pergi. Ia hanya berhenti menyalakan.", 3.4),
    l("LUMEN", "Bintang kertas itu masih ada di sini. Menunggumu bangun.", 3.4),
    l("LUMEN", "Sekarang kau tahu. Nyalakan aku, Penjaga.", 3.2),
];

pub const ENDING: [&str; 4] = [
    "Menara menyala. Satu per satu, jendela kota kembali berkedip.",
    "Suara itu tidak lagi memanggil. Ia sudah pulang.",
    "Kau menutup pintu menara. Untuk pertama kalinya, kota tidak terasa gelap.",
    "LUMEN - Jejak Terakhir",
];

/// Tujuan singkat di HUD berdasarkan jumlah percikan.
pub fn objective(count: usize, beacon_on: bool) -> &'static str {
    if beacon_on {
        return "Menara menyala";
    }
    match count {
        0 => "Cari percikan di Gerbang",
        1 => "Gerbang terbuka. Cari percikan di Lorong",
        2 => "Cari percikan di Taman Bintang",
        3 => "Cari percikan terakhir di Menara",
        _ => "Nyalakan Menara",
    }
}

/// Nama percikan untuk prompt.
pub fn shard_name(i: usize) -> &'static str {
    match i {
        0 => "PERCIKAN PERTAMA",
        1 => "PERCIKAN KEDUA",
        2 => "PERCIKAN KETIGA",
        _ => "PERCIKAN KEEMPAT",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objective_follows_progress() {
        assert!(objective(0, false).contains("Gerbang"));
        assert!(objective(1, false).contains("Lorong"));
        assert!(objective(2, false).contains("Taman"));
        assert!(objective(3, false).contains("terakhir"));
        assert!(objective(4, false).contains("Nyalakan"));
        assert_eq!(objective(4, true), "Menara menyala");
    }

    #[test]
    fn all_story_text_is_filled() {
        for k in &MEMORIES {
            assert!(!k.title.is_empty());
            for line in k.lines {
                assert!(line.len() > 10 && line.len() < 120, "baris terlalu panjang: {line}");
            }
        }
        for line in INTRO.iter().chain(AFTER_PICKUP.iter()).chain(ZONE_LINES.iter().flatten()) {
            assert!(line.secs > 1.0);
            assert!(line.text.len() < 120);
        }
        for line in ENDING {
            assert!(!line.is_empty());
        }
    }
}
