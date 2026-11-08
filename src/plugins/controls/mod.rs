use bevy::prelude::*;

use crate::core::*;

pub struct ControlsPlugin;
impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_direction_on_keypress));
    }
}

fn update_direction_on_keypress(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut snake_head: ResMut<SnakeHead>,
) {
    let keys = [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
    ];

    for key in keys.iter().filter(|k| keyboard.just_pressed(**k)) {
        if let Some(direction) = Direection::from_key(&key) {
            if !direction.is_opposite(&snake_head.direction) {
                snake_head.direction = direction;
            }
        }
    }
    info!("Snake Head Direction is {:?}", snake_head.direction);
}