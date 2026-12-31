//! Lumen: Benih Fajar - aplikasi utama: state, frame loop, dan transisi layar.

use crate::auth::{self, Auth, AuthMsg};
use crate::fx;
use crate::input::{Frame, InputState};
use crate::items::{Inventory, Item, Stats, RECIPES};
use crate::mesh::terrain::ChunkDraw;
use crate::mesh::{actors, structs, Builder, Env, PtLight};
use crate::net::{self, Lan, Msg};
use crate::noise;
use crate::player::Player;
use crate::relay::{self, Relay};
use crate::render::{self, Glow, View};
use crate::story::{self, Story};
use crate::ui::hud::{HudIn, HudOut};
use crate::ui::menu::{AuthIn, JoinIn, MenuIn};
use crate::ui::panels::BagIn;
use crate::ui::{self, KKey, Ui};
use crate::world::{self, PropKind, World};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::mpsc::{channel, Receiver};

#[path = "app/flow.rs"]
mod flow;
#[path = "app/play.rs"]
mod play;
#[path = "app/multi.rs"]
mod multi;
#[path = "app/draw.rs"]
mod draw;

const DAY_LEN: f32 = 300.0;
const FOV: f32 = 74.0;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Auth,
    Menu,
    Join,
    Play,
    Ending,
}

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    None,
    Node { id: u32, kind: PropKind, pos: Vec2 },
    Shard(usize),
    Spire,
}

#[derive(Clone, Copy, PartialEq)]
enum DialogAfter {
    None,
    Spire,
}

struct Dialog {
    title: &'static str,
    speaker: &'static str,
    lines: Vec<&'static str>,
    idx: usize,
    age: f32,
    after: DialogAfter,
}

struct Critter {
    id: u32,
    kind: u8, // 0 = rusa, 1 = bayang
    pos: Vec2,
    y: f32,
    yaw: f32,
    hp: f32,
    max_hp: f32,
    phase: f32,
    hurt: f32,
    cd: f32,
    state: u8,
    timer: f32,
    dir: Vec2,
    home: Vec2,
}

#[derive(Clone, Copy)]
struct Campfire {
    pos: Vec2,
    y: f32,
}

struct NodeState {
    left: u8,
    regrow: f32,
    pos: Vec2,
    chunk: (i32, i32),
}

struct Remote {
    id: u8,
    name: String,
    pos: Vec2,
    y: f32,
    yaw: f32,
    anim: u8,
    age: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Host,
    Guest,
}

struct NetSession {
    role: Role,
    me: u8,
    who: String,
    name: String,
    room: String,
    seed: String,
    lan: Option<Lan>,
    relay: Option<Relay>,
    host_addr: Option<SocketAddr>,
    remotes: Vec<Remote>,
    connecting: bool,
    connect_t: f32,
    status: String,
    pending_seed: Option<(String, f32)>,
    t_announce: f32,
    t_state: f32,
    t_time: f32,
    t_hello: f32,
}

struct JoinState {
    rooms: Vec<net::Room>,
    rx: Option<Receiver<Vec<net::Room>>>,
    searching: bool,
    code: String,
    ip: String,
    field: u8,
}

impl JoinState {
    fn new() -> Self {
        Self { rooms: Vec::new(), rx: None, searching: false, code: String::new(), ip: String::new(), field: 0 }
    }
}

struct Game {
    ui: Ui,
    input: InputState,
    auth: Auth,
    screen: Screen,
    touch: bool,
    t: f32,
    screen_t: f32,

    // masuk / daftar
    name: String,
    pass: String,
    field: u8,
    reg: bool,
    auth_err: String,

    // menu / gabung
    seed: String,
    preview: Option<(String, World)>,
    seed_focus: bool,
    kbd_open: bool,
    kbd_target: u8, // 0 seed, 1 kode room, 2 ip, 3 username, 4 password
    status: String,
    has_save: Option<String>,
    join: JoinState,

    // dunia
    world: World,
    story: &'static Story,
    player: Player,
    stats: Stats,
    inv: Inventory,
    shards: [bool; 3],
    finished: bool,
    time: f32,
    day: u32,
    clock: f32,
    campfires: Vec<Campfire>,
    respawn: Vec2,
    nodes: HashMap<u32, NodeState>,
    focus: Focus,
    critters: Vec<Critter>,
    critter_seq: u32,
    spawn_t: f32,
    chunks: HashMap<(i32, i32), ChunkDraw>,
    chunk_queue: Vec<(i32, i32)>,
    env_sig: (i32, u8, bool, usize, bool),
    last_chunk: (i32, i32),
    altar_meshes: Vec<Vec<Mesh>>,
    altar_lit: [bool; 3],
    spire_meshes: Vec<Mesh>,
    spire_state: (usize, bool),

