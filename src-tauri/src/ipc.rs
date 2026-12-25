use std::collections::HashMap;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::console::{
    Choice, ConsoleEffect, ConsoleState, DialogKind, NavigationView, RecordStatus, WindowState,
};
use crate::game::{Difficulty, GameId, Outcome, Phase};
use crate::games::snake::Snake;
use crate::grid::{GRID_HEIGHT, GRID_WIDTH};
use crate::input::Key;
use crate::runtime::Runtime;
use crate::storage::scores::ScoreStore;

mod records;
use records::RecordCache;

#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    KeyDown {
        key: Key,
        view_id: String,
    },
    KeyUp {
        key: Key,
        view_id: String,
    },
    Advance {
        session_id: String,
        view_id: String,
    },
    WindowState {
        focused: bool,
        visible: bool,
        layout_usable: bool,
    },
    SuspendInput {},
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    code: &'static str,
    message: &'static str,
}

impl ApiError {
    pub fn internal() -> Self {
        Self {
            code: "INTERNAL_STATE_ERROR",
            message: "Impossible de lire l’état de la console.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    Menu,
    DifficultySelect,
    Game,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhaseName {
    Waiting,
    Running,
    Paused,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecordValue {
    Known { score: u32 },
    Missing,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DifficultyEntry {
    difficulty: Difficulty,
    label: &'static str,
    best_score: RecordValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    game_id: GameId,
    label: &'static str,
    difficulties: Vec<DifficultyEntry>,
    best_score: RecordValue,
    best_difficulty: Option<Difficulty>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GridSize {
    width: u16,
    height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CellKind {
    SnakeHead,
    SnakeBody,
    Food,
    PlayerTank,
    EnemyTank,
    PlayerProjectile,
    EnemyProjectile,
    FallingBlock,
    FixedBlock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RenderCell {
    x: i16,
    y: i16,
    kind: CellKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PiecePreview {
    piece_type: String,
    offsets: Vec<PreviewOffset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviewOffset {
    x: i16,
    y: i16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Hud {
    Snake,
    Tank {
        remaining_lives: u8,
        wave: u32,
    },
    Blockfall {
        cleared_lines: u32,
        next_piece: Option<PiecePreview>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoreStorageStatus {
    Idle,
    Pending,
    Saved,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    session_id: String,
    game_id: GameId,
    difficulty: Difficulty,
    phase: PhaseName,
    outcome: Option<Outcome>,
    score: u32,
    active_ticks: String,
    best_score: RecordValue,
    score_storage_status: ScoreStorageStatus,
    cells: Vec<RenderCell>,
    hud: Option<Hud>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DialogName {
    ExitApplication,
    Abandon,
    DiscardUnsaved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DialogSnapshot {
    kind: DialogName,
    choice: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageStatus {
    Available,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    revision: String,
    view_id: String,
    screen: Screen,
    selected_game: Option<GameId>,
    selected_difficulty: Option<Difficulty>,
    catalog: Vec<CatalogEntry>,
    grid: Option<GridSize>,
    session: Option<SessionSnapshot>,
    dialog: Option<DialogSnapshot>,
    storage_status: StorageStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Context {
    screen: Screen,
    session_id: Option<u64>,
    phase: Option<Phase>,
    dialog: Option<DialogKind>,
}

impl Context {
    fn of(console: &ConsoleState) -> Self {
        let session = console.session();
        let screen = if session.is_some() {
            Screen::Game
        } else if matches!(
            console.navigation().view(),
            NavigationView::Difficulty { .. }
        ) {
            Screen::DifficultySelect
        } else {
            Screen::Menu
        };
        Self {
            screen,
            session_id: session.map(|s| s.id()),
            phase: session.map(|s| s.phase()),
            dialog: console.dialog().map(|d| d.kind),
        }
    }
}

fn catalog_entry(game: GameId, records: &RecordCache) -> CatalogEntry {
    let label = match game {
        GameId::Snake => "SNAKE",
        GameId::Tank => "TANK",
        GameId::Blockfall => "BLOCKFALL",
    };
    let difficulties = [
        (Difficulty::Easy, "FACILE"),
        (Difficulty::Normal, "NORMAL"),
        (Difficulty::Hard, "DIFFICILE"),
    ]
    .into_iter()
    .map(|(difficulty, label)| DifficultyEntry {
        difficulty,
        label,
        best_score: records.value(game, difficulty),
    })
    .collect();
    let (best_score, best_difficulty) = records.best(game);
    CatalogEntry {
        game_id: game,
        label,
        difficulties,
        best_score,
        best_difficulty,
    }
}

fn project_snake(snake: &Snake) -> Vec<RenderCell> {
    let mut cells: Vec<_> = snake
        .body()
        .iter()
        .enumerate()
        .map(|(index, position)| RenderCell {
            x: position.x,
            y: position.y,
            kind: if index == 0 {
                CellKind::SnakeHead
            } else {
                CellKind::SnakeBody
            },
        })
        .collect();
    if let Some(food) = snake.food() {
        cells.push(RenderCell {
            x: food.x,
            y: food.y,
            kind: CellKind::Food,
        });
    }
    cells.sort_unstable_by_key(|cell| (cell.y, cell.x));
    cells
}

fn project(
    console: &ConsoleState,
    records: &RecordCache,
    context: Context,
    view_id: u64,
    revision: u64,
) -> Snapshot {
    let selected_difficulty = if context.screen == Screen::DifficultySelect {
        match console.navigation().view() {
            NavigationView::Difficulty { selected } => Some(selected),
            NavigationView::Menu => None,
        }
    } else {
        None
    };
    let session = console.session().map(|session| {
        let (phase, outcome) = match session.phase() {
            Phase::Waiting => (PhaseName::Waiting, None),
            Phase::Running => (PhaseName::Running, None),
            Phase::Paused => (PhaseName::Paused, None),
            Phase::Finished(outcome) => (PhaseName::Finished, Some(outcome)),
        };
        let score_storage_status = match session.record_status() {
            None => ScoreStorageStatus::Idle,
            Some(RecordStatus::Pending) => ScoreStorageStatus::Pending,
            Some(RecordStatus::Saved) => ScoreStorageStatus::Saved,
            Some(RecordStatus::Failed) => ScoreStorageStatus::Failed,
        };
        SessionSnapshot {
            session_id: session.id().to_string(),
            game_id: session.game(),
            difficulty: session.difficulty(),
            phase,
            outcome,
            score: session.score().value(),
            active_ticks: session.active_ticks().to_string(),
            best_score: records.value(session.game(), session.difficulty()),
            score_storage_status,
            cells: session.snake().map_or_else(Vec::new, project_snake),
            hud: session.snake().map(|_| Hud::Snake),
        }
    });
    let dialog = console.dialog().map(|dialog| DialogSnapshot {
        kind: match dialog.kind {
            DialogKind::ExitApplication => DialogName::ExitApplication,
            DialogKind::Abandon => DialogName::Abandon,
            DialogKind::DiscardUnsaved(_) => DialogName::DiscardUnsaved,
        },
        choice: match dialog.choice {
            Choice::No => "no",
            Choice::Yes => "yes",
        },
    });
    Snapshot {
        revision: revision.to_string(),
        view_id: view_id.to_string(),
        screen: context.screen,
        selected_game: console.navigation().selected_game(),
        selected_difficulty,
        catalog: console
            .navigation()
            .catalog()
            .games()
            .iter()
            .copied()
            .map(|game| catalog_entry(game, records))
            .collect(),
        grid: Some(GridSize {
            width: GRID_WIDTH,
            height: GRID_HEIGHT,
        }),
        session,
        dialog,
        storage_status: records.status(),
    }
}

#[derive(Debug)]
pub struct IpcState {
    runtime: Runtime,
    records: RecordCache,
    held_keys: HashMap<Key, String>,
    context: Context,
    view_id: u64,
    revision: u64,
    snapshot: Snapshot,
}

impl Default for IpcState {
    fn default() -> Self {
        Self::new(Runtime::default())
    }
}

impl IpcState {
    fn new(runtime: Runtime) -> Self {
        let context = Context::of(runtime.console());
        let records = RecordCache::default();
        let snapshot = project(runtime.console(), &records, context, 1, 0);
        Self {
            runtime,
            records,
            held_keys: HashMap::new(),
            context,
            view_id: 1,
            revision: 0,
            snapshot,
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.clone()
    }

    pub(crate) fn load_records(&mut self, scores: &ScoreStore) {
        self.records = RecordCache::load(scores);
        self.refresh();
    }

    pub(crate) fn storage_unavailable(&self) -> bool {
        self.records.status() == StorageStatus::Unavailable
    }

    pub(crate) fn has_failed_score(&self) -> bool {
        self.runtime
            .console()
            .session()
            .is_some_and(|session| session.record_status() == Some(RecordStatus::Failed))
    }

    pub fn is_key_held(&self, key: Key) -> bool {
        self.held_keys.get(&key) == Some(&self.snapshot.view_id)
    }

    pub fn dispatch(&mut self, request: Request) -> (Snapshot, ConsoleEffect) {
        self.dispatch_at(request, Instant::now())
    }

    fn dispatch_at(&mut self, request: Request, now: Instant) -> (Snapshot, ConsoleEffect) {
        let game_tick = ConsoleState::advance_game_tick;
        let effect = match request {
            Request::KeyDown { key, view_id }
                if view_id == self.snapshot.view_id && !self.held_keys.contains_key(&key) =>
            {
                let retry_storage = key == Key::Retry
                    && self.storage_unavailable()
                    && self.snapshot.dialog.is_none()
                    && self
                        .snapshot
                        .session
                        .as_ref()
                        .is_none_or(|session| session.phase == PhaseName::Waiting);
                let effect = if retry_storage {
                    ConsoleEffect::RetryStorage
                } else {
                    self.runtime.handle_key_at(key, now, game_tick)
                };
                self.held_keys.insert(key, view_id);
                effect
            }
            Request::KeyUp { key, view_id } if self.held_keys.get(&key) == Some(&view_id) => {
                let was_current = self.is_key_held(key);
                let effect = if was_current {
                    self.runtime.advance_at(now, game_tick)
                } else {
                    ConsoleEffect::None
                };
                self.held_keys.remove(&key);
                effect
            }
            Request::Advance {
                session_id,
                view_id,
            } if self.runtime.console().can_advance()
                && view_id == self.snapshot.view_id
                && self
                    .snapshot
                    .session
                    .as_ref()
                    .is_some_and(|s| s.session_id == session_id) =>
            {
                self.runtime.advance_at(now, game_tick)
            }
            Request::WindowState {
                focused,
                visible,
                layout_usable,
            } => {
                if !focused || !visible || !layout_usable {
                    self.held_keys.clear();
                }
                self.runtime.set_window_state_at(
                    WindowState {
                        focused,
                        visible,
                        layout_usable,
                    },
                    now,
                )
            }
            Request::SuspendInput {} => {
                self.held_keys.clear();
                self.runtime.suspend_input();
                ConsoleEffect::None
            }
            _ => ConsoleEffect::None,
        };
        self.refresh();
        (self.snapshot(), effect)
    }

    pub(crate) fn resolve_score(&mut self, effect: ConsoleEffect, scores: Option<&ScoreStore>) {
        let ConsoleEffect::SaveScore {
            session_id,
            game,
            difficulty,
            score,
        } = effect
        else {
            return;
        };
        let matches_pending = self.runtime.console().session().is_some_and(|session| {
            session.id() == session_id
                && matches!(session.phase(), Phase::Finished(_))
                && session.record_status() == Some(RecordStatus::Pending)
                && session.game() == game
                && session.difficulty() == difficulty
                && session.score().value() == score
        });
        if !matches_pending {
            return;
        }
        let saved = match scores {
            Some(store) => match store.save_if_higher(game, difficulty, score) {
                Ok(result) => {
                    self.records.update(game, difficulty, result.best);
                    true
                }
                Err(error) => {
                    eprintln!("Failed to save score for session {session_id}: {error}");
                    false
                }
            },
            None => {
                eprintln!("Cannot save score for session {session_id}: storage unavailable");
                false
            }
        };
        self.runtime.record_result(session_id, saved);
        self.refresh();
    }

    fn refresh(&mut self) {
        let context = Context::of(self.runtime.console());
        if context != self.context {
            // Keep the original view for held keys until their physical release.
            // They cannot act in the new view.
            self.view_id = self.view_id.saturating_add(1);
            self.context = context;
        }
        let candidate = project(
            self.runtime.console(),
            &self.records,
            context,
            self.view_id,
            self.revision,
        );
        if candidate != self.snapshot {
            self.revision = self.revision.saturating_add(1);
            self.snapshot = project(
                self.runtime.console(),
                &self.records,
                context,
                self.view_id,
                self.revision,
            );
        }
    }
}

#[cfg(test)]
mod score_tests;

#[cfg(test)]
mod record_tests;

#[cfg(test)]
mod tests {
    use super::{CellKind, Context, Hud, IpcState, PhaseName, Request, Screen, project};
    use crate::console::ConsoleState;
    use crate::game::{GameId, Outcome};
    use crate::input::Key;
    use crate::runtime::Runtime;

    fn state() -> IpcState {
        IpcState::new(Runtime::with_test_games(&[GameId::Snake, GameId::Tank]))
    }

    fn key(state: &mut IpcState, key: Key) {
        let view_id = state.snapshot.view_id.clone();
        state.dispatch(Request::KeyDown {
            key,
            view_id: view_id.clone(),
        });
        state.dispatch(Request::KeyUp { key, view_id });
    }

    #[test]
    fn production_catalog_exposes_only_snake() {
        let snapshot = IpcState::default().snapshot();
        assert_eq!(snapshot.selected_game, Some(GameId::Snake));
        assert_eq!(snapshot.catalog.len(), 1);
        assert_eq!(snapshot.catalog[0].game_id, GameId::Snake);
        assert_eq!(snapshot.catalog[0].difficulties.len(), 3);
    }

    #[test]
    fn snake_projection_tracks_positions_and_keeps_the_board_on_pause_and_finish() {
        let mut console = ConsoleState::default();
        console.handle_key(Key::Enter);
        console.handle_key(Key::Enter);
        let snapshot = |console: &ConsoleState| {
            project(
                console,
                &super::RecordCache::default(),
                Context::of(console),
                1,
                0,
            )
        };
        let waiting = snapshot(&console).session.unwrap();
        assert_eq!(waiting.phase, PhaseName::Waiting);
        assert_eq!(waiting.hud, Some(Hud::Snake));
        assert_eq!(waiting.cells.len(), 4);
        assert!(
            waiting
                .cells
                .iter()
                .any(|c| (c.x, c.y, c.kind) == (6, 12, CellKind::SnakeHead))
        );
        for x in [4, 5] {
            assert!(
                waiting
                    .cells
                    .iter()
                    .any(|c| (c.x, c.y, c.kind) == (x, 12, CellKind::SnakeBody))
            );
        }
        assert_eq!(
            waiting
                .cells
                .iter()
                .filter(|c| c.kind == CellKind::Food)
                .count(),
            1
        );
        assert!(
            waiting
                .cells
                .windows(2)
                .all(|pair| (pair[0].y, pair[0].x) < (pair[1].y, pair[1].x))
        );

        console.handle_key(Key::Right);
        for _ in 0..6 {
            console.advance_game_tick();
        }
        let running = snapshot(&console).session.unwrap();
        assert!(
            running
                .cells
                .iter()
                .any(|c| (c.x, c.y, c.kind) == (7, 12, CellKind::SnakeHead))
        );
        console.handle_key(Key::Pause);
        let paused = snapshot(&console).session.unwrap();
        assert_eq!(paused.phase, PhaseName::Paused);
        assert_eq!(paused.cells, running.cells);
        console.handle_key(Key::Pause);
        console.finish(Outcome::Lost);
        let finished = snapshot(&console).session.unwrap();
        assert_eq!(finished.phase, PhaseName::Finished);
        assert_eq!(finished.outcome, Some(Outcome::Lost));
        assert_eq!(finished.cells, running.cells);
        assert_eq!(finished.score, console.session().unwrap().score().value());
    }

    #[test]
    fn held_enter_cannot_confirm_the_next_view() {
        let mut state = state();
        let menu = state.snapshot();
        state.dispatch(Request::KeyDown {
            key: Key::Enter,
            view_id: menu.view_id.clone(),
        });
        let selector = state.snapshot();
        assert_eq!(selector.screen, Screen::DifficultySelect);
        assert!(!state.is_key_held(Key::Enter));
        state.dispatch(Request::KeyDown {
            key: Key::Enter,
            view_id: selector.view_id.clone(),
        });
        assert_eq!(state.snapshot(), selector);
        state.dispatch(Request::KeyUp {
            key: Key::Enter,
            view_id: menu.view_id,
        });
        key(&mut state, Key::Enter);
        assert_eq!(state.snapshot().screen, Screen::Game);
    }

    #[test]
    fn repeated_key_down_requires_a_matching_release() {
        let mut state = IpcState::new(Runtime::with_test_games(&[
            GameId::Snake,
            GameId::Tank,
            GameId::Blockfall,
        ]));
        let view_id = state.snapshot().view_id;
        for _ in 0..2 {
            state.dispatch(Request::KeyDown {
                key: Key::Down,
                view_id: view_id.clone(),
            });
        }
        assert_eq!(state.snapshot().selected_game, Some(GameId::Tank));
        state.dispatch(Request::KeyUp {
            key: Key::Down,
            view_id: "old".into(),
        });
        assert!(state.is_key_held(Key::Down));
        state.dispatch(Request::KeyUp {
            key: Key::Down,
            view_id: view_id.clone(),
        });
        assert!(!state.is_key_held(Key::Down));
        key(&mut state, Key::Down);
        assert_eq!(state.snapshot().selected_game, Some(GameId::Blockfall));
    }

    #[test]
    fn stale_views_cannot_navigate_or_create_sessions() {
        let mut state = state();
        let menu = state.snapshot();
        key(&mut state, Key::Down);
        assert_eq!(state.snapshot.view_id, menu.view_id);
        assert_ne!(state.snapshot.revision, menu.revision);
        key(&mut state, Key::Enter);
        assert_eq!(state.snapshot.screen, Screen::DifficultySelect);
        assert!(state.snapshot.session.is_none());
        let selector = state.snapshot();
        state.dispatch(Request::KeyDown {
            key: Key::Enter,
            view_id: menu.view_id,
        });
        assert_eq!(state.snapshot, selector);
        key(&mut state, Key::Enter);
        assert_eq!(state.snapshot.screen, Screen::Game);
        assert!(state.snapshot.session.is_some());
        assert_ne!(state.snapshot.view_id, selector.view_id);
        state.dispatch(Request::KeyDown {
            key: Key::Escape,
            view_id: selector.view_id,
        });
        assert_eq!(state.snapshot.screen, Screen::Game);
    }

    #[test]
    fn stale_session_and_view_do_not_advance_or_pause() {
        let mut state = state();
        key(&mut state, Key::Enter);
        key(&mut state, Key::Enter);
        key(&mut state, Key::Right);
        assert_eq!(
            state.snapshot.session.as_ref().unwrap().phase,
            super::PhaseName::Running
        );
        let running = state.snapshot();
        state.dispatch(Request::Advance {
            session_id: "wrong".into(),
            view_id: running.view_id.clone(),
        });
        state.dispatch(Request::Advance {
            session_id: running.session.as_ref().unwrap().session_id.clone(),
            view_id: "wrong".into(),
        });
        state.dispatch(Request::KeyDown {
            key: Key::Pause,
            view_id: "wrong".into(),
        });
        assert_eq!(state.snapshot, running);
        key(&mut state, Key::Pause);
        assert_ne!(state.snapshot.view_id, running.view_id);
    }

    #[test]
    fn requests_reject_scores_durations_and_unknown_keys() {
        for json in [
            r#"{"kind":"key_down","key":"enter","viewId":"1","score":999}"#,
            r#"{"kind":"advance","sessionId":"1","viewId":"1","duration":800}"#,
            r#"{"kind":"key_down","key":"unknown","viewId":"1"}"#,
            r#"{"kind":"suspend_input","score":999}"#,
        ] {
            assert!(serde_json::from_str::<Request>(json).is_err());
        }
        assert!(
            serde_json::from_str::<Request>(
                r#"{"kind":"window_state","focused":true,"visible":true,"layoutUsable":false}"#
            )
            .is_ok()
        );
    }

    #[test]
    fn snapshot_exposes_the_shared_grid_dimensions() {
        let snapshot = serde_json::to_value(IpcState::default().snapshot()).unwrap();
        assert_eq!(snapshot["grid"]["width"], 12);
        assert_eq!(snapshot["grid"]["height"], 24);
    }

    #[test]
    fn suspension_invalidates_running_view_and_never_resumes_automatically() {
        let mut state = state();
        key(&mut state, Key::Enter);
        key(&mut state, Key::Enter);
        key(&mut state, Key::Right);
        assert_eq!(
            state.snapshot.session.as_ref().unwrap().phase,
            super::PhaseName::Running
        );
        let running = state.snapshot();
        state.dispatch(Request::SuspendInput {});
        assert_ne!(state.snapshot.view_id, running.view_id);
        let paused = state.snapshot();
        state.dispatch(Request::KeyDown {
            key: Key::Pause,
            view_id: running.view_id,
        });
        assert_eq!(state.snapshot, paused);
        state.dispatch(Request::WindowState {
            focused: true,
            visible: true,
            layout_usable: true,
        });
        assert_eq!(state.snapshot, paused);
    }

    #[test]
    fn c10_focus_loss_clears_held_keys_and_requires_manual_resume() {
        let mut state = state();
        key(&mut state, Key::Enter);
        key(&mut state, Key::Enter);
        let waiting = state.snapshot();
        key(&mut state, Key::Left);
        assert_eq!(
            state.snapshot().session.as_ref().unwrap().phase,
            super::PhaseName::Waiting
        );
        assert_eq!(state.snapshot().view_id, waiting.view_id);
        key(&mut state, Key::Right);
        let running = state.snapshot();
        state.dispatch(Request::KeyDown {
            key: Key::Up,
            view_id: running.view_id.clone(),
        });
        assert!(state.is_key_held(Key::Up));
        state.dispatch(Request::WindowState {
            focused: false,
            visible: true,
            layout_usable: true,
        });
        assert!(!state.is_key_held(Key::Up));
        let paused = state.snapshot();
        assert_eq!(
            paused.session.as_ref().unwrap().phase,
            super::PhaseName::Paused
        );
        state.dispatch(Request::KeyUp {
            key: Key::Up,
            view_id: running.view_id,
        });
        state.dispatch(Request::WindowState {
            focused: true,
            visible: true,
            layout_usable: true,
        });
        assert_eq!(state.snapshot(), paused);
        key(&mut state, Key::Pause);
        assert_eq!(
            state.snapshot().session.as_ref().unwrap().phase,
            super::PhaseName::Running
        );
    }
}
