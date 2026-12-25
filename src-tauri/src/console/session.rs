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
    pub fn record_status(&self) -> Option<RecordStatus> {
        self.record_status
    }

    pub(super) fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    pub(super) fn add_score(&mut self, points: u32) {
        self.score.add(points);
    }

    pub(super) fn set_record_status(&mut self, status: RecordStatus) {
        self.record_status = Some(status);
    }
}
