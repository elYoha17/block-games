use std::collections::VecDeque;

use rand::Rng;

use crate::game::Score;
use crate::grid::{Direction, GRID_HEIGHT, GRID_WIDTH, Position};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snake {
    body: VecDeque<Position>,
    direction: Direction,
    food: Option<Position>,
    score: Score,
}

impl Snake {
    pub fn new() -> Self {
        Self::with_rng(&mut rand::rng())
    }

    pub fn with_rng<R: Rng + ?Sized>(rng: &mut R) -> Self {
        let body = VecDeque::from([
            Position { x: 6, y: 12 },
            Position { x: 5, y: 12 },
            Position { x: 4, y: 12 },
        ]);
        let food = select_food(&body, rng);
        Self {
            body,
            direction: Direction::Right,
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

    use super::{Direction, GRID_HEIGHT, GRID_WIDTH, Position, Snake, select_food};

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
