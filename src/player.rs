//! Pemain orang pertama: gerak, lihat, ayunan kepala, dan tabrakan.

use crate::world::{self, Aabb2};
use macroquad::prelude::*;

pub struct Player {
    pub pos: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub bob: f32,
    pub bob_amp: f32,
}

impl Player {
    pub fn new() -> Self {
        Self { pos: world::START_POS, yaw: 0.0, pitch: 0.0, bob: 0.0, bob_amp: 0.0 }
    }

    pub fn eye(&self) -> Vec3 {
        vec3(self.pos.x, world::EYE_HEIGHT + self.bob.sin() * 0.036 * self.bob_amp, self.pos.y)
    }

    /// `mv.x` = geser kanan, `mv.y` = maju. `look` dalam radian.
    pub fn update(&mut self, dt: f32, mv: Vec2, look: Vec2, run: bool, solids: &[Aabb2]) -> f32 {
        self.yaw += look.x;
        self.pitch = (self.pitch + look.y).clamp(-1.12, 1.12);

        let speed = if run { 4.7 } else { 3.1 };
        let len = mv.length();
        let m = if len > 1.0 { mv / len } else { mv };
        let fx = self.yaw.sin();
        let fz = -self.yaw.cos();
        let rx = self.yaw.cos();
        let rz = self.yaw.sin();
        let delta = Vec2::new(fx * m.y + rx * m.x, fz * m.y + rz * m.x) * speed * dt;
        self.pos = world::collide_move(self.pos, delta, solids, world::PLAYER_RADIUS);

        let moving = len.min(1.0);
        let target = moving * if run { 1.5 } else { 1.0 };
        self.bob_amp += (target - self.bob_amp) * (dt * 8.0).min(1.0);
        self.bob += dt * (if run { 11.5 } else { 8.5 }) * moving.max(0.2);
        moving * speed
    }
}
