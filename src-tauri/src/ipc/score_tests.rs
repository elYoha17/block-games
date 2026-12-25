use std::time::{Duration, Instant};

use rand::{SeedableRng, rngs::StdRng};
use rusqlite::Connection;

use super::{IpcState, PhaseName, Request, ScoreStorageStatus};
use crate::console::ConsoleEffect;
use crate::game::{Difficulty, GameId, Outcome};
use crate::games::snake::Snake;
use crate::input::Key;
use crate::storage::{ScoreAccess, scores::ScoreStore, test_store, tests::TestDirectory};

#[test]
fn unavailable_storage_can_be_reopened_from_safe_views() {
    let directory = TestDirectory::new();
    let data = directory.0.join("app-data");
    std::fs::write(&data, b"blocked").unwrap();
    let mut access = ScoreAccess::default();
    assert!(access.open(&data).is_none());
    let store = test_store();
    let mut state = IpcState::default();
    let now = Instant::now();
    assert_eq!(
        key(&mut state, &store, Key::Retry, now),
        ConsoleEffect::RetryStorage
    );
    key(&mut state, &store, Key::Enter, now);
    assert_eq!(
        key(&mut state, &store, Key::Retry, now),
        ConsoleEffect::RetryStorage
    );
    key(&mut state, &store, Key::Enter, now);
    assert_eq!(
        key(&mut state, &store, Key::Retry, now),
        ConsoleEffect::RetryStorage
    );
    key(&mut state, &store, Key::Right, now);
    assert_eq!(
        key(&mut state, &store, Key::Retry, now),
        ConsoleEffect::None
    );
    std::fs::rename(&data, directory.0.join("blocked-file")).unwrap();
    let recovered = access.reopen(&data).unwrap();
    recovered
        .save_if_higher(GameId::Snake, Difficulty::Normal, 42)
        .unwrap();
    state.load_records(recovered);
    assert!(!state.storage_unavailable());
    assert_eq!(
        state.snapshot.catalog[0].difficulties[1].best_score,
        super::RecordValue::Known { score: 42 }
    );
}

#[test]
fn locked_database_retry_preserves_the_previous_best() {
    let directory = TestDirectory::new();
    let mut access = ScoreAccess::default();
    let store = access.open(&directory.0).unwrap();
    store
        .save_if_higher(GameId::Snake, Difficulty::Hard, 500)
        .unwrap();
    let mut state = IpcState::default();
    state.load_records(store);
    let now = Instant::now();
    select_snake(&mut state, store, now, true);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    key(&mut state, store, Key::Left, now);
    let lock = Connection::open(directory.0.join("block-games.sqlite3")).unwrap();
    lock.execute_batch("BEGIN IMMEDIATE").unwrap();
    let request = advance_request(&state);
    let effect = send(
        &mut state,
        Some(store),
        request,
        now + Duration::from_millis(100),
    );
    assert_eq!(
        state
            .snapshot
            .session
            .as_ref()
            .unwrap()
            .score_storage_status,
        ScoreStorageStatus::Failed
    );
    lock.execute_batch("ROLLBACK").unwrap();
    let store = access.reopen(&directory.0).unwrap();
    assert_eq!(
        key(&mut state, store, Key::Retry, now + Duration::from_secs(1)),
        effect
    );
    assert_eq!(
        state
            .snapshot
            .session
            .as_ref()
            .unwrap()
            .score_storage_status,
        ScoreStorageStatus::Saved
    );
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Hard).unwrap(),
        Some(500)
    );
}

fn send(
    state: &mut IpcState,
    store: Option<&ScoreStore>,
    request: Request,
    now: Instant,
) -> ConsoleEffect {
    let (_, effect) = state.dispatch_at(request, now);
    state.resolve_score(effect, store);
    effect
}

fn key(state: &mut IpcState, store: &ScoreStore, key: Key, now: Instant) -> ConsoleEffect {
    let view_id = state.snapshot.view_id.clone();
    let effect = send(
        state,
        Some(store),
        Request::KeyDown {
            key,
            view_id: view_id.clone(),
        },
        now,
    );
    let release = send(state, Some(store), Request::KeyUp { key, view_id }, now);
    assert_eq!(release, ConsoleEffect::None);
    effect
}