    moving: bool,
    dialog: Option<Dialog>,
    toast: String,
    toast_t: f32,
    flash: f32,
    hurt: f32,
    hp_flash: f32,
    paused: bool,
    bag_open: bool,
    bag_note: String,
    dead: bool,
    ending_t: f32,
    swing: f32,
    attack_cd: f32,
    save_t: f32,
    pause_fresh: bool,
    hud: HudOut,

    net: Option<NetSession>,
}

impl Game {
    fn new() -> Self {
        let seed = noise::random_seed().to_string();
        let world = World::new(1, "1".to_owned());
        let hud = HudOut {
            pause: Rect::new(0.0, 0.0, 0.0, 0.0),
            bag: Rect::new(0.0, 0.0, 0.0, 0.0),
            interact: Rect::new(0.0, 0.0, 0.0, 0.0),
            attack: Rect::new(0.0, 0.0, 0.0, 0.0),
            jump: Rect::new(0.0, 0.0, 0.0, 0.0),
            eat: Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        Self {
            ui: Ui::new(),
            input: InputState::new(),
            auth: Auth::new(),
            screen: Screen::Auth,
            touch: cfg!(target_os = "android"),
            t: 0.0,
            screen_t: 0.0,
            name: String::new(),
            pass: String::new(),
            field: 0,
            reg: false,
            auth_err: String::new(),
            seed,
            preview: None,
            seed_focus: false,
            kbd_open: false,
            kbd_target: 0,
            status: String::new(),
            has_save: None,
            join: JoinState::new(),
            world,
            story: story::story(0),
            player: Player::new(Vec2::new(0.0, 3.4), 1.9),
            stats: Stats::new(),
            inv: Inventory::new(),
            shards: [false; 3],
            finished: false,
            time: 0.07,
            day: 0,
            clock: 0.0,
            campfires: Vec::new(),
            respawn: Vec2::new(0.0, 3.4),
            nodes: HashMap::new(),
            focus: Focus::None,
            critters: Vec::new(),
            critter_seq: 1,
            spawn_t: 1.0,
            chunks: HashMap::new(),
            chunk_queue: Vec::new(),
            env_sig: (-1, 0, false, 0, false),
            last_chunk: (9999, 9999),
            altar_meshes: Vec::new(),
            altar_lit: [false; 3],
            spire_meshes: Vec::new(),
            spire_state: (0, false),
            moving: false,
            dialog: None,
            toast: String::new(),
            toast_t: 0.0,
            flash: 0.0,
            hurt: 0.0,
            hp_flash: 0.0,
            paused: false,
            bag_open: false,
            bag_note: String::new(),
            dead: false,
            ending_t: 0.0,
            swing: 0.0,
            attack_cd: 0.0,
            save_t: 0.0,
            pause_fresh: false,
            hud,
            net: None,
        }
    }

    fn toast(&mut self, text: &str) {
        self.toast = text.to_owned();
        self.toast_t = 2.8;
    }

    fn frame(&mut self, dt: f32) {
        self.ui.begin_frame();
        self.t += dt;
        self.screen_t += dt;
        self.collect_auth();
        let playing = self.screen == Screen::Play && !self.paused && self.dialog.is_none() && !self.bag_open && !self.dead;
        self.input.set_capture(playing);
        let f = self.input.collect(playing);
        match self.screen {
            Screen::Auth => self.frame_auth(&f, dt),
            Screen::Menu => self.frame_menu(&f, dt),
            Screen::Join => self.frame_join(&f, dt),
            Screen::Play => self.frame_play(&f, dt),
            Screen::Ending => self.frame_ending(&f, dt),
        }
    }

    /// Terima hasil thread login/simpan/muat.
    fn collect_auth(&mut self) {
        for m in self.auth.poll() {
            match m {
                AuthMsg::Done(res) => {
                    self.auth.busy = false;
                    match res {
                        Ok(s) => {
                            let msg = format!("Masuk sebagai {}.", s.name);
                            self.name = s.name.clone();
                            self.auth.session = Some(s);
                            self.auth_err.clear();
                            if self.auth.is_cloud() {
                                self.has_save = None;
                                self.auth.load();
                            }
                            self.status = msg;
                            self.to_menu();
                        }
                        Err(e) => {
                            self.auth_err = e;
                        }
                    }
                }
                AuthMsg::Saved(res) => {
                    self.auth.busy = false;
                    match res {
                        Ok(()) => self.toast("Tersimpan di awan."),
                        Err(e) => self.toast(&e),
                    }
                }
                AuthMsg::Loaded(res) => {
                    self.auth.busy = false;
                    match res {
                        Ok(Some(d)) => {
                            self.has_save = Some(d);
                            self.status = "Simpanan awan ditemukan.".to_owned();
                        }
                        Ok(None) => self.has_save = None,
                        Err(e) => self.status = e,
                    }
                }
            }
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
