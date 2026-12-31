//! Alur permainan: judul, jelajah orang pertama, kenangan, jeda, dan akhir cerita.

use crate::build::{build_scene, Scene};
use crate::fx;
use crate::input::{Frame, InputState};
use crate::player::Player;
use crate::render::{self, DrawCtx, View};
use crate::story::{self, Line, MEMORIES};
use crate::ui::Ui;
use crate::world::{self, Focus, Progress};
use macroquad::prelude::*;
use std::collections::VecDeque;

#[path = "app/flow.rs"]
mod flow;
#[path = "app/draw.rs"]
mod draw;
#[path = "app/draw_play.rs"]
mod draw_play;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Play,
    Ending,
}

struct Game {
    ui: Ui,
    scene: Scene,
    input: InputState,
    screen: Screen,
    touch: bool,
    player: Player,
    progress: Progress,
    solids: Vec<world::Aabb2>,
    focus: Focus,
    t: f32,
    screen_t: f32,
    gate_anim: [f32; 3],
    taken_age: [f32; 4],
    beacon_t: f32,
    subs: VecDeque<Line>,
    cur_sub: Option<(Line, f32)>,
    reading: Option<(usize, f32)>,
    paused: bool,
    visited: [bool; 4],
    zone: usize,
    banner_t: f32,
    banner_name: &'static str,
    flash: f32,
    note: String,
    note_t: f32,
}

fn look_view(eye: Vec3, target: Vec3, fov: f32) -> View {
    let d = (target - eye).normalize();
    let yaw = d.x.atan2(-d.z);
    let pitch = d.y.clamp(-0.99, 0.99).asin();
    View::new(eye, yaw, pitch, fov)
}

impl Game {
    fn new() -> Self {
        let ui = Ui::new();
        Self {
            ui,
            scene: build_scene(),
            input: InputState::new(),
            screen: Screen::Title,
            touch: cfg!(target_os = "android"),
            player: Player::new(),
            progress: Progress::new(),
            solids: world::solids_for(&Progress::new()),
            focus: Focus::None,
            t: 0.0,
            screen_t: 0.0,
            gate_anim: [0.0; 3],
            taken_age: [-1.0; 4],
            beacon_t: 0.0,
            subs: VecDeque::new(),
            cur_sub: None,
            reading: None,
            paused: false,
            visited: [true, false, false, false],
            zone: 0,
            banner_t: 10.0,
            banner_name: world::ZONES[0],
            flash: 0.0,
            note: String::new(),
            note_t: 0.0,
        }
    }

    fn update(&mut self, dt: f32, f: &Frame) {
        self.t += dt;
        self.screen_t += dt;
        if self.note_t > 0.0 {
            self.note_t -= dt;
        }
        self.banner_t += dt;
        if self.flash > 0.0 {
            self.flash = (self.flash - dt * 0.55).max(0.0);
        }
        for a in self.taken_age.iter_mut() {
            if *a >= 0.0 {
                *a += dt;
            }
        }
        if self.screen != Screen::Play {
            return;
        }
        if let Some((_, t)) = &mut self.reading {
            *t += dt;
            // Subtitle ditahan selama panel kenangan terbuka.
            return;
        }
        if self.paused {
            return;
        }

        // Gerbang naik perlahan saat terbuka.
        for i in 0..3 {
            let target = if self.progress.open[i] { 1.0 } else { 0.0 };
            let step = dt / 1.7;
            self.gate_anim[i] += (target - self.gate_anim[i]).clamp(-step, step);
        }

        // Gerak pemain.
        let _ = self.player.update(dt, f.mv, f.look, f.run, &self.solids);
        self.focus = world::focus_at(self.player.pos, &self.progress);

        // Zona baru.
        let z = world::zone_at(self.player.pos.y);
        if z != self.zone {
            self.zone = z;
            self.banner_t = 0.0;
            self.banner_name = world::ZONES[z];
            if !self.visited[z] {
                self.visited[z] = true;
                if let Some(line) = story::ZONE_LINES[z] {
                    self.say(line);
                }
            }
        }

        // Subtitle bergiliran.
        if let Some((line, age)) = &mut self.cur_sub {
            *age += dt;
            if *age >= line.secs + 0.8 {
                self.cur_sub = None;
            }
        }
        if self.cur_sub.is_none() {
            if let Some(line) = self.subs.pop_front() {
                self.cur_sub = Some((line, 0.0));
            }
        }

        // Menara menyala -> sinematik akhir.
        if self.progress.beacon_on {
            self.beacon_t = (self.beacon_t + dt * 0.42).min(1.2);
            if self.beacon_t >= 1.0 {
                self.screen = Screen::Ending;
                self.screen_t = 0.0;
                self.cur_sub = None;
                self.subs.clear();
                self.reading = None;
                self.input.set_capture(false);
            }
        }
    }

    fn frame(&mut self, dt: f32) {
        self.ui.begin_frame();
        let playing = self.screen == Screen::Play && !self.paused && self.reading.is_none();
        let f = self.input.collect(playing);
        self.update(dt, &f);
        match self.screen {
            Screen::Title => self.draw_title(&f),
            Screen::Play => self.draw_play(&f, dt),
            Screen::Ending => self.draw_ending(&f),
        }
    }
}

pub async fn run() {
    let mut game = Game::new();
    loop {
        let dt = get_frame_time().clamp(0.0, 0.05);
        game.frame(dt);
        next_frame().await;
    }
}
