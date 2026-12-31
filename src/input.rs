//! Input sentuh dan keyboard/mouse.
//! Sentuh: setengah kiri layar = joystick gerak (selalu terlihat), setengah kanan = geser untuk melihat.
//! Arah joystick sudah benar: dorong ke atas = maju.
//! Desktop: WASD + mouse (klik untuk mengunci kursor), E pakai, F serang, Spasi lompat, I tas, Esc jeda.

use macroquad::prelude::*;

pub const TOUCH_LOOK: f32 = 0.0046;
pub const MOUSE_LOOK: f32 = 0.0026;
pub const JOY_MAX: f32 = 64.0;

pub struct InputState {
    joy_id: Option<u64>,
    joy_origin: Vec2,
    joy_drag: Vec2,
    look_id: Option<u64>,
    look_last: Vec2,
    captured: bool,
}

pub struct Frame {
    /// Gerak: x = kanan, y = maju (positif = maju).
    pub mv: Vec2,
    pub look: Vec2,
    pub run: bool,
    pub taps: Vec<Vec2>,
    pub interact: bool,
    pub attack: bool,
    pub jump: bool,
    pub bag: bool,
    pub back: bool,
    pub joy_active: bool,
    pub joy_origin: Vec2,
    /// Posisi knob joystick di layar.
    pub joy_pos: Vec2,
    /// Tarikan joystick dalam koordinat layar (x kanan, y bawah), panjang 0..1.
    pub joy_drag: Vec2,
}

impl Default for InputState {
    fn default() -> Self {
        Self::new()
    }
}

impl InputState {
    pub fn new() -> Self {
        Self { joy_id: None, joy_origin: Vec2::ZERO, joy_drag: Vec2::ZERO, look_id: None, look_last: Vec2::ZERO, captured: false }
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
        let (sw, _sh) = (screen_width(), screen_height());
        let mut f = Frame {
            mv: Vec2::ZERO,
            look: Vec2::ZERO,
            run: false,
            taps: Vec::new(),
            interact: false,
            attack: false,
            jump: false,
            bag: false,
            back: false,
            joy_active: false,
            joy_origin: Vec2::ZERO,
            joy_pos: Vec2::ZERO,
            joy_drag: Vec2::ZERO,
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
        f.interact = is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter);
        f.attack = is_key_pressed(KeyCode::F);
        f.jump = is_key_pressed(KeyCode::Space);
        f.bag = is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Tab);
        f.back = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);

        // Sentuh.
        for t in touches() {
            match t.phase {
                TouchPhase::Started => {
                    if playing && t.position.x < sw * 0.5 && self.joy_id.is_none() {
                        self.joy_id = Some(t.id);
                        self.joy_origin = t.position;
                        self.joy_drag = Vec2::ZERO;
                    } else if playing && self.look_id.is_none() {
                        self.look_id = Some(t.id);
                        self.look_last = t.position;
                    }
                    f.taps.push(t.position);
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if self.joy_id == Some(t.id) {
                        let d = t.position - self.joy_origin;
                        let l = d.length();
                        let clamped = if l > JOY_MAX { d / l * JOY_MAX } else { d };
                        self.joy_drag = clamped / JOY_MAX;
                        // Origin ikut bergeser bila jari jauh, seperti joystick melayang.
                        if l > JOY_MAX * 1.7 {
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
                        self.joy_drag = Vec2::ZERO;
                    }
                    if self.look_id == Some(t.id) {
                        self.look_id = None;
                    }
                }
            }
        }
        if self.joy_id.is_some() {
            f.joy_active = true;
            f.joy_origin = self.joy_origin;
            f.joy_drag = self.joy_drag;
            f.joy_pos = self.joy_origin + self.joy_drag * JOY_MAX;
        }
        let drag_len = f.joy_drag.length();
        if drag_len > 0.12 {
            // Layar: y ke bawah. Maju = y negatif di layar.
            f.mv += Vec2::new(f.joy_drag.x, -f.joy_drag.y);
            if drag_len > 0.92 {
                f.run = true;
            }
        }

        // Mouse.
        let mp = Vec2::from(mouse_position());
        let locked = playing && self.captured;
        if is_mouse_button_pressed(MouseButton::Left) {
            if locked {
                f.attack = true;
            } else {
                f.taps.push(mp);
            }
        }
        if locked && !cfg!(target_os = "android") {
            let d = Vec2::from(mouse_delta_position());
            f.look.x += d.x * MOUSE_LOOK;
            f.look.y -= d.y * MOUSE_LOOK;
        }
        f
    }
}
