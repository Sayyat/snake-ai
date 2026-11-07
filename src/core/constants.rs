use bevy::prelude::*;

pub const BOARD_SIZE: Vec2 = Vec2::new(1920.0, 1080.0);

pub const GRID_SIZE: u32 = 20;
pub const GRID_PIXELS: u32 = 24;

pub const BACKGROUD_COLOR: Color = Color::srgb(13.0/255.0, 13.0/255.0, 24.0/255.0);
pub const CANVAS_COLOR: Color = Color::srgb(31.0/255.0, 31.0/255.0, 45.0/255.0);
pub const DEFAULT_TEXT_COLOR: Color = Color::srgb(200.0/255.0, 200.0/255.0, 200.0/255.0);

pub const SNAKE_COLOR: Color = Color::srgb(127.0/255.0, 127.0/255.0, 130.0/255.0);
pub const SNAKE_CELL_PADDING: f32 = 2.0;

pub const FOOD_COLOR: Color = Color::srgb(92.0/255.0, 201.0/255.0, 113.0/255.0);
pub const FOOD_CELL_PADDING: f32 = 6.0;
