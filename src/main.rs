mod app;
mod fx;
mod gl_raw;
mod input;
mod mesh;
mod player;
mod render;
mod ui;

use macroquad::prelude::*;

pub use lumen_jejak::{auth, items, net, noise, relay, story, world};

fn window_conf() -> Conf {
    Conf {
        window_title: "Lumen: Benih Fajar".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    app::run().await;
}
