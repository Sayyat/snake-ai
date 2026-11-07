use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct GridPosition {
    pub x: u32,
    pub y: u32,
}


#[derive(Component, Debug, Clone, Copy)]
pub struct SnakeSegment {
    pub index: u32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Food;

