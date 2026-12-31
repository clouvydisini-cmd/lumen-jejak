//! Cerita inti Lumen: Benih Fajar. Tiga varian rasa, alur sama:
//! bangun di altar -> kumpulkan 3 serpihan -> nyalakan Menara Fajar.
//! Semua opsional; pemain bebas menjelajah, berburu, atau membangun.

pub struct Story {
    pub intro: [&'static str; 4],
    pub shard_names: [&'static str; 3],
    pub shard_lines: [[&'static str; 2]; 3],
    pub spire_locked: &'static str,
    pub ending: [&'static str; 4],
    pub free_line: &'static str,
}

const VARIANTS: [Story; 3] = [
    Story {
        intro: [
            "Kau terbangun di altar tua. Langit gelap, fajar belum terbit sejak lama.",
            "Suara pelan memanggil dari cahaya di dadamu: \"Penjaga... aku Lumen.\"",
            "\"Benih Fajar pecah. Tiga serpihannya jatuh di tanah ini.\"",
            "\"Kumpulkan mereka, lalu nyalakan Menara Fajar. Atau jelajahi saja dulu. Aku menunggu.\"",
        ],
        shard_names: ["EMBUN", "BARA", "KILAT"],
        shard_lines: [
            ["Serpihan Embun berdenyut di tanganmu. Kabut tipis terangkat dari lembah.", "Lumen berkata: \"Dua lagi, Penjaga.\""],
            ["Serpihan Bara hangat seperti bara pagi. Rerumputan berdesir ikut bernyanyi.", "Lumen berkata: \"Satu lagi. Menara sudah dekat.\""],
            ["Serpihan Kilat bergetar, dan langit seakan menahan napas.", "Lumen berkata: \"Bawalah ketiganya ke Menara Fajar.\""],
        ],
        spire_locked: "Menara Fajar menanti tiga serpihan.",
        ending: [
            "Tiga serpihan menyatu di puncak menara.",
            "Cahaya merambat ke seluruh lembah, sungai, dan puncak gunung.",
            "Fajar pertama setelah empat puluh malam akhirnya terbit.",
            "Lumen berbisik: \"Terima kasih, Penjaga. Dunia ini sekarang milikmu.\"",
        ],
        free_line: "Fajar telah kembali. Duniamu bebas dijelajahi.",
    },
    Story {
        intro: [
            "Kabut tebal menyibak saat kau membuka mata. Altar batu masih hangat.",
            "\"Anak kabut...\" suara itu lembut. \"Aku Lumen, sisa cahaya terakhir.\"",
            "Benih Fajar terbelah tiga. Serpihannya tersebar di lembah ini.",
            "Temukan ketiganya dan nyalakan Menara Fajar. Selebihnya, terserah padamu.",
        ],
        shard_names: ["GETAR", "NYALA", "GEMA"],
        shard_lines: [
            ["Serpihan Getar berdesir di telapak tanganmu. Kabut menipis sedikit.", "Lumen berkata: \"Dua serpihan lagi.\""],
            ["Serpihan Nyala menerangi wajahmu yang basah embun.", "Lumen berkata: \"Satu lagi, lalu menara menanti.\""],
            ["Serpihan Gema memantulkan bunyi hutan seolah memanggilmu pulang.", "Lumen berkata: \"Bawa semuanya ke Menara Fajar.\""],
        ],
        spire_locked: "Menara Fajar menanti tiga serpihan.",
        ending: [
            "Tiga serpihan masuk ke jantung menara.",
            "Kabut bergulung pergi, memperlihatkan dunia yang lama tersembunyi.",
            "Fajar menembusnya dengan sinar keemasan.",
            "\"Kau membebaskan lembah ini,\" kata Lumen. \"Pergilah sejauh yang kau mau.\"",
        ],
        free_line: "Fajar telah kembali. Duniamu bebas dijelajahi.",
    },
    Story {
        intro: [
            "Bintang-bintang redup di atas altar tempat kau terbaring.",
            "\"Pengembara terakhir,\" panggil suara dari cahaya kecil di tanganmu. \"Aku Lumen.\"",
            "Benih Fajar pecah dan serpihannya jatuh ke tiga penjuru tanah ini.",
            "Kumpulkan tiga serpihan, nyalakan Menara Fajar. Atau cari jalurmu sendiri.",
        ],
        shard_names: ["TUNAS", "PIJAR", "LENTERA"],
        shard_lines: [
            ["Serpihan Tunas tumbuh hangat di genggamanmu. Bintang di utara menyala terang.", "Lumen berkata: \"Dua lagi, pengembara.\""],
            ["Serpihan Pijar berpendar seperti kunang-kunang yang tertidur.", "Lumen berkata: \"Satu lagi. Menara tidak jauh.\""],
            ["Serpihan Lentera menyala mantap, menerangi jalan pulang.", "Lumen berkata: \"Bawalah ke Menara Fajar.\""],
        ],
        spire_locked: "Menara Fajar menanti tiga serpihan.",
        ending: [
            "Tiga serpihan menyala di puncak menara, satu per satu.",
            "Langit malam terbelah oleh garis cahaya pertama.",
            "Bintang-bintang meredup, memberi ruang bagi matahari.",
            "\"Malam ini berakhir,\" kata Lumen. \"Jelajahi dunia yang kau bangunkan.\"",
        ],
        free_line: "Fajar telah kembali. Duniamu bebas dijelajahi.",
    },
];

pub fn story(variant: usize) -> &'static Story {
    &VARIANTS[variant % VARIANTS.len()]
}

/// Teks tujuan yang tampil di HUD.
pub fn objective(shards: usize, finished: bool) -> String {
    if finished {
        return "Fajar telah kembali - jelajahi duniamu dengan bebas.".to_owned();
    }
    match shards {
        0 => "Cari 3 Serpihan Fajar. Ikuti tanda di kompas.".to_owned(),
        1 => "1 dari 3 serpihan ditemukan. Cari dua lagi.".to_owned(),
        2 => "2 dari 3 serpihan ditemukan. Satu lagi.".to_owned(),
        _ => "Bawa tiga serpihan ke Menara Fajar.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_variants_have_full_arc() {
        for v in 0..3 {
            let s = story(v);
            assert_eq!(s.intro.len(), 4);
            assert_eq!(s.ending.len(), 4);
            assert_eq!(s.shard_names.len(), 3);
            assert!(!objective(0, false).is_empty());
            assert!(objective(4, true).contains("bebas"));
        }
    }
}
