use bevy::prelude::*;
mod helpers;
use crate::core::*;
use helpers::wrap_counter;

pub struct SnakePlugin;
impl Plugin for SnakePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (initialize_snake, move_snake).chain());
    }
}

fn initialize_snake(
    mut commands: Commands,
    grid: Res<GridSize>,
    mut game_start: EventReader<GameStartEvent>,
) {
    if game_start.is_empty() {
        return;
    }

    game_start.clear();

    let center = GridPosition {
        y: (grid.size.y / 2) as u32,
        x: (grid.size.x / 2) as u32,
    };

    for snake_index in 0..=2 {
        let position = GridPosition {
            x: (center.x - snake_index) as u32,
            y: center.y as u32,
        };

        commands.spawn((
            position,
            SnakeSegment { index: snake_index },
            Sprite {
                color: SNAKE_COLOR,
                custom_size: Some(Vec2::splat(grid.pixels as f32 - SNAKE_CELL_PADDING)),
                ..default()
            },
            Transform::from_translation(grid.to_pixels(position, 1.0)),
        ));
    }
}

fn move_snake(
    mut commands: Commands,
    mut snake_head: ResMut<SnakeHead>,
    grid: Res<GridSize>,
    mut q: ParamSet<(
        Query<(Entity, &GridPosition, &mut SnakeSegment), With<SnakeSegment>>,
        Query<(Entity, &GridPosition), With<Food>>,
    )>,
    mut propel_snake: EventReader<PropelSnakeEvent>,
    mut food_consume: EventWriter<FoodConsumedEvent>,
    mut increase_score: EventWriter<IncreaseScoreEvent>,
    mut collision_detection: EventWriter<CollisionDetectedEvent>,
) {
    if propel_snake.is_empty() {
        return;
    }

    propel_snake.clear();

    let mut seq_query = q.p0();
    let mut segments: Vec<_> = seq_query.iter_mut().collect();

    if segments.is_empty() {
        return;
    }

    segments.sort_by_key(|(_, _, seg)| seg.index);

    let head_pos = segments
        .first()
        .map(|(_, pos, _)| **pos)
        .expect("Snake must have a head segment");

    let delta: (i32, i32) = match snake_head.direction {
        Direection::Up => (0, 1),
        Direection::Down => (0, -1),
        Direection::Left => (-1, 0),
        Direection::Right => (1, 0),
    };
    let new_head_x = wrap_counter(head_pos.x, delta.0, grid.size.x);
    let new_head_y = wrap_counter(head_pos.y, delta.1, grid.size.y);
    let new_head_pos = GridPosition {
        x: new_head_x,
        y: new_head_y,
    };

    let snake_positions: Vec<GridPosition> = segments.iter().map(|(_, pos, _)| **pos).collect();

    if snake_positions
    .iter()
    .rev()
    .skip(1)
    .any(|p| p.x == new_head_pos.x && p.y == new_head_pos.y)
    {
        collision_detection.send(CollisionDetectedEvent);
        return;
    }

    commands.spawn((
        new_head_pos,
        SnakeSegment { index: 0 },
        Sprite {
            color: SNAKE_COLOR,
            custom_size: Some(Vec2::splat(grid.pixels as f32 - SNAKE_CELL_PADDING)),
            ..default()
        },
        Transform::from_translation(grid.to_pixels(new_head_pos, 1.0)),
    ));

    for (_, _, segment) in segments.iter_mut() {
        segment.index += 1;
    }

    let tail_entity = segments
        .last()
        .map(|(entity, _, _)| *entity);

    let mut food_consumed = false;
    let mut consumed_food = None;
    let food_query = q.p1();
    for (entity, position) in food_query.iter() {
        if position.x == new_head_pos.x && position.y == new_head_pos.y {
            food_consumed = true;
            consumed_food = Some(entity);
            increase_score.send(IncreaseScoreEvent);
            break;
        }
    }

    if let Some(_) = consumed_food {
        food_consume.send(FoodConsumedEvent);
    }

    if !food_consumed {
        if let Some(snake_tail) = tail_entity {
            commands.entity(snake_tail).despawn_recursive();
        }
    }

}
