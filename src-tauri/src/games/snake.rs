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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementResult {
    Moved,
    AteFood,
    Won,
    Collision,
}

impl Snake {
    #[cfg(test)]
    pub(crate) fn almost_won_for_test(difficulty: Difficulty) -> Self {
        use rand::{SeedableRng, rngs::StdRng};

        let mut snake = Self::with_difficulty_and_rng(difficulty, &mut StdRng::seed_from_u64(1));
        snake.body.clear();
        for y in 0..GRID_HEIGHT as i16 {
            for column in 0..GRID_WIDTH as i16 {
                let x = if y % 2 == 0 {
                    column
                } else {
                    GRID_WIDTH as i16 - 1 - column
                };
                snake.body.push_front(Position { x, y });
            }
        }
        snake.food = snake.body.pop_front();
        snake.direction = Direction::Left;
        snake.score.add((snake.body.len() - 3) as u32);
        snake
    }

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

    pub fn is_won(&self) -> bool {
        self.body.len() == usize::from(GRID_WIDTH) * usize::from(GRID_HEIGHT)
    }

    pub fn clear_pending_direction(&mut self) {
        self.pending_direction = None;
    }

    /// Called by the session when it is waiting for the first direction.
    pub fn start_direction(&mut self, direction: Direction) -> bool {
        if self.is_won()
            || direction == self.direction.opposite()
            || self.pending_direction.is_some()
        {
            return false;
        }
        self.pending_direction = Some(direction);
        true
    }

