use std::collections::VecDeque;

use rand::Rng;

use crate::game::{Difficulty, Score};
use crate::grid::{Direction, GRID_HEIGHT, GRID_WIDTH, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snake {
    body: VecDeque<Position>,
    direction: Direction,
    pending_direction: Option<Direction>,
    movement_interval: u8,
    elapsed_ticks: u8,
    food: Option<Position>,
    score: Score,
}

impl Snake {
    pub fn new() -> Self {
        Self::with_rng(&mut rand::rng())
    }

    pub fn with_rng<R: Rng + ?Sized>(rng: &mut R) -> Self {
        Self::with_difficulty_and_rng(Difficulty::Normal, rng)
    }

    pub fn with_difficulty(difficulty: Difficulty) -> Self {
        Self::with_difficulty_and_rng(difficulty, &mut rand::rng())
    }

    pub fn with_difficulty_and_rng<R: Rng + ?Sized>(difficulty: Difficulty, rng: &mut R) -> Self {
        let body = VecDeque::from([
            Position { x: 6, y: 12 },
            Position { x: 5, y: 12 },
            Position { x: 4, y: 12 },
        ]);
        let food = select_food(&body, rng);
        Self {
            body,
            direction: Direction::Right,
            pending_direction: None,
            movement_interval: match difficulty {
                Difficulty::Easy => 8,
                Difficulty::Normal => 6,
                Difficulty::Hard => 4,
            },
            elapsed_ticks: 0,
            food,
            score: Score::default(),
        }
    }

    pub fn body(&self) -> &VecDeque<Position> {
        &self.body
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn food(&self) -> Option<Position> {
        self.food
    }

    pub fn score(&self) -> Score {
        self.score
    }

    /// Called by the session when it is waiting for the first direction.
    pub fn start_direction(&mut self, direction: Direction) -> bool {
        if direction == self.direction.opposite() || self.pending_direction.is_some() {
            return false;
        }
        self.pending_direction = Some(direction);
        true
    }

    /// Accept at most one perpendicular turn per movement interval.
    pub fn queue_direction(&mut self, direction: Direction) -> bool {
        if self
            .pending_direction
            .is_some_and(|pending| pending != self.direction)
            || direction == self.direction
            || direction == self.direction.opposite()
        {
            return false;
        }
        self.pending_direction = Some(direction);
        true
    }

    /// Return the direction of a due movement for the session to resolve.
    /// The session calls this only while running.
    pub fn advance_tick(&mut self) -> Option<Direction> {
        self.elapsed_ticks += 1;
        if self.elapsed_ticks < self.movement_interval {
            return None;
        }
        self.elapsed_ticks = 0;
        if let Some(direction) = self.pending_direction.take() {
            self.direction = direction;
        }
        Some(self.direction)
    }
}

impl Default for Snake {
    fn default() -> Self {
        Self::new()
    }
}

fn select_food<R: Rng + ?Sized>(body: &VecDeque<Position>, rng: &mut R) -> Option<Position> {
    let free: Vec<_> = (0..GRID_HEIGHT)
        .flat_map(|y| {
            (0..GRID_WIDTH).map(move |x| Position {
                x: x as i16,
                y: y as i16,
            })
        })
        .filter(|position| !body.contains(position))
        .collect();
    if free.is_empty() {
        None
    } else {
        Some(free[rng.random_range(0..free.len())])
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use rand::{SeedableRng, rngs::StdRng};

    use super::{Difficulty, Direction, GRID_HEIGHT, GRID_WIDTH, Position, Snake, select_food};

    #[test]
    fn s02_waiting_rejects_left_and_accepts_legal_start_directions() {
        for direction in [Direction::Up, Direction::Right, Direction::Down] {
            let mut snake = Snake::with_rng(&mut StdRng::seed_from_u64(1));
            let initial = snake.clone();
            assert!(!snake.start_direction(Direction::Left));
            assert_eq!(snake, initial);
            assert!(snake.start_direction(direction));
            assert_eq!(snake.body(), initial.body());
        }
    }

    #[test]
    fn s03_first_movement_is_due_at_each_difficulty_cadence() {
        for (difficulty, interval) in [
            (Difficulty::Easy, 8),
            (Difficulty::Normal, 6),
            (Difficulty::Hard, 4),
        ] {
            let mut snake =
                Snake::with_difficulty_and_rng(difficulty, &mut StdRng::seed_from_u64(1));
            assert!(snake.start_direction(Direction::Right));
            for _ in 1..interval {
                assert_eq!(snake.advance_tick(), None);
            }
            assert_eq!(snake.advance_tick(), Some(Direction::Right));
            for _ in 1..interval {
                assert_eq!(snake.advance_tick(), None);
            }
            assert_eq!(snake.advance_tick(), Some(Direction::Right));
        }
    }

    #[test]
    fn s06_opposite_direction_is_rejected_without_using_the_buffer() {
        let mut snake = Snake::with_rng(&mut StdRng::seed_from_u64(1));
        assert!(!snake.start_direction(Direction::Left));
        assert!(snake.start_direction(Direction::Right));
        for _ in 0..6 {
            snake.advance_tick();
        }
        assert!(!snake.queue_direction(Direction::Left));
        assert!(!snake.queue_direction(Direction::Right));
        assert!(snake.queue_direction(Direction::Up));
    }

    #[test]
    fn s07_only_the_first_valid_turn_is_used_per_interval() {
        let mut snake = Snake::with_rng(&mut StdRng::seed_from_u64(1));
        assert!(snake.start_direction(Direction::Right));
        for _ in 0..6 {
            snake.advance_tick();
        }
        assert!(snake.queue_direction(Direction::Up));
        assert!(!snake.queue_direction(Direction::Left));
        assert!(!snake.queue_direction(Direction::Down));
        assert_eq!(snake.direction(), Direction::Right);
        for _ in 0..5 {
            assert_eq!(snake.advance_tick(), None);
        }
        assert_eq!(snake.advance_tick(), Some(Direction::Up));
        assert_eq!(snake.direction(), Direction::Up);
        assert!(snake.queue_direction(Direction::Left));
    }

    #[test]
    fn s07_starting_straight_does_not_consume_the_turn_buffer() {
        let mut snake = Snake::with_rng(&mut StdRng::seed_from_u64(1));
        assert!(snake.start_direction(Direction::Right));
        assert!(snake.queue_direction(Direction::Up));
        assert!(!snake.queue_direction(Direction::Down));
        for _ in 0..5 {
            assert_eq!(snake.advance_tick(), None);
        }
        assert_eq!(snake.advance_tick(), Some(Direction::Up));
    }

    #[test]
    fn s01_initial_state_is_ordered_and_food_is_free() {
        let mut rng = StdRng::seed_from_u64(42);
        let snake = Snake::with_rng(&mut rng);
        assert_eq!(
            snake.body().iter().copied().collect::<Vec<_>>(),
            [
                Position { x: 6, y: 12 },
                Position { x: 5, y: 12 },
                Position { x: 4, y: 12 },
            ]
        );
        assert_eq!(snake.direction(), Direction::Right);
        assert_eq!(snake.score().value(), 0);
        let food = snake.food().expect("initial food must exist");
        assert!((0..GRID_WIDTH as i16).contains(&food.x));
        assert!((0..GRID_HEIGHT as i16).contains(&food.y));
        assert!(!snake.body().contains(&food));
    }

    #[test]
    fn seeded_initialization_is_reproducible() {
        let first = Snake::with_rng(&mut StdRng::seed_from_u64(19));
        let second = Snake::with_rng(&mut StdRng::seed_from_u64(19));
        assert_eq!(first, second);
    }

    #[test]
    fn s13_selects_the_only_free_cell_without_retrying() {
        let mut body = VecDeque::new();
        for y in 0..GRID_HEIGHT as i16 {
            for column in 0..GRID_WIDTH as i16 {
                let x = if y % 2 == 0 {
                    column
                } else {
                    GRID_WIDTH as i16 - 1 - column
                };
                body.push_back(Position { x, y });
            }
        }
        let free = body.pop_back().unwrap();
        let mut rng = StdRng::seed_from_u64(7);
        assert_eq!(select_food(&body, &mut rng), Some(free));
        body.push_back(free);
        assert_eq!(select_food(&body, &mut rng), None);
    }
}
