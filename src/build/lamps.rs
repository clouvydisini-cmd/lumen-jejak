//! Daftar lampu dunia: cahaya terpanggang dan pendar.

use super::*;

pub(super) fn make_lamps() -> Vec<Lamp> {
    let mut l = Vec::new();
    // Plaza: empat pilar.
    l.push(Lamp::new(-5.5, 3.18, -5.0, amber(), 13.0, 1.5, 2.5, 0.05, 0.0));
    l.push(Lamp::new(5.5, 3.18, -5.0, cyan(), 13.0, 1.5, 2.5, 0.05, 1.3));
    l.push(Lamp::new(-5.5, 3.18, -13.5, cyan(), 13.0, 1.4, 2.5, 0.05, 2.4));
    l.push(Lamp::new(5.5, 3.18, -13.5, amber(), 13.0, 1.4, 2.5, 0.05, 3.1));
    l.push(Lamp::new(0.0, 3.95, -18.3, magenta(), 12.0, 1.5, 2.2, 0.10, 0.5));
    // Lorong: lampu langit-langit bergantian.
    for (i, z) in [-22.0_f32, -26.0, -30.0, -34.0, -38.0, -42.0, -46.0].iter().enumerate() {
        let c = if i % 2 == 0 { cyan() } else { magenta() };
        l.push(Lamp::new(0.0, 3.40, *z, c, 10.5, 1.7, 1.5, 0.04, i as f32 * 0.9));
    }
    // Taman.
    l.push(Lamp::new(0.0, 0.35, -62.0, cyan(), 15.0, 1.9, 3.4, 0.12, 0.0));
    for (i, p) in crate::world::garden_pillars().iter().enumerate() {
        l.push(Lamp::new(p.x, 3.52, p.y, if i % 2 == 0 { amber() } else { amber() }, 12.0, 1.35, 2.2, 0.06, i as f32 * 1.1));
    }
    l.push(Lamp::new(0.0, 3.6, -62.0, violet(), 12.0, 1.2, 2.8, 0.15, 1.7));
    l.push(Lamp::new(0.0, 3.95, -46.5, magenta(), 11.0, 1.4, 2.0, 0.10, 0.2));
    l.push(Lamp::new(0.0, 3.95, -76.4, violet(), 12.0, 1.4, 2.2, 0.10, 0.8));
    // Menara.
    l.push(Lamp::new(0.0, 3.0, -88.0, ice(), 24.0, 2.2, 4.0, 0.18, 0.0));
    l.push(Lamp::new(0.0, 6.2, -88.0, magenta(), 16.0, 1.4, 2.6, 0.22, 2.0));
    l
}


