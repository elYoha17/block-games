use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::game::{Difficulty, GameId};

use super::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreRecord {
    pub game: GameId,
    pub difficulty: Difficulty,
    pub score: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveResult {
    pub previous: Option<u32>,
    pub best: u32,
    pub is_new_record: bool,
}

pub struct ScoreStore {
    connection: Mutex<Connection>,
}

impl ScoreStore {
    pub(super) fn new(connection: Connection) -> Self {
        Self {
            connection: Mutex::new(connection),
        }
    }

    fn connection(&self) -> Result<MutexGuard<'_, Connection>, StorageError> {
        self.connection
            .lock()
            .map_err(|_| StorageError::LockPoisoned)
    }

    pub fn get(&self, game: GameId, difficulty: Difficulty) -> Result<Option<u32>, StorageError> {
        let connection = self.connection()?;
        read_score(&connection, game, difficulty)
    }

    pub fn list(&self) -> Result<Vec<ScoreRecord>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT game_id, difficulty, score FROM high_scores ORDER BY game_id, difficulty",
        )?;
        let mut rows = statement.query([])?;
        let mut records = Vec::new();
        while let Some(row) = rows.next()? {
            let game: String = row.get(0)?;
            // Keep records for games unknown to this version in the database.
            let Some(game) = parse_game(&game) else {
                continue;
            };
            let difficulty: String = row.get(1)?;
            let difficulty = parse_difficulty(&difficulty)?;
            let score = decode_score(row.get(2)?)?;
            records.push(ScoreRecord {
                game,
                difficulty,
                score,
            });
        }
        Ok(records)
    }

    pub fn save_if_higher(
        &self,
        game: GameId,
        difficulty: Difficulty,
        candidate: u32,
    ) -> Result<SaveResult, StorageError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let previous = read_score(&transaction, game, difficulty)?;
        transaction.execute(
            "INSERT INTO high_scores (game_id, difficulty, score) VALUES (?1, ?2, ?3)
             ON CONFLICT (game_id, difficulty) DO UPDATE SET score = excluded.score
             WHERE excluded.score > high_scores.score",
            params![
                game_key(game),
                difficulty_key(difficulty),
                i64::from(candidate)
            ],
        )?;
        let best = read_score(&transaction, game, difficulty)?
            .ok_or(StorageError::InvalidData("missing saved score"))?;
        let is_new_record = previous.is_none_or(|score| best > score);
        transaction.commit()?;
        Ok(SaveResult {
            previous,
            best,
            is_new_record,
        })
    }
}

fn read_score(
    connection: &Connection,
    game: GameId,
    difficulty: Difficulty,
) -> Result<Option<u32>, StorageError> {
    let score: Option<i64> = connection
        .query_row(
            "SELECT score FROM high_scores WHERE game_id = ?1 AND difficulty = ?2",
            params![game_key(game), difficulty_key(difficulty)],
            |row| row.get(0),
        )
        .optional()?;
    score.map(decode_score).transpose()
}

fn decode_score(score: i64) -> Result<u32, StorageError> {
    u32::try_from(score).map_err(|_| StorageError::InvalidData("score outside u32 range"))
}

fn game_key(game: GameId) -> &'static str {
    match game {
        GameId::Snake => "snake",
        GameId::Tank => "tank",
        GameId::Blockfall => "blockfall",
    }
}

fn parse_game(game: &str) -> Option<GameId> {
    match game {
        "snake" => Some(GameId::Snake),
        "tank" => Some(GameId::Tank),
        "blockfall" => Some(GameId::Blockfall),
        _ => None,
    }
}

fn difficulty_key(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Easy => "easy",
        Difficulty::Normal => "normal",
        Difficulty::Hard => "hard",
    }
}

fn parse_difficulty(difficulty: &str) -> Result<Difficulty, StorageError> {
    match difficulty {
        "easy" => Ok(Difficulty::Easy),
        "normal" => Ok(Difficulty::Normal),
        "hard" => Ok(Difficulty::Hard),
        _ => Err(StorageError::InvalidData("unknown difficulty")),
    }
}

#[cfg(test)]
mod tests;
