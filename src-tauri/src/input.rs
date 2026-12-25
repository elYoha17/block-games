use serde::{Deserialize, Serialize};

use crate::grid::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Up,
    Right,
    Down,
    Left,
    Enter,
    Space,
    Pause,
    Escape,
    Retry,
}

impl Key {
    pub const fn direction(self) -> Option<Direction> {
        match self {
            Self::Up => Some(Direction::Up),
            Self::Right => Some(Direction::Right),
            Self::Down => Some(Direction::Down),
            Self::Left => Some(Direction::Left),
            _ => None,
        }
    }
}
