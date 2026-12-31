//! Pendar lampu, kilau percikan, dan kilau pengambilan.

use super::*;

pub(super) fn draw_glows(c: &DrawCtx) {
    let eye2 = Vec2::new(c.view.pos.x, c.view.pos.z);
    for lamp in &c.scene.lamps {
        let Some((sx, sy, depth)) = c.view.project(lamp.pos, c.w, c.h) else { continue };
        if depth > 72.0 {
            continue;
        }
        let margin = c.h * 0.5;
        if sx < -margin || sx > c.w + margin || sy < -margin || sy > c.h + margin {
            continue;
        }
        if world::blocked(eye2, Vec2::new(lamp.pos.x, lamp.pos.z), c.solids) {
            continue;
        }
        let flick = 1.0 + lamp.pulse * ((c.t * 2.1 + lamp.phase).sin() + 0.5 * (c.t * 7.3 + lamp.phase * 2.0).sin());
        let fade = (1.0 - depth / 72.0).clamp(0.0, 1.0).sqrt();
        let r = lamp.glow * (c.h * 0.5) / (c.view.tan_half * depth);
        let strength = ((0.74 * flick).clamp(0.25, 1.0) * fade + 0.2 * c.beacon_t).clamp(0.0, 1.0);
        fx::draw_glow(sx, sy, r, lamp.glow_color(), strength);
    }

    // Percikan: pendar + kilau bintang.
    let thin = (c.h / 720.0).max(0.6);
    for i in 0..4 {
        if c.progress.taken[i] {
            continue;
        }
        let p = vec3(world::shard_pos(i).x, shard_y(i, c.t), world::shard_pos(i).z);
        let Some((sx, sy, depth)) = c.view.project(p, c.w, c.h) else { continue };
        if depth > 58.0 {
            continue;
        }
        let (lo, hi) = shard_colors(i);
        let _ = lo;
        let pulse = 0.85 + 0.15 * (c.t * 2.6 + i as f32).sin();
        let r = 1.15 * (c.h * 0.5) / (c.view.tan_half * depth);
        let col = Color::new(hi.r.min(1.0), hi.g.min(1.0), hi.b.min(1.0), 1.0);
        fx::draw_glow(sx, sy, r, col, pulse);
        let len = r * 1.45;
        let lc = Color::new(1.0, 1.0, 1.0, 0.34 * pulse);
        draw_line(sx - len, sy, sx + len, sy, 1.5 * thin, lc);
        draw_line(sx, sy - len * 1.3, sx, sy + len * 1.3, 1.5 * thin, lc);
    }

    // Kilau saat percikan baru diambil.
    for i in 0..4 {
        let age = c.taken_age[i];
        if !(0.0..1.3).contains(&age) {
            continue;
        }
        let p = world::shard_pos(i);
        let Some((sx, sy, _)) = c.view.project(p, c.w, c.h) else { continue };
        let k = age / 1.3;
        let (_, hi) = shard_colors(i);
        let col = Color::new(hi.r.min(1.0), hi.g.min(1.0), hi.b.min(1.0), (1.0 - k) * (1.0 - k));
        fx::draw_ring_flash(sx, sy, c.h * (0.08 + 0.42 * k), col);
    }
}
