use crate::game::{Difficulty, GameId, Phase, Score};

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
        self.score
    }
    pub fn active_ticks(&self) -> u64 {
        self.active_ticks
    }
    pub fn record_status(&self) -> Option<RecordStatus> {
        self.record_status
    }

    pub(super) fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    pub(super) fn add_score(&mut self, points: u32) {
        self.score.add(points);
    }

    pub(super) fn advance_tick(&mut self) {
        self.active_ticks = self.active_ticks.saturating_add(1);
    }

    pub(super) fn set_record_status(&mut self, status: RecordStatus) {
        self.record_status = Some(status);
    }
}
