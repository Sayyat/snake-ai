use bevy::prelude::*;

use crate::core::*;

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, initialize_game);
    }
}

pub fn initialize_game(mut game_start_writer: EventWriter<GameStartEvent>) {
    game_start_writer.send(GameStartEvent);
}