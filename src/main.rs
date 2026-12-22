mod dialogue;
mod game;
mod iso;
mod map;
mod render;
mod rules;

use macroquad::prelude::*;

fn conf() -> Conf {
    Conf {
        window_title: "IsoDE: prototype".to_owned(),
        window_width: 1280,
        window_height: 800,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now().to_bits());
    let mut game = game::Game::new();
    loop {
        if matches!(game.overlay, game::Overlay::GameOver) && is_key_pressed(KeyCode::R) {
            game = game::Game::new();
        }
        game.update();
        game.draw();
        next_frame().await;
    }
}
