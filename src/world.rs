//! Dunia terbuka ber-seed: tinggi tanah, bioma, suasana dunia, properti per chunk,
//! dan lokasi situs cerita (altar, serpihan, Menara Fajar).

use crate::noise::{fbm, hash_f, hash_u32, seed_from_text, smoothstep};
use macroquad::prelude::{vec2, Color, Vec2};
use std::f32::consts::TAU;

pub const CHUNK: f32 = 18.0;
pub const CELLS: i32 = 6;
pub const CELL: f32 = 3.0;
/// Radius chunk yang dimuat di sekitar pemain (9x9 chunk = 162 m).
pub const VIEW: i32 = 4;
pub const SEA: f32 = 0.0;
pub const EYE: f32 = 1.68;
pub const PLAYER_R: f32 = 0.42;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Dusk,
    Mist,
    Starry,
    Bloom,
}

impl Mood {
    pub fn from_seed(seed: u32) -> Self {
        match seed % 4 {
            0 => Mood::Dusk,
            1 => Mood::Mist,
            2 => Mood::Starry,
            _ => Mood::Bloom,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mood::Dusk => "FAJAR TERBENAM",
            Mood::Mist => "KABUT BIRU",
            Mood::Starry => "MALAM BINTANG",
            Mood::Bloom => "TANAH EMBUN",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            Mood::Dusk => "Langit jingga abadi, bukit bergelombang, rimba musim gugur.",
            Mood::Mist => "Danau dan kabut teal, hutan pinus yang sunyi.",
            Mood::Starry => "Malam berbintang tanpa bulan, pegunungan tinggi menjulang.",
            Mood::Bloom => "Padang hijau bersemi, rimbun pohon, sungai jernih.",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub day_top: Color,
    pub day_bot: Color,
    pub dusk_top: Color,
    pub dusk_bot: Color,
    pub night_top: Color,
    pub night_bot: Color,
    pub fog: Color,
    pub water: Color,
    pub sun: Color,
    pub moon: Color,
    pub grass_a: Color,
    pub grass_b: Color,
    pub leaf_a: Color,
    pub leaf_b: Color,
    pub rock: Color,
    pub sand: Color,
    pub crystal_lo: Color,
    pub crystal_hi: Color,
    pub amb_day: [f32; 3],
    pub amb_night: [f32; 3],
}

const fn c(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

pub fn palette(mood: Mood) -> Palette {
    match mood {
        Mood::Dusk => Palette {
            day_top: c(0.30, 0.42, 0.62), day_bot: c(0.92, 0.72, 0.56),
            dusk_top: c(0.24, 0.20, 0.44), dusk_bot: c(0.98, 0.52, 0.38),
            night_top: c(0.04, 0.05, 0.14), night_bot: c(0.15, 0.12, 0.28),
            fog: c(0.62, 0.50, 0.52), water: c(0.16, 0.30, 0.42),
            sun: c(1.00, 0.84, 0.62), moon: c(0.62, 0.72, 1.00),
            grass_a: c(0.36, 0.44, 0.24), grass_b: c(0.48, 0.48, 0.24),
            leaf_a: c(0.42, 0.36, 0.20), leaf_b: c(0.62, 0.42, 0.20),
            rock: c(0.40, 0.38, 0.40), sand: c(0.66, 0.58, 0.46),
            crystal_lo: c(0.86, 0.40, 0.20), crystal_hi: c(1.00, 0.86, 0.60),
            amb_day: [0.52, 0.50, 0.52], amb_night: [0.15, 0.16, 0.30],
        },
        Mood::Mist => Palette {
            day_top: c(0.26, 0.40, 0.50), day_bot: c(0.66, 0.78, 0.78),
            dusk_top: c(0.14, 0.22, 0.36), dusk_bot: c(0.52, 0.56, 0.62),
            night_top: c(0.03, 0.06, 0.12), night_bot: c(0.10, 0.18, 0.24),
            fog: c(0.52, 0.64, 0.66), water: c(0.12, 0.36, 0.42),
            sun: c(0.84, 0.95, 0.92), moon: c(0.60, 0.85, 0.95),
            grass_a: c(0.26, 0.42, 0.34), grass_b: c(0.34, 0.48, 0.36),
            leaf_a: c(0.20, 0.38, 0.32), leaf_b: c(0.28, 0.44, 0.34),
            rock: c(0.36, 0.42, 0.44), sand: c(0.56, 0.60, 0.54),
            crystal_lo: c(0.20, 0.72, 0.80), crystal_hi: c(0.75, 1.00, 1.00),
            amb_day: [0.48, 0.55, 0.58], amb_night: [0.12, 0.20, 0.28],
        },
        Mood::Starry => Palette {
            day_top: c(0.16, 0.24, 0.48), day_bot: c(0.56, 0.62, 0.84),
            dusk_top: c(0.10, 0.10, 0.32), dusk_bot: c(0.46, 0.34, 0.62),
            night_top: c(0.02, 0.03, 0.10), night_bot: c(0.08, 0.10, 0.26),
            fog: c(0.34, 0.38, 0.58), water: c(0.10, 0.18, 0.46),
            sun: c(0.90, 0.92, 1.00), moon: c(0.78, 0.84, 1.00),
            grass_a: c(0.24, 0.34, 0.42), grass_b: c(0.32, 0.40, 0.46),
            leaf_a: c(0.20, 0.30, 0.44), leaf_b: c(0.28, 0.36, 0.48),
            rock: c(0.34, 0.36, 0.48), sand: c(0.50, 0.52, 0.62),
            crystal_lo: c(0.45, 0.45, 0.95), crystal_hi: c(0.85, 0.90, 1.00),
            amb_day: [0.44, 0.46, 0.58], amb_night: [0.13, 0.15, 0.32],
        },
        Mood::Bloom => Palette {
            day_top: c(0.22, 0.46, 0.62), day_bot: c(0.72, 0.86, 0.78),
            dusk_top: c(0.22, 0.26, 0.46), dusk_bot: c(0.86, 0.62, 0.48),
            night_top: c(0.03, 0.06, 0.12), night_bot: c(0.10, 0.18, 0.22),
            fog: c(0.56, 0.70, 0.62), water: c(0.14, 0.40, 0.44),
            sun: c(1.00, 0.95, 0.78), moon: c(0.66, 0.80, 0.95),
            grass_a: c(0.30, 0.50, 0.26), grass_b: c(0.42, 0.58, 0.28),
            leaf_a: c(0.22, 0.46, 0.22), leaf_b: c(0.34, 0.54, 0.26),
            rock: c(0.40, 0.42, 0.38), sand: c(0.68, 0.64, 0.50),
            crystal_lo: c(0.30, 0.78, 0.50), crystal_hi: c(0.80, 1.00, 0.82),
            amb_day: [0.50, 0.56, 0.52], amb_night: [0.12, 0.18, 0.24],
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Water,
    Shore,
    Meadow,
    Forest,
    Highland,
    Crystal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropKind {
    Pine,
    Oak,
    Rock,
    Bush,
    Crystal,
    Grass,
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub id: u32,
    pub pos: Vec2,
    pub kind: PropKind,
    pub scale: f32,
    pub yaw: f32,
}

/// Benda yang bisa diambil/dipukul: (item, jumlah, ketahanan, xp).
impl PropKind {
    pub fn node(self) -> Option<(crate::items::Item, u32, u8, f32)> {
        use crate::items::Item;
        match self {
            PropKind::Pine | PropKind::Oak => Some((Item::Kayu, 2, 3, 4.0)),
            PropKind::Rock => Some((Item::Batu, 2, 3, 4.0)),
            PropKind::Bush => Some((Item::Beri, 1, 2, 2.0)),
            PropKind::Crystal => Some((Item::Kristal, 1, 2, 6.0)),
            PropKind::Grass => Some((Item::Serat, 1, 1, 1.0)),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PropKind::Pine | PropKind::Oak => "TEBANG POHON",
            PropKind::Rock => "AMBIL BATU",
            PropKind::Bush => "PETIK BERI",
            PropKind::Crystal => "AMBIL KRISTAL",
            PropKind::Grass => "AMBIL SERAT",
        }
    }
}

#[derive(Clone, Debug)]
pub struct World {
    pub seed: u32,
    pub seed_text: String,
    pub mood: Mood,
    pub variant: usize,
    pub pal: Palette,
    pub shards: [Vec2; 3],
    pub spire: Vec2,
    /// Area datar: (x, z, radius, tinggi target).
    pub flats: Vec<(f32, f32, f32, f32)>,
}

impl World {
    pub fn new(seed: u32, seed_text: String) -> Self {
        let mood = Mood::from_seed(seed);
        let variant = (hash_u32(0, 0, seed ^ 0x571c) % 3) as usize;
        let mut w = World {
            seed,
            seed_text,
            mood,
            variant,
            pal: palette(mood),
            shards: [Vec2::ZERO; 3],
            spire: Vec2::ZERO,
            flats: Vec::new(),
        };
        let base = hash_f(1, 2, seed) * TAU;
        for i in 0..3 {
            let r = [46.0 + 14.0 * hash_f(i as i32, 11, seed), 76.0 + 15.0 * hash_f(i as i32, 12, seed), 104.0 + 16.0 * hash_f(i as i32, 13, seed)][i];
            let a = base + i as f32 * TAU / 3.0 + (hash_f(i as i32, 14, seed) - 0.5) * 0.7;
            w.shards[i] = w.find_land(vec2(a.cos() * r, a.sin() * r));
        }
        let sr = 148.0 + 22.0 * hash_f(5, 21, seed);
        let sa = base + 1.0 + (hash_f(6, 22, seed) - 0.5) * 0.5;
        w.spire = w.find_land(vec2(sa.cos() * sr, sa.sin() * sr));
        w.flats.push((0.0, 0.0, 9.5, 1.9));
        for s in w.shards {
            w.flats.push((s.x, s.y, 5.0, w.raw_height(s.x, s.y).max(1.4)));
        }
        w.flats.push((w.spire.x, w.spire.y, 11.0, w.raw_height(w.spire.x, w.spire.y).max(1.6)));
        w
    }

    pub fn from_text(text: &str) -> Self {
        Self::new(seed_from_text(text), text.trim().to_owned())
    }

    /// Tinggi tanah murni dari derau, sebelum diratakan untuk situs.
    pub fn raw_height(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let base = fbm(x * 0.012, z * 0.012, s, 4) * 8.5 + fbm(x * 0.045, z * 0.045, s ^ 0x51ed, 2) * 1.6;
        let m = fbm(x * 0.006 + 31.0, z * 0.006 - 17.0, s ^ 0x9e37, 3) * 0.5 + 0.5;
        let ridge = (1.0 - fbm(x * 0.02, z * 0.02, s ^ 0x77aa, 3).abs()).powi(2);
        let (off, mount_amt) = match self.mood {
            Mood::Dusk => (1.4, 8.0),
            Mood::Mist => (0.2, 5.0),
            Mood::Starry => (1.2, 14.0),
            Mood::Bloom => (1.8, 6.0),
        };
        let mount = smoothstep(0.52, 0.86, m) * ridge * mount_amt;
        off + base + mount
    }

    /// Tinggi tanah final, termasuk area datar situs.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let mut h = self.raw_height(x, z);
        for &(fx, fz, r, t) in &self.flats {
            let d = ((x - fx).powi(2) + (z - fz).powi(2)).sqrt();
            if d < r {
                let k = smoothstep(r, r * 0.55, d);
                h += (t - h) * k;
            }
        }
        h
    }

    pub fn height_at(&self, p: Vec2) -> f32 {
        self.height(p.x, p.y)
    }

    pub fn biome(&self, x: f32, z: f32) -> Biome {
        let h = self.raw_height(x, z);
        if h < SEA + 0.05 {
            return Biome::Water;
        }
        if h < 0.9 {
            return Biome::Shore;
        }
        if h > 9.5 {
            return Biome::Highland;
        }
        let c = fbm(x * 0.03 + 90.0, z * 0.03 - 40.0, self.seed ^ 0xc0f, 2);
        if c > 0.30 {
            return Biome::Crystal;
        }
        let f = fbm(x * 0.022 - 50.0, z * 0.022 + 70.0, self.seed ^ 0xf07, 2);
        let th = if self.mood == Mood::Bloom { 0.02 } else { 0.12 };
        if f > th {
            Biome::Forest
        } else {
            Biome::Meadow
        }
    }

    /// Cari daratan di dekat titik yang diminta.
    fn find_land(&self, want: Vec2) -> Vec2 {
        let r0 = want.length();
        let a0 = want.y.atan2(want.x);
        for k in 0..40 {
            let r = r0 + (k / 2) as f32 * 4.0;
            let a = a0 + if k % 2 == 0 { 0.0 } else { ((k + 1) / 2 % 2 * 2 - 1) as f32 * (k as f32 * 0.07) };
            let p = vec2(a.cos() * r, a.sin() * r);
            let h = self.raw_height(p.x, p.y);
            if h > 1.0 && self.biome(p.x, p.y) != Biome::Water {
                return p;
            }
        }
        want
    }

    fn is_clear(&self, p: Vec2) -> bool {
        let d0 = p.length();
        if d0 < 8.0 {
            return false;
        }
        for s in self.shards {
            if (p - s).length() < 4.6 {
                return false;
            }
        }
        if (p - self.spire).length() < 11.5 {
            return false;
        }
        true
    }

    pub fn shard_name(&self, i: usize) -> &'static str {
        crate::story::story(self.variant).shard_names[i]
    }

    /// Properti dalam satu chunk. Deterministik dari seed.
    pub fn props(&self, cx: i32, cz: i32) -> Vec<Prop> {
        let mut out = Vec::new();
        for iz in 0..CELLS {
            for ix in 0..CELLS {
                let base = hash_u32(ix + cx * 17, iz + cz * 19, self.seed ^ 0x1234);
                let r0 = (base & 0xffff) as f32 / 65536.0;
                let r1 = ((base >> 16) & 0xff) as f32 / 256.0;
                let r2 = ((base >> 24) & 0xff) as f32 / 256.0;
                let x = cx as f32 * CHUNK + (ix as f32 + r1) * CELL;
                let z = cz as f32 * CHUNK + (iz as f32 + r2) * CELL;
                let p = vec2(x, z);
                if !self.is_clear(p) {
                    continue;
                }
                let b = self.biome(x, z);
                if b == Biome::Water {
                    continue;
                }
                let h = self.height(x, z);
                if h < SEA + 0.22 {
                    continue;
                }
                let kind = match b {
                    Biome::Meadow => match r0 {
                        v if v < 0.05 => Some(PropKind::Oak),
                        v if v < 0.15 => Some(PropKind::Bush),
                        v if v < 0.58 => Some(PropKind::Grass),
                        _ => None,
                    },
                    Biome::Forest => match r0 {
                        v if v < 0.30 => Some(PropKind::Oak),
                        v if v < 0.38 => Some(PropKind::Pine),
                        v if v < 0.50 => Some(PropKind::Bush),
                        v if v < 0.80 => Some(PropKind::Grass),
                        _ => None,
                    },
                    Biome::Highland => match r0 {
                        v if v < 0.16 => Some(PropKind::Pine),
                        v if v < 0.28 => Some(PropKind::Rock),
                        v if v < 0.40 => Some(PropKind::Grass),
                        _ => None,
                    },
                    Biome::Crystal => match r0 {
                        v if v < 0.10 => Some(PropKind::Crystal),
                        v if v < 0.18 => Some(PropKind::Rock),
                        v if v < 0.36 => Some(PropKind::Grass),
                        v if v < 0.42 => Some(PropKind::Bush),
                        _ => None,
                    },
                    Biome::Shore => match r0 {
                        v if v < 0.10 => Some(PropKind::Grass),
                        v if v < 0.14 => Some(PropKind::Rock),
                        _ => None,
                    },
                    _ => None,
                };
                let Some(kind) = kind else { continue };
                let scale = 0.8 + r1 * 0.55;
                let yaw = r2 * TAU;
                let id = hash_u32(ix + cx * 17, iz + cz * 19, self.seed ^ 0x7777);
                out.push(Prop { id, pos: p, kind, scale, yaw });
            }
        }
        out
    }

    pub fn chunk_of(p: Vec2) -> (i32, i32) {
        ((p.x / CHUNK).floor() as i32, (p.y / CHUNK).floor() as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_make_different_worlds() {
        let worlds: Vec<World> = (1..=12).map(|s| World::new(s, s.to_string())).collect();
        let moods: std::collections::HashSet<u8> = worlds.iter().map(|w| w.mood as u8).collect();
        assert_eq!(moods.len(), 4, "keempat suasana muncul dari seed");
        let variants: std::collections::HashSet<usize> = worlds.iter().map(|w| w.variant).collect();
        assert!(variants.len() >= 2);
        // Tinggi tanah berbeda antar seed.
        let h1: Vec<f32> = (0..8).map(|i| worlds[0].raw_height(i as f32 * 37.0, i as f32 * -21.0)).collect();
        let h2: Vec<f32> = (0..8).map(|i| worlds[1].raw_height(i as f32 * 37.0, i as f32 * -21.0)).collect();
        assert!(h1.iter().zip(&h2).any(|(a, b)| (a - b).abs() > 0.5));
    }

    #[test]
    fn sites_are_on_land_and_separated() {
        for seed in 1..=25u32 {
            let w = World::new(seed, seed.to_string());
            assert!((w.height(0.0, 0.0) - 1.9).abs() < 0.01, "spawn datar");
            let mut pts = vec![Vec2::ZERO, w.spire];
            for s in w.shards {
                assert!(w.raw_height(s.x, s.y) > 0.5, "serpihan di darat (seed {seed})");
                pts.push(s);
            }
            for i in 0..pts.len() {
                for j in i + 1..pts.len() {
                    assert!((pts[i] - pts[j]).length() > 20.0, "situs berjauhan");
                }
            }
            assert!(w.shards[0].length() > 30.0);
            assert!(w.spire.length() > 100.0);
        }
    }

    #[test]
    fn props_stay_in_chunk_and_clear_of_sites() {
        let w = World::new(1234, "1234".into());
        for cx in -2..=2 {
            for cz in -2..=2 {
                let props = w.props(cx, cz);
                for p in &props {
                    assert!(p.pos.x >= cx as f32 * CHUNK && p.pos.x <= (cx + 1) as f32 * CHUNK);
                    assert!(p.pos.y >= cz as f32 * CHUNK && p.pos.y <= (cz + 1) as f32 * CHUNK);
                    assert!(p.pos.length() >= 8.0);
                    assert!(w.height_at(p.pos) >= SEA + 0.2);
                }
                let again = w.props(cx, cz);
                assert_eq!(props.len(), again.len());
            }
        }
    }
}
