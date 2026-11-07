#![allow(unused)]
use bevy::prelude::*;

mod core;

use core::constants::BOARD_SIZE;
use dotenvy::dotenv;


fn main() {
    dotenv().ok();
    let game_title = std::env::var("GAME_TITLE").unwrap_or_else(|_| "My Snake Game".to_string());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: game_title.into(),
                resolution: BOARD_SIZE.into(),
                ..default()
            }),
            ..default()
        }))
        .run();
        info!("Bevy app is running")
}