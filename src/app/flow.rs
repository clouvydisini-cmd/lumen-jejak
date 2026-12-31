//! Aksi permainan: mulai, kembali ke judul, antrean narasi, dan interaksi.

use super::*;

impl Game {
    pub(super) fn start_game(&mut self) {
        self.screen = Screen::Play;
        self.screen_t = 0.0;
        self.player = Player::new();
        self.progress = Progress::new();
        self.solids = world::solids_for(&self.progress);
        self.focus = Focus::None;
        self.gate_anim = [0.0; 3];
        self.taken_age = [-1.0; 4];
        self.beacon_t = 0.0;
        self.subs.clear();
        self.cur_sub = None;
        for line in story::INTRO {
            self.subs.push_back(Line { speaker: line.speaker, text: line.text, secs: line.secs });
        }
        self.reading = None;
        self.paused = false;
        self.visited = [true, false, false, false];
        self.zone = 0;
        self.banner_t = 0.0;
        self.banner_name = world::ZONES[0];
        self.flash = 1.0;
        self.note_t = 0.0;
        self.input.set_capture(true);
    }

    pub(super) fn to_title(&mut self) {
        self.screen = Screen::Title;
        self.screen_t = 0.0;
        self.reading = None;
        self.paused = false;
        self.input.set_capture(false);
    }

    pub(super) fn say(&mut self, line: Line) {
        if self.subs.len() < 3 {
            self.subs.push_back(line);
        }
    }

    pub(super) fn interact(&mut self) {
        match self.focus {
            Focus::Shard(i) => {
                if self.progress.take_shard(i) {
                    self.taken_age[i] = 0.0;
                    self.solids = world::solids_for(&self.progress);
                    self.reading = Some((i, 0.0));
                    self.cur_sub = None;
                    let next = story::AFTER_PICKUP[i];
                    self.subs.push_front(Line { speaker: next.speaker, text: next.text, secs: next.secs });
                    self.focus = world::focus_at(self.player.pos, &self.progress);
                    self.input.set_capture(false);
                }
            }
            Focus::Beacon => {
                if self.progress.activate_beacon() {
                    self.note = "Menara menyala...".to_owned();
                    self.note_t = 2.5;
                }
            }
            Focus::Gate(i) => {
                let need = i + 1;
                self.note = format!("Gerbang terkunci. Butuh {} percikan (punyamu {}).", need, self.progress.count());
                self.note_t = 2.6;
            }
            Focus::None => {}
        }
    }

}
