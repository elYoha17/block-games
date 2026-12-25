use crate::game::{Difficulty, GameId};
use crate::storage::scores::{ScoreRecord, ScoreStore};

use super::{RecordValue, StorageStatus};

#[derive(Debug, Default)]
pub(super) enum RecordCache {
    #[default]
    Unavailable,
    Available(Vec<ScoreRecord>),
}

impl RecordCache {
    pub(super) fn load(scores: &ScoreStore) -> Self {
        match scores.list() {
            Ok(records) => Self::Available(records),
            Err(error) => {
                eprintln!("Failed to load score records: {error}");
                Self::Unavailable
            }
        }
    }

    pub(super) fn status(&self) -> StorageStatus {
        match self {
            Self::Unavailable => StorageStatus::Unavailable,
            Self::Available(_) => StorageStatus::Available,
        }
    }

    pub(super) fn value(&self, game: GameId, difficulty: Difficulty) -> RecordValue {
        match self {
            Self::Unavailable => RecordValue::Unavailable,
            Self::Available(records) => records
                .iter()
                .find(|record| record.game == game && record.difficulty == difficulty)
                .map_or(RecordValue::Missing, |record| RecordValue::Known {
                    score: record.score,
                }),
        }
    }

    pub(super) fn best(&self, game: GameId) -> (RecordValue, Option<Difficulty>) {
        match self {
            Self::Unavailable => (RecordValue::Unavailable, None),
            Self::Available(records) => records
                .iter()
                .filter(|record| record.game == game)
                .max_by_key(|record| (record.score, record.difficulty))
                .map_or((RecordValue::Missing, None), |record| {
                    (
                        RecordValue::Known {
                            score: record.score,
                        },
                        Some(record.difficulty),
                    )
                }),
        }
    }

    pub(super) fn update(&mut self, game: GameId, difficulty: Difficulty, score: u32) {
        if let Self::Available(records) = self {
            if let Some(record) = records
                .iter_mut()
                .find(|record| record.game == game && record.difficulty == difficulty)
            {
                record.score = score;
            } else {
                records.push(ScoreRecord {
                    game,
                    difficulty,
                    score,
                });
            }
        }
    }
}