fn advance_request(state: &IpcState) -> Request {
    Request::Advance {
        session_id: state.snapshot.session.as_ref().unwrap().session_id.clone(),
        view_id: state.snapshot.view_id.clone(),
    }
}

fn select_snake(state: &mut IpcState, store: &ScoreStore, now: Instant, hard: bool) {
    assert_eq!(key(state, store, Key::Enter, now), ConsoleEffect::None);
    if hard {
        assert_eq!(key(state, store, Key::Down, now), ConsoleEffect::None);
    }
    assert_eq!(key(state, store, Key::Enter, now), ConsoleEffect::None);
    assert_eq!(
        state.snapshot.session.as_ref().unwrap().phase,
        PhaseName::Waiting
    );
}

#[test]
fn loss_saves_once_from_each_dispatch_path_that_can_finish_a_tick() {
    for finish_request in ["advance", "keydown", "keyup", "window"] {
        let store = test_store();
        let mut state = IpcState::default();
        let now = Instant::now();
        select_snake(&mut state, &store, now, false);
        state
            .runtime
            .console_mut()
            .set_test_snake(Snake::with_difficulty_and_rng(
                Difficulty::Normal,
                &mut StdRng::seed_from_u64(42),
            ));
        assert_eq!(
            key(&mut state, &store, Key::Right, now),
            ConsoleEffect::None
        );
        let view_id = state.snapshot.view_id.clone();
        assert_eq!(
            send(
                &mut state,
                Some(&store),
                Request::KeyDown {
                    key: Key::Right,
                    view_id: view_id.clone(),
                },
                now
            ),
            ConsoleEffect::None
        );
        for elapsed in [150, 300, 450, 600, 750] {
            let request = advance_request(&state);
            assert_eq!(
                send(
                    &mut state,
                    Some(&store),
                    request,
                    now + Duration::from_millis(elapsed)
                ),
                ConsoleEffect::None
            );
            assert_eq!(store.get(GameId::Snake, Difficulty::Normal).unwrap(), None);
        }
        let request = match finish_request {
            "advance" => advance_request(&state),
            "keydown" => Request::KeyDown {
                key: Key::Pause,
                view_id,
            },
            "keyup" => Request::KeyUp {
                key: Key::Right,
                view_id,
            },
            "window" => Request::WindowState {
                focused: false,
                visible: true,
                layout_usable: true,
            },
            _ => unreachable!(),
        };
        let effect = send(
            &mut state,
            Some(&store),
            request,
            now + Duration::from_millis(900),
        );
        let session = state.snapshot.session.as_ref().unwrap();
        assert_eq!(session.outcome, Some(Outcome::Lost), "{finish_request}");
        assert_eq!(session.score_storage_status, ScoreStorageStatus::Saved);
        assert!(
            matches!(effect, ConsoleEffect::SaveScore { game: GameId::Snake, difficulty: Difficulty::Normal, score, .. } if score == session.score)
        );
        assert_eq!(
            store.get(GameId::Snake, Difficulty::Normal).unwrap(),
            Some(session.score)
        );
        let other_store = test_store();
        state.resolve_score(effect, Some(&other_store));
        assert_eq!(
            other_store.get(GameId::Snake, Difficulty::Normal).unwrap(),
            None
        );
        let request = advance_request(&state);
        assert_eq!(
            send(
                &mut state,
                Some(&store),
                request,
                now + Duration::from_secs(2)
            ),
            ConsoleEffect::None
        );
    }
}

#[test]
fn victory_saves_the_final_score_for_the_selected_difficulty() {
    let store = test_store();
    let mut state = IpcState::default();
    let now = Instant::now();
    select_snake(&mut state, &store, now, true);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    assert_eq!(key(&mut state, &store, Key::Left, now), ConsoleEffect::None);
    assert_eq!(store.get(GameId::Snake, Difficulty::Hard).unwrap(), None);
    let request = advance_request(&state);
    let effect = send(
        &mut state,
        Some(&store),
        request,
        now + Duration::from_millis(100),
    );
    let session = state.snapshot.session.as_ref().unwrap();
    assert_eq!(session.outcome, Some(Outcome::Won));
    assert_eq!(session.score, 285);
    assert_eq!(session.score_storage_status, ScoreStorageStatus::Saved);
    assert!(matches!(
        effect,
        ConsoleEffect::SaveScore {
            difficulty: Difficulty::Hard,
            score: 285,
            ..
        }
    ));
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Hard).unwrap(),
        Some(285)
    );
    assert_eq!(store.get(GameId::Snake, Difficulty::Normal).unwrap(), None);
}

