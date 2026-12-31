//! Pemain orang pertama: gerak mengikuti tanah, lompat, lihat, ayunan kepala.

use crate::world::{World, EYE, PLAYER_R, SEA};
use macroquad::prelude::*;

pub struct Player {
    pub pos: Vec2,
    pub y: f32,
    pub vy: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub bob: f32,
    pub bob_amp: f32,
    pub on_ground: bool,
}

impl Player {
    pub fn new(pos: Vec2, y: f32) -> Self {
        Self { pos, y, vy: 0.0, yaw: 0.0, pitch: 0.0, bob: 0.0, bob_amp: 0.0, on_ground: true }
    }

    pub fn eye(&self) -> Vec3 {
        vec3(self.pos.x, self.y + EYE + self.bob.sin() * 0.045 * self.bob_amp, self.pos.y)
    }

    pub fn forward(&self) -> Vec2 {
        Vec2::new(self.yaw.sin(), -self.yaw.cos())
    }

    /// `mv.x` = geser kanan, `mv.y` = maju. `look` dalam radian. Mengembalikan kecepatan (m/detik).
    pub fn update(&mut self, dt: f32, mv: Vec2, look: Vec2, run: bool, jump: bool, world: &World) -> f32 {
        self.yaw += look.x;
        self.pitch = (self.pitch + look.y).clamp(-1.2, 1.2);

        let speed = if run { 6.4 } else { 3.9 };
        let len = mv.length();
        let m = if len > 1.0 { mv / len } else { mv };
        let fx = self.yaw.sin();
        let fz = -self.yaw.cos();
        let rx = self.yaw.cos();
        let rz = self.yaw.sin();
        let delta = Vec2::new(fx * m.y + rx * m.x, fz * m.y + rz * m.x) * speed * dt;

        // Gerak sumbu per sumbu supaya bisa meluncur di tepi air dalam.
        let mut next = self.pos;
        let try_x = Vec2::new(next.x + delta.x, next.y);
        if !(world.height(try_x.x, try_x.y) < SEA - 0.85 && world.height(next.x, next.y) > SEA - 0.35) {
            next = try_x;
        }
        let try_z = Vec2::new(next.x, next.y + delta.y);
        if !(world.height(try_z.x, try_z.y) < SEA - 0.85 && world.height(next.x, next.y) > SEA - 0.35) {
            next = try_z;
        }
        self.pos = next;

        // Tinggi tanah: ikuti saat menanjak, jatuh saat tanah menurun.
        let g = world.height(self.pos.x, self.pos.y);
        if self.on_ground {
            if g < self.y - 0.4 {
                self.on_ground = false;
            } else {
                self.y = g;
                self.vy = 0.0;
            }
        }
        if jump && self.on_ground {
            self.vy = 5.2;
            self.on_ground = false;
        }
        if !self.on_ground {
            self.vy -= 14.0 * dt;
            self.y += self.vy * dt;
            if self.y <= g {
                self.y = g;
                self.vy = 0.0;
                self.on_ground = true;
            }
        }

        let moving = len.min(1.0);
        let target = moving * if run { 1.5 } else { 1.0 };
        self.bob_amp += (target - self.bob_amp) * (dt * 8.0).min(1.0);
        self.bob += dt * (if run { 11.5 } else { 8.5 }) * moving.max(0.2);
        moving * speed
    }
}
