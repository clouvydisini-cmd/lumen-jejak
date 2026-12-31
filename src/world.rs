//! Data dunia, tabrakan, dan aturan kemajuan cerita.

use macroquad::prelude::*;

pub const PLAYER_RADIUS: f32 = 0.34;
pub const EYE_HEIGHT: f32 = 1.62;
pub const START_POS: Vec2 = Vec2::new(0.0, -3.0);
pub const BEACON_POS: Vec2 = Vec2::new(0.0, -88.0);
pub const ZONES: [&str; 4] = ["GERBANG", "LORONG CAHAYA", "TAMAN BINTANG", "MENARA"];
pub const ZONE_EDGE: [f32; 3] = [-19.0, -47.0, -77.0];
pub const GATE_Z: [f32; 3] = [-19.0, -47.0, -77.0];
pub const GATE_HALF_W: f32 = 2.4;

/// Kotak padat pada bidang XZ (dinding, pilar, gerbang).
#[derive(Clone, Copy, Debug)]
pub struct Aabb2 {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb2 {
    pub fn new(x0: f32, z0: f32, x1: f32, z1: f32) -> Self {
        Self { min: Vec2::new(x0.min(x1), z0.min(z1)), max: Vec2::new(x0.max(x1), z0.max(z1)) }
    }

    pub fn hits_circle(&self, cx: f32, cz: f32, r: f32) -> bool {
        let nx = cx.clamp(self.min.x, self.max.x);
        let nz = cz.clamp(self.min.y, self.max.y);
        let dx = cx - nx;
        let dz = cz - nz;
        dx * dx + dz * dz < r * r
    }

    /// Uji segmen garis 2D terhadap kotak (slab test).
    pub fn hits_segment(&self, a: Vec2, b: Vec2) -> bool {
        let d = b - a;
        let mut tmin: f32 = 0.0;
        let mut tmax: f32 = 1.0;
        for axis in 0..2 {
            let (o, dir, lo, hi) = if axis == 0 {
                (a.x, d.x, self.min.x, self.max.x)
            } else {
                (a.y, d.y, self.min.y, self.max.y)
            };
            if dir.abs() < 1e-6 {
                if o < lo || o > hi {
                    return false;
                }
            } else {
                let mut t1 = (lo - o) / dir;
                let mut t2 = (hi - o) / dir;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                tmin = tmin.max(t1);
                tmax = tmax.min(t2);
                if tmin > tmax {
                    return false;
                }
            }
        }
        true
    }
}

pub fn zone_at(z: f32) -> usize {
    if z > ZONE_EDGE[0] {
        0
    } else if z > ZONE_EDGE[1] {
        1
    } else if z > ZONE_EDGE[2] {
        2
    } else {
        3
    }
}

pub fn shard_pos(i: usize) -> Vec3 {
    match i {
        0 => Vec3::new(6.4, 1.15, -9.5),
        1 => Vec3::new(-2.75, 1.15, -31.0),
        2 => Vec3::new(-10.2, 1.15, -66.0),
        _ => Vec3::new(4.9, 1.15, -90.6),
    }
}

/// Enam pilar taman di sekeliling kolam (0, -62).
pub fn garden_pillars() -> [Vec2; 6] {
    let mut out = [Vec2::ZERO; 6];
    let mut i = 0;
    while i < 6 {
        let a = (30.0 + 60.0 * i as f32).to_radians();
        out[i] = Vec2::new(a.sin() * 10.5, -62.0 + a.cos() * 10.5);
        i += 1;
    }
    out
}

pub fn gate_box(i: usize) -> Aabb2 {
    Aabb2::new(-GATE_HALF_W, GATE_Z[i] - 0.32, GATE_HALF_W, GATE_Z[i] + 0.32)
}

mod layout;
pub use layout::{solids_for, static_solids};

/// Geser pemain dengan tabrakan kotak, satu sumbu sekaligus supaya bisa meluncur di dinding.
pub fn collide_move(pos: Vec2, delta: Vec2, solids: &[Aabb2], r: f32) -> Vec2 {
    let mut p = pos;
    let nx = p.x + delta.x;
    if !solids.iter().any(|s| s.hits_circle(nx, p.y, r)) {
        p.x = nx;
    }
    let nz = p.y + delta.y;
    if !solids.iter().any(|s| s.hits_circle(p.x, nz, r)) {
        p.y = nz;
    }
    p
}

/// Apakah garis pandang dari `a` ke `b` terhalang benda padat?
/// Kotak yang memuat titik `b` (mis. lampu di atas kaki menara) tidak dihitung.
pub fn blocked(a: Vec2, b: Vec2, solids: &[Aabb2]) -> bool {
    solids.iter().any(|s| {
        let inside = b.x >= s.min.x && b.x <= s.max.x && b.y >= s.min.y && b.y <= s.max.y;
        !inside && s.hits_segment(a, b)
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    None,
    Shard(usize),
    Beacon,
    Gate(usize),
}

/// Benda terdekat yang bisa diambil atau dipakai.
pub fn focus_at(pos: Vec2, progress: &Progress) -> Focus {
    let mut best = Focus::None;
    let mut best_d = f32::MAX;
    for i in 0..4 {
        if progress.taken[i] {
            continue;
        }
        let s = shard_pos(i);
        let d = ((s.x - pos.x).powi(2) + (s.z - pos.y).powi(2)).sqrt();
        if d < 2.3 && d < best_d {
            best_d = d;
            best = Focus::Shard(i);
        }
    }
    if best == Focus::None && progress.beacon_on == false && progress.count() == 4 {
        let d = ((BEACON_POS.x - pos.x).powi(2) + (BEACON_POS.y - pos.y).powi(2)).sqrt();
        if d < 3.9 {
            best = Focus::Beacon;
        }
    }
    if best == Focus::None {
        for i in 0..3 {
            if progress.open[i] {
                continue;
            }
            let d = (GATE_Z[i] - pos.y).abs();
            if (pos.x.abs() < 3.2) && d < 2.6 && d < best_d {
                best_d = d;
                best = Focus::Gate(i);
            }
        }
    }
    best
}

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub taken: [bool; 4],
    pub open: [bool; 3],
    pub beacon_on: bool,
}

impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

impl Progress {
    pub fn new() -> Self {
        Self { taken: [false; 4], open: [false; 3], beacon_on: false }
    }

    pub fn count(&self) -> usize {
        self.taken.iter().filter(|t| **t).count()
    }

    pub fn take_shard(&mut self, i: usize) -> bool {
        if i >= 4 || self.taken[i] {
            return false;
        }
        self.taken[i] = true;
        for g in 0..3 {
            if self.count() >= g + 1 {
                self.open[g] = true;
            }
        }
        true
    }

    pub fn activate_beacon(&mut self) -> bool {
        if self.count() == 4 && !self.beacon_on {
            self.beacon_on = true;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests;
