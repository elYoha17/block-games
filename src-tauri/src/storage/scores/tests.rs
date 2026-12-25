use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

use super::{SaveResult, ScoreRecord, ScoreStore};
use crate::game::{Difficulty, GameId};
use crate::storage::tests::TestDirectory;
use crate::storage::{DATABASE_NAME, INITIAL_MIGRATION, StorageError, initialize, migrate};

fn memory_store() -> ScoreStore {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection, INITIAL_MIGRATION).unwrap();
    ScoreStore::new(connection)
}

#[test]
fn first_zero_is_distinct_from_missing_and_repeated_saves_are_idempotent() {
    let store = memory_store();
    assert_eq!(store.get(GameId::Snake, Difficulty::Normal).unwrap(), None);
    assert_eq!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 0)
            .unwrap(),
        SaveResult {
            previous: None,
            best: 0,
            is_new_record: true
        }
    );
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(0)
    );
    assert_eq!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 0)
            .unwrap(),
        SaveResult {
            previous: Some(0),
            best: 0,
            is_new_record: false
        }
    );
}

#[test]
fn only_a_strict_improvement_changes_the_selected_pair() {
    let store = memory_store();
    store
        .save_if_higher(GameId::Snake, Difficulty::Easy, 35)
        .unwrap();
    store
        .save_if_higher(GameId::Snake, Difficulty::Normal, 12)
        .unwrap();
    store
        .save_if_higher(GameId::Tank, Difficulty::Normal, 400)
        .unwrap();
    assert_eq!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 27)
            .unwrap(),
        SaveResult {
            previous: Some(12),
            best: 27,
            is_new_record: true
        }
    );
    for candidate in [20, 27, 0] {
        assert_eq!(
            store
                .save_if_higher(GameId::Snake, Difficulty::Normal, candidate)
                .unwrap(),
            SaveResult {
                previous: Some(27),
                best: 27,
                is_new_record: false
            }
        );
    }
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Easy).unwrap(),
        Some(35)
    );
    assert_eq!(
        store.get(GameId::Tank, Difficulty::Normal).unwrap(),
        Some(400)
    );
    assert_eq!(store.get(GameId::Snake, Difficulty::Hard).unwrap(), None);
    assert_eq!(store.list().unwrap().len(), 3);
}

#[test]
fn list_keeps_pairs_independent_and_preserves_unknown_games() {
    let store = memory_store();
    let pairs = [
        (GameId::Snake, Difficulty::Easy, 0),
        (GameId::Snake, Difficulty::Hard, u32::MAX),
        (GameId::Tank, Difficulty::Easy, 12),
        (GameId::Blockfall, Difficulty::Normal, 34),
    ];
    for (game, difficulty, score) in pairs {
        store.save_if_higher(game, difficulty, score).unwrap();
    }
    store
        .connection()
        .unwrap()
        .execute(
            "INSERT INTO high_scores VALUES ('retired_game', 'normal', 99)",
            [],
        )
        .unwrap();
    let records = store.list().unwrap();
    assert_eq!(records.len(), pairs.len());
    for (game, difficulty, score) in pairs {
        assert!(records.contains(&ScoreRecord {
            game,
            difficulty,
            score
        }));
        assert_eq!(store.get(game, difficulty).unwrap(), Some(score));
    }
    let retired: i64 = store
        .connection()
        .unwrap()
        .query_row(
            "SELECT score FROM high_scores WHERE game_id = 'retired_game'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(retired, 99);
}

#[test]
fn independent_connections_serialize_concurrent_updates() {
    let directory = TestDirectory::new();
    let candidates = [0, 100, 200, 200];
    let stores: Vec<_> = candidates
        .iter()
        .map(|_| {
            let store = initialize(&directory.0).unwrap();
            store
                .connection()
                .unwrap()
                .busy_timeout(Duration::from_secs(5))
                .unwrap();
            store
        })
        .collect();
    let barrier = Arc::new(Barrier::new(candidates.len()));
    let threads: Vec<_> = stores
        .into_iter()
        .zip(candidates)
        .map(|(store, candidate)| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                let result = store
                    .save_if_higher(GameId::Snake, Difficulty::Normal, candidate)
                    .unwrap();
                (candidate, result)
            })
        })
        .collect();
    let results: Vec<_> = threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .collect();
    assert_eq!(
        results
            .iter()
            .filter(|(candidate, result)| *candidate == 200 && result.is_new_record)
            .count(),
        1
    );
    for (candidate, result) in results {
        assert!(result.best >= candidate);
        assert!(
            result
                .previous
                .is_none_or(|previous| result.best >= previous)
        );
    }
    let store = initialize(&directory.0).unwrap();
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(200)
    );
    assert_eq!(store.list().unwrap().len(), 1);
}

#[test]
fn failed_statement_and_failed_commit_leave_the_previous_record_intact() {
    let store = memory_store();
    store
        .save_if_higher(GameId::Snake, Difficulty::Normal, 10)
        .unwrap();
    store
        .connection()
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER reject_update BEFORE UPDATE ON high_scores
         BEGIN SELECT RAISE(ABORT, 'write rejected'); END;",
        )
        .unwrap();
    assert!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 20)
            .is_err()
    );
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(10)
    );
    store
        .connection()
        .unwrap()
        .execute_batch(
            "DROP TRIGGER reject_update;
         PRAGMA foreign_keys = ON;
         CREATE TABLE parent (id INTEGER PRIMARY KEY);
         CREATE TABLE child (id INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);
         CREATE TRIGGER reject_commit AFTER UPDATE ON high_scores
         BEGIN INSERT INTO child VALUES (123); END;",
        )
        .unwrap();
    assert!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 20)
            .is_err()
    );
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(10)
    );
    store
        .connection()
        .unwrap()
        .execute_batch("DROP TRIGGER reject_commit;")
        .unwrap();
    assert_eq!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 20)
            .unwrap(),
        SaveResult {
            previous: Some(10),
            best: 20,
            is_new_record: true
        }
    );
}

#[test]
fn locked_database_fails_without_changes_and_can_be_retried() {
    let directory = TestDirectory::new();
    let store = initialize(&directory.0).unwrap();
    store
        .save_if_higher(GameId::Snake, Difficulty::Normal, 10)
        .unwrap();
    let mut other = Connection::open(directory.0.join(DATABASE_NAME)).unwrap();
    let lock = other
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    assert!(matches!(
        store.save_if_higher(GameId::Snake, Difficulty::Normal, 20),
        Err(StorageError::Sqlite(_))
    ));
    lock.rollback().unwrap();
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(10)
    );
    assert_eq!(
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 20)
            .unwrap()
            .best,
        20
    );
}

#[test]
fn invalid_stored_scores_are_not_converted_or_overwritten() {
    let store = memory_store();
    store
        .connection()
        .unwrap()
        .execute_batch(
            "PRAGMA ignore_check_constraints = ON;
         INSERT INTO high_scores VALUES ('snake', 'normal', -1);
         PRAGMA ignore_check_constraints = OFF;",
        )
        .unwrap();
    assert!(matches!(
        store.get(GameId::Snake, Difficulty::Normal),
        Err(StorageError::InvalidData(_))
    ));
    assert!(matches!(store.list(), Err(StorageError::InvalidData(_))));
    assert!(matches!(
        store.save_if_higher(GameId::Snake, Difficulty::Normal, 10),
        Err(StorageError::InvalidData(_))
    ));
    let score: i64 = store
        .connection()
        .unwrap()
        .query_row("SELECT score FROM high_scores", [], |row| row.get(0))
        .unwrap();
    assert_eq!(score, -1);
}
