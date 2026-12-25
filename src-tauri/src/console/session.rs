use crate::game::{Difficulty, GameId, Phase, Score};
use crate::games::snake::{MovementResult, Snake};
use crate::grid::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordStatus {
    Pending,
    Saved,
    Failed,
}

#[derive(Debug, Clone)]
pub struct Session {
    id: u64,
    game: GameId,
    difficulty: Difficulty,
    phase: Phase,
    score: Score,
    snake: Option<Snake>,
    active_ticks: u64,
    record_status: Option<RecordStatus>,
}

impl Session {
    pub(super) fn new(id: u64, game: GameId, difficulty: Difficulty) -> Self {
        Self {
            id,
            game,
            difficulty,
            phase: Phase::Waiting,
            score: Score::default(),
            snake: (game == GameId::Snake).then(|| Snake::with_difficulty(difficulty)),
            active_ticks: 0,
            record_status: None,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn game(&self) -> GameId {
        self.game
    }
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn score(&self) -> Score {
        self.snake.as_ref().map_or(self.score, Snake::score)
    }
    pub fn snake(&self) -> Option<&Snake> {
        self.snake.as_ref()
    }

    #[cfg(test)]
    pub(super) fn set_test_snake(&mut self, snake: Snake) {
        assert_eq!(self.game, GameId::Snake);
        self.snake = Some(snake);
    }
    pub fn active_ticks(&self) -> u64 {
        self.active_ticks
    }
    pub fn record_status(&self) -> Option<RecordStatus> {
        self.record_status
    }

    pub(super) fn set_phase(&mut self, phase: Phase) {
        if phase == Phase::Paused
            && let Some(snake) = &mut self.snake
        {
            snake.clear_pending_direction();
        }
        self.phase = phase;
    }

    pub(super) fn handle_direction(&mut self, direction: Direction) {
        let Some(snake) = &mut self.snake else { return };
        match self.phase {
            Phase::Waiting if snake.start_direction(direction) => self.phase = Phase::Running,
            Phase::Running => {
                snake.queue_direction(direction);
            }
            _ => {}
        }
    }

    pub(super) fn advance_game_tick(&mut self) -> Option<MovementResult> {
        if self.phase != Phase::Running {
            return None;
        }
        self.snake.as_mut().and_then(Snake::advance_tick)
    }

    #[cfg(test)]
    pub(super) fn add_score(&mut self, points: u32) {
        assert!(self.snake.is_none());
        self.score.add(points);
    }

    pub(super) fn advance_tick(&mut self) {
        self.active_ticks = self.active_ticks.saturating_add(1);
    }

    pub(super) fn set_record_status(&mut self, status: RecordStatus) {
        self.record_status = Some(status);
    }
}
