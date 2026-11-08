use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::core::*;

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            game_timer.run_if(on_timer(Duration::from_millis(200))),
        )
        .add_systems(Startup, initialize_game);
    }
}

pub fn initialize_game(mut game_start_writer: EventWriter<GameStartEvent>) {
    game_start_writer.send(GameStartEvent);
}

fn game_timer(
    mut propel_snake_writer: EventWriter<PropelSnakeEvent>,
) {
    propel_snake_writer.send(PropelSnakeEvent);
}