use bevy::prelude::*;

pub const BOARD_SIZE: Vec2 = Vec2::new(1920.0, 1080.0);

pub const GRID_SIZE: u32 = 20;
pub const GRID_PIXELS: u32 = 24;

pub const BACKGROUD_COLOR: Color = Color::srgb(13.0 / 255.0, 13.0 / 255.0, 24.0 / 255.0);
pub const CANVAS_COLOR: Color = Color::srgb(31.0 / 255.0, 31.0 / 255.0, 45.0 / 255.0);
pub const DEFAULT_TEXT_COLOR: Color = Color::srgb(200.0 / 255.0, 200.0 / 255.0, 200.0 / 255.0);

pub const SNAKE_COLOR: Color = Color::srgb(127.0 / 255.0, 127.0 / 255.0, 130.0 / 255.0);
pub const SNAKE_CELL_PADDING: f32 = 2.0;

pub const FOOD_COLOR: Color = Color::srgb(92.0 / 255.0, 201.0 / 255.0, 113.0 / 255.0);
pub const FOOD_CELL_PADDING: f32 = 6.0;

#[derive(Debug, Clone, Copy)]
pub enum Direection {
    Up,
    Down,
    Left,
    Right,
}

impl Direection {
    pub fn from_key(key: &KeyCode) -> Option<Self> {
        match *key {
            KeyCode::ArrowUp => Some(Direection::Up),
            KeyCode::ArrowDown => Some(Direection::Down),
            KeyCode::ArrowLeft => Some(Direection::Left),
            KeyCode::ArrowRight => Some(Direection::Right),
            _ => None,
        }
    }

    pub fn is_opposite(&self, other: &Direection) -> bool {
        matches!(
            (*self, *other),
            (Direection::Up, Direection::Down)
                | (Direection::Down, Direection::Up)
                | (Direection::Left, Direection::Right)
                | (Direection::Right, Direection::Left)
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::core::SnakeHead;

use super::*;

    #[test]
    fn from_key_matches_arrow_keys() {
        assert!(matches!(
            Direection::from_key(&KeyCode::ArrowUp),
            Some(Direection::Up)
        ));
        assert!(matches!(
            Direection::from_key(&KeyCode::ArrowDown),
            Some(Direection::Down)
        ));
        assert!(matches!(
            Direection::from_key(&KeyCode::ArrowLeft),
            Some(Direection::Left)
        ));
        assert!(matches!(
            Direection::from_key(&KeyCode::ArrowRight),
            Some(Direection::Right)
        ));
    }

    #[test]
    fn from_key_ignores_non_arrow_keys() {
        assert!(Direection::from_key(&KeyCode::KeyW).is_none());
        assert!(Direection::from_key(&KeyCode::Space).is_none());
    }

    #[test]
    fn direction_opposite_detected() {
        assert!(Direection::Up.is_opposite(&Direection::Down));
        assert!(Direection::Down.is_opposite(&Direection::Up));
        assert!(Direection::Left.is_opposite(&Direection::Right));
        assert!(Direection::Right.is_opposite(&Direection::Left));
    }

    #[test]
    fn direction_non_opposite_detected() {
        assert!(!Direection::Up.is_opposite(&Direection::Right));
        assert!(!Direection::Right.is_opposite(&Direection::Up));
    }

    #[test]
    fn snake_head_default_faces_right() {
        let head = SnakeHead::default();
        assert!(matches!(head.direction, Direection::Right));
    }

    
}
