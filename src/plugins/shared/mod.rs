use bevy::prelude::*;

use crate::core::*;
pub struct SharedPlugin;
impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_event::<GameStartEvent>()
        .insert_resource(GridSize::default())
        .insert_resource(RandomSource::default())
        .insert_resource(SnakeHead::default());
    }
}