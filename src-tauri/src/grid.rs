pub const GRID_WIDTH: u16 = 12;
pub const GRID_HEIGHT: u16 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const fn vector(self) -> (i16, i16) {
        match self {
            Self::Up => (0, -1),
            Self::Right => (1, 0),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
        }
    }

    pub const fn clockwise(self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }

    pub const fn opposite(self) -> Self {
        self.clockwise().clockwise()
    }
}

impl Position {
    pub fn step(self, direction: Direction) -> Option<Self> {
        let (dx, dy) = direction.vector();
        Some(Self {
            x: self.x.checked_add(dx)?,
            y: self.y.checked_add(dy)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Position};

    #[test]
    fn directions_step_and_rotate() {
        let origin = Position { x: 0, y: 0 };
        assert_eq!(origin.step(Direction::Up), Some(Position { x: 0, y: -1 }));
        assert_eq!(origin.step(Direction::Left), Some(Position { x: -1, y: 0 }));
        assert_eq!(Direction::Up.opposite(), Direction::Down);
        assert_eq!(
            Direction::Up
                .clockwise()
                .clockwise()
                .clockwise()
                .clockwise(),
            Direction::Up
        );
        assert_eq!(Position { x: i16::MAX, y: 0 }.step(Direction::Right), None);
    }
}
