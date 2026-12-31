//! Dinding dan properti padat yang tidak bergerak.

use super::*;

/// Dinding dan properti padat yang tidak pernah berubah.
pub fn static_solids() -> Vec<Aabb2> {
    let mut s = Vec::new();
    // Gerbang (plaza).
    s.push(Aabb2::new(-10.0, 1.0, 10.0, 2.0));
    s.push(Aabb2::new(-10.0, -20.0, -9.0, 2.0));
    s.push(Aabb2::new(9.0, -20.0, 10.0, 2.0));
    s.push(Aabb2::new(-9.5, -20.0, -2.4, -19.0));
    s.push(Aabb2::new(2.4, -20.0, 9.5, -19.0));
    // Lorong.
    s.push(Aabb2::new(-4.5, -48.0, -3.5, -19.0));
    s.push(Aabb2::new(3.5, -48.0, 4.5, -19.0));
    // Taman.
    s.push(Aabb2::new(-16.0, -78.0, -15.0, -47.0));
    s.push(Aabb2::new(15.0, -78.0, 16.0, -47.0));
    s.push(Aabb2::new(-16.0, -48.0, -2.4, -47.0));
    s.push(Aabb2::new(2.4, -48.0, 16.0, -47.0));
    s.push(Aabb2::new(-16.0, -78.0, -2.4, -77.0));
    s.push(Aabb2::new(2.4, -78.0, 16.0, -77.0));
    // Menara.
    s.push(Aabb2::new(-8.0, -94.0, -7.0, -78.0));
    s.push(Aabb2::new(7.0, -94.0, 8.0, -78.0));
    s.push(Aabb2::new(-8.0, -94.0, 8.0, -93.0));
    // Pilar plaza.
    for &(x, z) in &[(-5.5_f32, -5.0_f32), (5.5, -5.0), (-5.5, -13.5), (5.5, -13.5)] {
        s.push(Aabb2::new(x - 0.42, z - 0.42, x + 0.42, z + 0.42));
    }
    // Rusuk lorong.
    for &z in &[-23.0_f32, -27.0, -35.0, -39.0, -43.0] {
        s.push(Aabb2::new(-3.5, z - 0.32, -3.0, z + 0.32));
        s.push(Aabb2::new(3.0, z - 0.32, 3.5, z + 0.32));
    }
    // Pilar taman.
    for p in garden_pillars() {
        s.push(Aabb2::new(p.x - 0.46, p.y - 0.46, p.x + 0.46, p.y + 0.46));
    }
    // Kaki menara.
    s.push(Aabb2::new(-1.5, -89.5, 1.5, -86.5));
    s
}

/// Semua benda padat untuk kondisi kemajuan saat ini.
pub fn solids_for(progress: &Progress) -> Vec<Aabb2> {
    let mut s = static_solids();
    for i in 0..3 {
        if !progress.open[i] {
            s.push(gate_box(i));
        }
    }
    s
}
