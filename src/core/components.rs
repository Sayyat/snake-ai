use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct GridPosition {
    pub x: u32,
    pub y: u32,
}