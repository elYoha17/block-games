use std::time::{Duration, Instant};

use rusqlite::Connection;

use super::{IpcState, RecordValue, Request, ScoreStorageStatus, StorageStatus};
use crate::console::ConsoleEffect;
use crate::game::{Difficulty, GameId};
use crate::games::snake::Snake;
use crate::input::Key;
use crate::runtime::Runtime;
use crate::storage::scores::ScoreStore;
use crate::storage::tests::TestDirectory;
use crate::storage::{ScoreAccess, initialize, test_store};

fn press(state: &mut IpcState, store: &ScoreStore, key: Key, now: Instant) {
    let view_id = state.snapshot.view_id.clone();
    for request in [
        Request::KeyDown {
            key,
            view_id: view_id.clone(),
        },
        Request::KeyUp { key, view_id },
    ] {
        let (_, effect) = state.dispatch_at(request, now);
        state.resolve_score(effect, Some(store));
    }
}

fn known(score: u32) -> RecordValue {
    RecordValue::Known { score }
}

#[test]
fn menu_and_selector_show_their_own_game_and_all_three_difficulties() {
    let store = test_store();
    for (game, difficulty, score) in [
        (GameId::Snake, Difficulty::Easy, 0),
        (GameId::Snake, Difficulty::Normal, 100),
        (GameId::Snake, Difficulty::Hard, 100),
        (GameId::Tank, Difficulty::Normal, 999),
    ] {
        store.save_if_higher(game, difficulty, score).unwrap();
    }
    let mut state = IpcState::new(Runtime::with_test_games(&[GameId::Snake, GameId::Tank]));
    state.load_records(&store);
    let now = Instant::now();
    assert_eq!(state.snapshot.storage_status, StorageStatus::Available);
    assert_eq!(state.snapshot.catalog[0].best_score, known(100));
    assert_eq!(
        state.snapshot.catalog[0].best_difficulty,
        Some(Difficulty::Hard)
    );
    assert_eq!(state.snapshot.catalog[1].best_score, known(999));
    assert_eq!(
        state.snapshot.catalog[1].best_difficulty,
        Some(Difficulty::Normal)
    );
    let levels = &state.snapshot.catalog[0].difficulties;
    assert_eq!(levels[0].best_score, known(0));
    assert_eq!(levels[1].best_score, known(100));
    assert_eq!(levels[2].best_score, known(100));
    assert_eq!(
        state.snapshot.catalog[1].difficulties[0].best_score,
        RecordValue::Missing
    );

    press(&mut state, &store, Key::Down, now);
    assert_eq!(state.snapshot.selected_game, Some(GameId::Tank));
    press(&mut state, &store, Key::Up, now);
    press(&mut state, &store, Key::Enter, now);
    assert_eq!(state.snapshot.selected_difficulty, Some(Difficulty::Normal));
    for (key, difficulty, score) in [
        (Some(Key::Up), Difficulty::Easy, 0),
        (None, Difficulty::Normal, 100),
        (Some(Key::Down), Difficulty::Hard, 100),
    ] {
        if let Some(key) = key {
            press(&mut state, &store, key, now);
        }
        assert_eq!(state.snapshot.selected_difficulty, Some(difficulty));
        press(&mut state, &store, Key::Enter, now);
        let session = state.snapshot.session.as_ref().unwrap();
        assert_eq!(session.game_id, GameId::Snake);
        assert_eq!(session.difficulty, difficulty);
        assert_eq!(session.best_score, known(score));
        assert_eq!(session.score, 0);
        press(&mut state, &store, Key::Escape, now);
        press(&mut state, &store, Key::Enter, now);
    }
}

#[test]
fn successful_save_refreshes_only_its_pair_and_replay_resets_current_score() {
    let store = test_store();
    store
        .save_if_higher(GameId::Snake, Difficulty::Normal, 50)
        .unwrap();
    let mut state = IpcState::default();
    state.load_records(&store);
    let now = Instant::now();
    press(&mut state, &store, Key::Enter, now);
    press(&mut state, &store, Key::Down, now);
    press(&mut state, &store, Key::Enter, now);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    press(&mut state, &store, Key::Left, now);
    let old_id = state.snapshot.session.as_ref().unwrap().session_id.clone();
    let request = Request::Advance {
        session_id: old_id.clone(),
        view_id: state.snapshot.view_id.clone(),
    };
    let (_, effect) = state.dispatch_at(request, now + Duration::from_millis(100));
    assert!(matches!(effect, ConsoleEffect::SaveScore { .. }));
    state.resolve_score(effect, Some(&store));
    assert_eq!(
        state.snapshot.session.as_ref().unwrap().best_score,
        known(285)
    );
    assert_eq!(state.snapshot.catalog[0].best_score, known(285));
    assert_eq!(
        state.snapshot.catalog[0].best_difficulty,
        Some(Difficulty::Hard)
    );
    assert_eq!(
        state.snapshot.catalog[0].difficulties[1].best_score,
        known(50)
    );
    assert_eq!(
        state.snapshot.catalog[0].difficulties[0].best_score,
        RecordValue::Missing
    );
    press(&mut state, &store, Key::Enter, now + Duration::from_secs(1));
    let replay = state.snapshot.session.as_ref().unwrap();
    assert_ne!(replay.session_id, old_id);
    assert_eq!(replay.difficulty, Difficulty::Hard);
    assert_eq!(replay.score, 0);
    assert_eq!(replay.best_score, known(285));
    assert_eq!(replay.score_storage_status, ScoreStorageStatus::Idle);
}