    /// Accept at most one perpendicular turn per movement interval.
    pub fn queue_direction(&mut self, direction: Direction) -> bool {
        if self.is_won()
            || self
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

    /// Resolve a due movement. The session calls this only while running.
    pub fn advance_tick(&mut self) -> Option<MovementResult> {
        self.advance_tick_with_rng(&mut rand::rng())
    }

    pub fn advance_tick_with_rng<R: Rng + ?Sized>(
        &mut self,
        rng: &mut R,
    ) -> Option<MovementResult> {
        if self.is_won() {
            return None;
        }
        self.elapsed_ticks += 1;
        if self.elapsed_ticks < self.movement_interval {
            return None;
        }
        self.elapsed_ticks = 0;
        let direction = self.pending_direction.take().unwrap_or(self.direction);
        Some(self.resolve_movement(direction, rng))
    }

    fn resolve_movement<R: Rng + ?Sized>(
        &mut self,
        direction: Direction,
        rng: &mut R,
    ) -> MovementResult {
        let head = self.body.front().expect("snake must have a head");
        let Some(next_head) = head.step(direction) else {
            return MovementResult::Collision;
        };
        if !(0..GRID_WIDTH as i16).contains(&next_head.x)
            || !(0..GRID_HEIGHT as i16).contains(&next_head.y)
        {
            return MovementResult::Collision;
        }

        let eating = self.food == Some(next_head);
        // The tail is available only when it will be removed by this move.
        let occupied = self.body.len() - usize::from(!eating);
        if self
            .body
            .iter()
            .take(occupied)
            .any(|&cell| cell == next_head)
        {
            return MovementResult::Collision;
        }
        self.body.push_front(next_head);
        self.direction = direction;
        if eating {
            self.score.add(1);
            self.food = None;
            if self.is_won() {
                return MovementResult::Won;
            }
            self.food = select_food(&self.body, rng);
            return MovementResult::AteFood;
        }
        self.body.pop_back();
        MovementResult::Moved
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

    use rand::{Rng, SeedableRng, rngs::StdRng};

    use super::{
        Difficulty, Direction, GRID_HEIGHT, GRID_WIDTH, MovementResult, Position, Snake,
        select_food,
    };

    fn position(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn snake_with_body(body: &[Position], direction: Direction) -> Snake {
        let mut snake = Snake::with_rng(&mut StdRng::seed_from_u64(1));
        snake.body = body.iter().copied().collect();
        snake.direction = direction;
        snake.food = Some(position(0, 0));
        snake.score.add((body.len() - 3) as u32);
        snake
    }

    fn move_once(snake: &mut Snake) -> MovementResult {
        move_once_with_rng(snake, &mut StdRng::seed_from_u64(2))
    }

    fn move_once_with_rng(snake: &mut Snake, rng: &mut StdRng) -> MovementResult {
        for _ in 1..snake.movement_interval {
            assert_eq!(snake.advance_tick_with_rng(rng), None);
        }
        snake
            .advance_tick_with_rng(rng)
            .expect("movement must be due")
    }

    fn board_path() -> VecDeque<Position> {
        let mut path = VecDeque::new();
        for y in 0..GRID_HEIGHT as i16 {
            for column in 0..GRID_WIDTH as i16 {
                let x = if y % 2 == 0 {
                    column
                } else {
                    GRID_WIDTH as i16 - 1 - column
                };
                path.push_back(position(x, y));
            }
        }
        path
    }

    #[test]
    fn s04_movement_without_food_preserves_length_and_score() {
        let mut snake = snake_with_body(
            &[position(6, 12), position(5, 12), position(4, 12)],
            Direction::Right,
        );
        let score = snake.score();
        assert_eq!(move_once(&mut snake), MovementResult::Moved);
        assert_eq!(
            snake.body,
            VecDeque::from([position(7, 12), position(6, 12), position(5, 12)])
        );
        assert_eq!(snake.score(), score);
        assert_eq!(snake.food(), Some(position(0, 0)));
    }

    #[test]
    fn s08_border_collisions_preserve_the_last_legal_state() {
        for (body, direction) in [
            (
                [position(0, 2), position(1, 2), position(2, 2)],
                Direction::Left,
            ),
            (
                [position(11, 2), position(10, 2), position(9, 2)],
                Direction::Right,
            ),
            (
                [position(2, 0), position(2, 1), position(2, 2)],
                Direction::Up,
            ),
            (
                [position(2, 23), position(2, 22), position(2, 21)],
                Direction::Down,
            ),
        ] {
            let mut snake = snake_with_body(&body, direction);
            let initial = snake.clone();
            assert_eq!(move_once(&mut snake), MovementResult::Collision);
            assert_eq!(snake, initial);
        }
    }

    #[test]
    fn s09_body_collision_preserves_the_last_legal_state() {
        let mut snake = snake_with_body(
            &[
                position(2, 2),
                position(2, 3),
                position(1, 3),
                position(1, 2),
                position(1, 1),
            ],
            Direction::Up,
        );
        let initial = snake.clone();
        assert!(snake.queue_direction(Direction::Left));
        assert_eq!(move_once(&mut snake), MovementResult::Collision);
        assert_eq!(snake.body, initial.body);
        assert_eq!(snake.direction, initial.direction);
        assert_eq!(snake.score, initial.score);
        assert_eq!(snake.food, initial.food);
        assert_eq!(snake.pending_direction, None);
    }

    #[test]
    fn s10_moving_into_the_vacated_tail_is_legal() {
        let mut snake = snake_with_body(
            &[
                position(2, 2),
                position(2, 3),
                position(1, 3),
                position(1, 2),
            ],
            Direction::Up,
        );
        let score = snake.score();
        assert!(snake.queue_direction(Direction::Left));
        assert_eq!(move_once(&mut snake), MovementResult::Moved);
        assert_eq!(
            snake.body,
            VecDeque::from([
                position(1, 2),
                position(2, 2),
                position(2, 3),
                position(1, 3)
            ])
        );
        assert_eq!(snake.direction(), Direction::Left);
        assert_eq!(snake.score(), score);
    }

    #[test]
    fn s05_eating_grows_scores_and_selects_free_food() {
        let mut snake = snake_with_body(
            &[position(6, 12), position(5, 12), position(4, 12)],
            Direction::Right,
        );
        snake.food = Some(position(6, 11));
        let initial = snake.clone();
        let mut rng = StdRng::seed_from_u64(42);
        assert!(snake.queue_direction(Direction::Up));
        assert_eq!(
            move_once_with_rng(&mut snake, &mut rng),
            MovementResult::AteFood
        );
        assert_eq!(snake.body.front(), Some(&position(6, 11)));
        assert_eq!(snake.body.back(), initial.body.back());
        assert_eq!(snake.body.len(), initial.body.len() + 1);
        assert_eq!(snake.score.value(), initial.score.value() + 1);
        assert_eq!(snake.direction, Direction::Up);
        let food = snake.food.expect("food must be regenerated");
        assert!(!snake.body.contains(&food));
        assert!((0..GRID_WIDTH as i16).contains(&food.x));
        assert!((0..GRID_HEIGHT as i16).contains(&food.y));

        let mut repeated = initial;
        assert!(repeated.queue_direction(Direction::Up));
        assert_eq!(
            move_once_with_rng(&mut repeated, &mut StdRng::seed_from_u64(42)),
            MovementResult::AteFood
        );
        assert_eq!(snake, repeated);
    }

    #[test]
    fn s11_last_food_wins_without_regenerating_food() {
        let mut path = board_path();
        let last_food = path.pop_back().expect("board must have cells");
        let body: Vec<_> = path.into_iter().rev().collect();
        let mut snake = snake_with_body(&body, Direction::Left);
        snake.food = Some(last_food);
        assert_eq!(snake.body.len(), 287);
        assert_eq!(snake.score.value(), 284);
        let mut rng = StdRng::seed_from_u64(42);
        let mut untouched_rng = rng.clone();
        assert_eq!(
            move_once_with_rng(&mut snake, &mut rng),
            MovementResult::Won
        );
        assert_eq!(snake.body.front(), Some(&last_food));
        assert_eq!(snake.body.len(), 288);
        assert_eq!(snake.score.value(), 285);
        assert_eq!(snake.food, None);
        assert!(snake.is_won());
        assert_eq!(rng.random::<u64>(), untouched_rng.random::<u64>());

        let won = snake.clone();
        assert!(!snake.queue_direction(Direction::Up));
        assert!(!snake.start_direction(Direction::Up));
        for _ in 0..10 {
            assert_eq!(snake.advance_tick_with_rng(&mut rng), None);
        }
        assert_eq!(snake, won);
    }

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
            snake.food = Some(Position { x: 0, y: 0 });
            assert!(snake.start_direction(Direction::Right));
            for _ in 1..interval {
                assert_eq!(snake.advance_tick(), None);
            }
            assert_eq!(snake.advance_tick(), Some(MovementResult::Moved));
            assert_eq!(snake.body().front(), Some(&Position { x: 7, y: 12 }));
            for _ in 1..interval {
                assert_eq!(snake.advance_tick(), None);
            }
            assert_eq!(snake.advance_tick(), Some(MovementResult::Moved));
            assert_eq!(snake.body().front(), Some(&Position { x: 8, y: 12 }));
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
        assert_eq!(snake.advance_tick(), Some(MovementResult::Moved));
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
        assert_eq!(snake.advance_tick(), Some(MovementResult::Moved));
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
        let mut body = board_path();
        let free = body.pop_back().unwrap();
        let mut rng = StdRng::seed_from_u64(7);
        assert_eq!(select_food(&body, &mut rng), Some(free));
        body.push_back(free);
        assert_eq!(select_food(&body, &mut rng), None);
    }
}
