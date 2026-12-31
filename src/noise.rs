//! Derau nilai (value noise) deterministik dari seed. Tanpa dependensi.

/// Hash integer 2D + seed menjadi u32 acak.
pub fn hash_u32(x: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed.wrapping_add(0x9e37_79b9);
    h ^= (x as u32).wrapping_mul(0x85eb_ca6b);
    h = h.rotate_left(13).wrapping_mul(0xc2b2_ae35);
    h ^= (z as u32).wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// Hash menjadi angka 0..1.
pub fn hash_f(x: i32, z: i32, seed: u32) -> f32 {
    (hash_u32(x, z, seed) >> 8) as f32 / 16_777_216.0
}

fn lat(ix: i32, iz: i32, seed: u32) -> f32 {
    hash_f(ix, iz, seed) * 2.0 - 1.0
}

/// Derau nilai halus, hasil di kisaran -1..1.
pub fn value(x: f32, z: f32, seed: u32) -> f32 {
    let fx = x.floor();
    let fz = z.floor();
    let (ix, iz) = (fx as i32, fz as i32);
    let tx = x - fx;
    let tz = z - fz;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sz = tz * tz * (3.0 - 2.0 * tz);
    let a = lat(ix, iz, seed);
    let b = lat(ix + 1, iz, seed);
    let c = lat(ix, iz + 1, seed);
    let d = lat(ix + 1, iz + 1, seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sz
}

/// Beberapa lapis derau (fbm), hasil kira-kira -1..1.
pub fn fbm(x: f32, z: f32, seed: u32, octaves: u32) -> f32 {
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        sum += value(x * freq, z * freq, seed.wrapping_add(i * 1013)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Ramp halus dari `a` ke `b` (boleh `a > b` untuk arah sebaliknya).
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Teks seed menjadi angka. Angka murni dipakai apa adanya.
pub fn seed_from_text(s: &str) -> u32 {
    let t = s.trim();
    if let Ok(n) = t.parse::<u32>() {
        return n;
    }
    let mut h: u32 = 0x811c_9dc5;
    for b in t.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Seed acak dari jam sistem.
pub fn random_seed() -> u32 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut h = hash_u32(nanos as i32, (nanos >> 32) as i32, 0x5eed);
    h ^= hash_u32(0, 0, h);
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        assert_eq!(hash_u32(3, -9, 7), hash_u32(3, -9, 7));
        assert_ne!(hash_u32(3, -9, 7), hash_u32(3, -9, 8));
        for i in -20..20 {
            let v = fbm(i as f32 * 0.13, i as f32 * -0.07, 42, 4);
            assert!((-1.0..=1.0).contains(&v), "fbm {v}");
        }
        assert_eq!(seed_from_text("12345"), 12345);
        assert_eq!(seed_from_text("fajar"), seed_from_text("fajar"));
        assert_ne!(seed_from_text("fajar"), seed_from_text("senja"));
    }
}
