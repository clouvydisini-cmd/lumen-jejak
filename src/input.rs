//! Input sentuh dan keyboard/mouse.
//! Sentuh: setengah kiri layar = joystick gerak, setengah kanan = geser untuk melihat.
//! Desktop: WASD + mouse (klik untuk mengunci kursor), Esc untuk jeda.

use macroquad::prelude::*;

pub const TOUCH_LOOK: f32 = 0.0042;
pub const MOUSE_LOOK: f32 = 0.0026;

pub struct InputState {
    joy_id: Option<u64>,
    joy_origin: Vec2,
    joy_pos: Vec2,
    joy_vec: Vec2,
    look_id: Option<u64>,
    look_last: Vec2,
    captured: bool,
}

pub struct Frame {
    pub mv: Vec2,
    pub look: Vec2,
    pub run: bool,
    pub taps: Vec<Vec2>,
    pub interact: bool,
    pub back: bool,
    pub joy_active: bool,
    pub joy_origin: Vec2,
    pub joy_pos: Vec2,
    pub joy_vec: Vec2,
}

impl Default for InputState {
    fn default() -> Self {
        Self::new()
    }
}

impl InputState {
    pub fn new() -> Self {
        Self { joy_id: None, joy_origin: Vec2::ZERO, joy_pos: Vec2::ZERO, joy_vec: Vec2::ZERO, look_id: None, look_last: Vec2::ZERO, captured: false }
    }

    /// Kunci/lepas kursor mouse (desktop saja).
    pub fn set_capture(&mut self, on: bool) {
        if cfg!(target_os = "android") {
            return;
        }
        if self.captured != on {
            self.captured = on;
            set_cursor_grab(on);
            show_mouse(!on);
        }
    }

    pub fn collect(&mut self, playing: bool) -> Frame {
        let (sw, sh) = (screen_width(), screen_height());
        let mut f = Frame {
            mv: Vec2::ZERO,
            look: Vec2::ZERO,
            run: false,
            taps: Vec::new(),
            interact: false,
            back: false,
            joy_active: false,
            joy_origin: Vec2::ZERO,
            joy_pos: Vec2::ZERO,
            joy_vec: Vec2::ZERO,
        };

        // Keyboard.
        let mut kx = 0.0;
        let mut ky = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            kx -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            kx += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            ky += 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            ky -= 1.0;
        }
        f.mv = Vec2::new(kx, ky);
        f.run = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        f.interact = is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
        f.back = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);

        // Sentuh.
        for t in touches() {
            match t.phase {
                TouchPhase::Started => {
                    if playing && t.position.x < sw * 0.5 && self.joy_id.is_none() {
                        self.joy_id = Some(t.id);
                        self.joy_origin = t.position;
                    } else if playing && self.look_id.is_none() {
                        self.look_id = Some(t.id);
                        self.look_last = t.position;
                    }
                    f.taps.push(t.position);
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if self.joy_id == Some(t.id) {
                        let d = t.position - self.joy_origin;
                        let max = 62.0;
                        let l = d.length();
                        self.joy_pos = t.position;
                        let clamped = if l > max { d / l * max } else { d };
                        self.joy_vec = clamped / max;
                        // Origin ikut bergeser bila jari jauh, seperti joystick melayang.
                        if l > max * 1.6 {
                            self.joy_origin = t.position - clamped;
                        }
                    } else if self.look_id == Some(t.id) {
                        if playing {
                            f.look.x += (t.position.x - self.look_last.x) * TOUCH_LOOK;
                            f.look.y -= (t.position.y - self.look_last.y) * TOUCH_LOOK;
                        }
                        self.look_last = t.position;
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if self.joy_id == Some(t.id) {
                        self.joy_id = None;
                        self.joy_vec = Vec2::ZERO;
                    }
                    if self.look_id == Some(t.id) {
                        self.look_id = None;
                    }
                }
            }
        }
        if let Some(id) = self.joy_id {
            // Jaga joystick tetap terlihat walau jari diam.
            let _ = id;
            f.joy_active = true;
            f.joy_origin = self.joy_origin;
            let pos = self.joy_origin + self.joy_vec * 62.0;
            f.joy_pos = pos;
            f.joy_vec = self.joy_vec;
        }
        if self.joy_vec.length() > 0.08 {
            f.mv += self.joy_vec;
            f.run = f.run || self.joy_vec.length() > 0.92;
        }

        // Mouse.
        let mp = Vec2::from(mouse_position());
        if is_mouse_button_pressed(MouseButton::Left) {
            f.taps.push(mp);
        }
        if playing && !cfg!(target_os = "android") {
            if self.captured {
                let d = Vec2::from(mouse_delta_position()) * Vec2::new(sw, sh);
                f.look.x += d.x * MOUSE_LOOK;
                f.look.y -= d.y * MOUSE_LOOK;
            }
        }
        f
    }
}