#[test]
fn cache_uses_the_committed_best_when_another_writer_has_a_higher_score() {
    let store = test_store();
    let mut state = IpcState::default();
    state.load_records(&store);
    store
        .save_if_higher(GameId::Snake, Difficulty::Hard, 500)
        .unwrap();
    let now = Instant::now();
    press(&mut state, &store, Key::Enter, now);
    press(&mut state, &store, Key::Down, now);
    press(&mut state, &store, Key::Enter, now);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    press(&mut state, &store, Key::Left, now);
    let request = Request::Advance {
        session_id: state.snapshot.session.as_ref().unwrap().session_id.clone(),
        view_id: state.snapshot.view_id.clone(),
    };
    let (_, effect) = state.dispatch_at(request, now + Duration::from_millis(100));
    state.resolve_score(effect, Some(&store));
    assert_eq!(state.snapshot.session.as_ref().unwrap().score, 285);
    assert_eq!(
        state.snapshot.session.as_ref().unwrap().best_score,
        known(500)
    );
    assert_eq!(state.snapshot.catalog[0].best_score, known(500));
    assert_eq!(
        state.snapshot.catalog[0].difficulties[1].best_score,
        RecordValue::Missing
    );
}

#[test]
fn restart_loads_persisted_records_without_resuming_a_session() {
    let directory = TestDirectory::new();
    {
        let store = initialize(&directory.0).unwrap();
        store
            .save_if_higher(GameId::Snake, Difficulty::Easy, 0)
            .unwrap();
        store
            .save_if_higher(GameId::Snake, Difficulty::Normal, 42)
            .unwrap();
        let mut state = IpcState::default();
        state.load_records(&store);
        assert_eq!(state.snapshot.catalog[0].best_score, known(42));
    }
    let store = initialize(&directory.0).unwrap();
    let mut restarted = IpcState::default();
    restarted.load_records(&store);
    assert!(restarted.snapshot.session.is_none());
    assert_eq!(restarted.snapshot.catalog[0].best_score, known(42));
    assert_eq!(
        restarted.snapshot.catalog[0].difficulties[0].best_score,
        known(0)
    );
    assert_eq!(
        restarted.snapshot.catalog[0].difficulties[1].best_score,
        known(42)
    );
    assert_eq!(
        restarted.snapshot.catalog[0].difficulties[2].best_score,
        RecordValue::Missing
    );
}

#[test]
fn read_failure_is_unavailable_and_does_not_block_navigation() {
    let directory = TestDirectory::new();
    let mut access = ScoreAccess::default();
    let store = access.open(&directory.0).unwrap();
    let connection = Connection::open(directory.0.join("block-games.sqlite3")).unwrap();
    connection
        .execute_batch(
            "PRAGMA ignore_check_constraints = ON;
         INSERT INTO high_scores VALUES ('snake', 'normal', -1);",
        )
        .unwrap();
    drop(connection);
    let mut state = IpcState::default();
    state.load_records(store);
    assert_eq!(state.snapshot.storage_status, StorageStatus::Unavailable);
    assert_eq!(
        state.snapshot.catalog[0].best_score,
        RecordValue::Unavailable
    );
    assert_eq!(state.snapshot.catalog[0].best_difficulty, None);
    assert!(
        state.snapshot.catalog[0]
            .difficulties
            .iter()
            .all(|level| level.best_score == RecordValue::Unavailable)
    );
    let now = Instant::now();
    press(&mut state, store, Key::Enter, now);
    press(&mut state, store, Key::Enter, now);
    assert_eq!(
        state.snapshot.session.as_ref().unwrap().best_score,
        RecordValue::Unavailable
    );
    let connection = Connection::open(directory.0.join("block-games.sqlite3")).unwrap();
    connection
        .execute(
            "UPDATE high_scores SET score = 17 WHERE game_id = 'snake' AND difficulty = 'normal'",
            [],
        )
        .unwrap();
    drop(connection);
    let view_id = state.snapshot.view_id.clone();
    let (_, effect) = state.dispatch_at(
        Request::KeyDown {
            key: Key::Retry,
            view_id,
        },
        now,
    );
    assert_eq!(effect, ConsoleEffect::RetryStorage);
    state.load_records(access.reopen(&directory.0).unwrap());
    assert_eq!(state.snapshot.storage_status, StorageStatus::Available);
    assert_eq!(
        state.snapshot.session.as_ref().unwrap().best_score,
        known(17)
    );
}