#[test]
fn abandoning_a_high_score_and_render_updates_never_save() {
    let store = test_store();
    store
        .save_if_higher(GameId::Snake, Difficulty::Normal, 25)
        .unwrap();
    let mut state = IpcState::default();
    let now = Instant::now();
    select_snake(&mut state, &store, now, false);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Normal));
    assert_eq!(key(&mut state, &store, Key::Left, now), ConsoleEffect::None);
    assert_eq!(state.snapshot.session.as_ref().unwrap().score, 284);
    for _ in 0..3 {
        assert_eq!(state.snapshot().session.as_ref().unwrap().score, 284);
        assert_eq!(
            store.get(GameId::Snake, Difficulty::Normal).unwrap(),
            Some(25)
        );
    }
    assert_eq!(
        key(&mut state, &store, Key::Escape, now),
        ConsoleEffect::None
    );
    assert_eq!(
        key(&mut state, &store, Key::Right, now),
        ConsoleEffect::None
    );
    assert_eq!(
        key(&mut state, &store, Key::Enter, now),
        ConsoleEffect::None
    );
    assert!(state.snapshot.session.is_none());
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Normal).unwrap(),
        Some(25)
    );
}

#[test]
fn failed_save_is_not_reported_as_saved_and_retry_uses_the_same_identity() {
    let store = test_store();
    let mut state = IpcState::default();
    let now = Instant::now();
    select_snake(&mut state, &store, now, true);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    key(&mut state, &store, Key::Left, now);
    let request = advance_request(&state);
    let effect = send(&mut state, None, request, now + Duration::from_millis(100));
    assert_eq!(
        state
            .snapshot
            .session
            .as_ref()
            .unwrap()
            .score_storage_status,
        ScoreStorageStatus::Failed
    );
    assert_eq!(store.get(GameId::Snake, Difficulty::Hard).unwrap(), None);
    let retry = key(&mut state, &store, Key::Retry, now + Duration::from_secs(1));
    assert_eq!(retry, effect);
    assert_eq!(
        state
            .snapshot
            .session
            .as_ref()
            .unwrap()
            .score_storage_status,
        ScoreStorageStatus::Saved
    );
    assert_eq!(
        store.get(GameId::Snake, Difficulty::Hard).unwrap(),
        Some(285)
    );
    assert_eq!(
        key(&mut state, &store, Key::Retry, now + Duration::from_secs(2)),
        ConsoleEffect::None
    );
}

#[test]
fn only_the_pending_sessions_exact_result_can_be_saved() {
    let store = test_store();
    let mut state = IpcState::default();
    let now = Instant::now();
    select_snake(&mut state, &store, now, true);
    state
        .runtime
        .console_mut()
        .set_test_snake(Snake::almost_won_for_test(Difficulty::Hard));
    key(&mut state, &store, Key::Left, now);
    let request = advance_request(&state);
    let (_, effect) = state.dispatch_at(request, now + Duration::from_millis(100));
    let ConsoleEffect::SaveScore {
        session_id,
        game,
        difficulty,
        score,
    } = effect
    else {
        panic!("Expected a pending score");
    };
    for altered in [
        ConsoleEffect::SaveScore {
            session_id: session_id + 1,
            game,
            difficulty,
            score,
        },
        ConsoleEffect::SaveScore {
            session_id,
            game: GameId::Tank,
            difficulty,
            score,
        },
        ConsoleEffect::SaveScore {
            session_id,
            game,
            difficulty: Difficulty::Easy,
            score,
        },
        ConsoleEffect::SaveScore {
            session_id,
            game,
            difficulty,
            score: score + 1,
        },
    ] {
        state.resolve_score(altered, Some(&store));
        assert!(store.list().unwrap().is_empty());
        assert_eq!(
            state
                .snapshot
                .session
                .as_ref()
                .unwrap()
                .score_storage_status,
            ScoreStorageStatus::Pending
        );
    }
    state.resolve_score(effect, Some(&store));
    assert_eq!(store.get(game, difficulty).unwrap(), Some(score));
}
