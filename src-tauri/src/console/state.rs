use super::dialog::{DialogAction, DialogKind, ExitAction};
use super::{Dialog, Navigation, NavigationEffect, RecordStatus, Session};
use crate::game::{Difficulty, GameId, Outcome, Phase};
use crate::games::snake::MovementResult;
use crate::input::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowState {
    pub focused: bool,
    pub visible: bool,
    pub layout_usable: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            focused: true,
            visible: true,
            layout_usable: true,
        }
    }
}

impl WindowState {
    pub fn usable(self) -> bool {
        self.focused && self.visible && self.layout_usable
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleEffect {
    None,
    CloseApplication,
    RetryStorage,
    SaveScore {
        session_id: u64,
        game: GameId,
        difficulty: Difficulty,
        score: u32,
    },
}

#[derive(Debug, Clone)]
pub struct ConsoleState {
    navigation: Navigation,
    session: Option<Session>,
    dialog: Option<Dialog>,
    window: WindowState,
    next_session_id: u64,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self::new(Navigation::default())
    }
}

impl ConsoleState {
    #[cfg(test)]
    pub(crate) fn with_test_games(games: &[GameId]) -> Self {
        Self::new(Navigation::new(super::Catalog::from_available(games)))
    }

    fn new(navigation: Navigation) -> Self {
        Self {
            navigation,
            session: None,
            dialog: None,
            window: WindowState::default(),
            next_session_id: 1,
        }
    }

    pub fn navigation(&self) -> &Navigation {
        &self.navigation
    }
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn set_test_snake(&mut self, snake: crate::games::snake::Snake) {
        self.session.as_mut().unwrap().set_test_snake(snake);
    }
    pub fn dialog(&self) -> Option<&Dialog> {
        self.dialog.as_ref()
    }

    pub fn can_advance(&self) -> bool {
        self.window.usable()
            && self.dialog.is_none()
            && self
                .session
                .as_ref()
                .is_some_and(|session| session.phase() == Phase::Running)
    }

    pub(crate) fn advance_tick(&mut self) -> bool {
        if self.can_advance()
            && let Some(session) = &mut self.session
        {
            session.advance_tick();
            return true;
        }
        false
    }

    pub(crate) fn advance_game_tick(&mut self) -> ConsoleEffect {
        if !self.can_advance() {
            return ConsoleEffect::None;
        }
        let result = self.session.as_mut().and_then(Session::advance_game_tick);
        match result {
            Some(MovementResult::Collision) => self.finish(Outcome::Lost),
            Some(MovementResult::Won) => self.finish(Outcome::Won),
            _ => ConsoleEffect::None,
        }
    }

    pub fn set_window_state(&mut self, window: WindowState) {
        self.window = window;
        if !window.usable() {
            if let Some(session) = &mut self.session
                && session.phase() == Phase::Running
            {
                session.set_phase(Phase::Paused);
            }
            if let Some(dialog) = &mut self.dialog {
                dialog.resume_on_cancel = false;
            }
        }
    }

    pub fn suspend_input(&mut self) {
        if let Some(session) = &mut self.session
            && session.phase() == Phase::Running
        {
            session.set_phase(Phase::Paused);
        }
        if let Some(dialog) = &mut self.dialog {
            dialog.resume_on_cancel = false;
        }
    }

    #[cfg(test)]
    pub fn start_game(&mut self) -> bool {
        if !self.window.usable() || self.dialog.is_some() {
            return false;
        }
        if let Some(session) = &mut self.session
            && session.phase() == Phase::Waiting
        {
            session.set_phase(Phase::Running);
            return true;
        }
        false
    }

    #[cfg(test)]
    pub fn add_score(&mut self, points: u32) {
        if self.can_advance()
            && let Some(session) = &mut self.session
        {
            session.add_score(points);
        }
    }

    pub fn finish(&mut self, outcome: Outcome) -> ConsoleEffect {
        if !self.can_advance() {
            return ConsoleEffect::None;
        }
        if let Some(session) = &mut self.session {
            session.set_phase(Phase::Finished(outcome));
            session.set_record_status(RecordStatus::Pending);
            return Self::save_effect(session);
        }
        ConsoleEffect::None
    }

    pub fn record_result(&mut self, session_id: u64, saved: bool) {
        if let Some(session) = &mut self.session
            && session.id() == session_id
            && session.record_status() == Some(RecordStatus::Pending)
        {
            session.set_record_status(if saved {
                RecordStatus::Saved
            } else {
                RecordStatus::Failed
            });
        }
    }

    pub fn handle_key(&mut self, key: Key) -> ConsoleEffect {
        if self.dialog.is_some() {
            return self.handle_dialog_key(key);
        }
        if let Some(session) = &self.session {
            return self.handle_session_key(key, session.phase());
        }
        match self.navigation.handle_key(key) {
            NavigationEffect::None => {}
            NavigationEffect::RequestExit => {
                self.dialog = Some(Dialog::new(DialogKind::ExitApplication, false))
            }
            NavigationEffect::Start { game, difficulty } => self.create_session(game, difficulty),
        }
        ConsoleEffect::None
    }

    fn create_session(&mut self, game: GameId, difficulty: Difficulty) {
        if self.session.is_some() {
            return;
        }
        if let Some(next) = self.next_session_id.checked_add(1) {
            self.session = Some(Session::new(self.next_session_id, game, difficulty));
            self.next_session_id = next;
        }
    }

    fn handle_session_key(&mut self, key: Key, phase: Phase) -> ConsoleEffect {
        if let Some(direction) = key.direction() {
            if self.window.usable()
                && let Some(session) = &mut self.session
            {
                session.handle_direction(direction);
            }
            return ConsoleEffect::None;
        }
        match (phase, key) {
            (Phase::Waiting, Key::Escape) => self.return_to_menu(),
            (Phase::Running, Key::Pause) => {
                if let Some(session) = &mut self.session {
                    session.set_phase(Phase::Paused);
                }
            }
            (Phase::Paused, Key::Pause) if self.window.usable() => {
                if let Some(session) = &mut self.session {
                    session.set_phase(Phase::Running);
                }
            }
            (Phase::Running | Phase::Paused, Key::Escape) => {
                let resume = phase == Phase::Running;
                if let Some(session) = &mut self.session {
                    session.set_phase(Phase::Paused);
                }
                self.dialog = Some(Dialog::new(DialogKind::Abandon, resume));
            }
            (Phase::Finished(_), Key::Enter) => return self.leave_finished(ExitAction::Replay),
            (Phase::Finished(_), Key::Space)
                if self
                    .session
                    .as_ref()
                    .is_some_and(|s| s.game() == GameId::Snake) =>
            {
                return self.leave_finished(ExitAction::Replay);
            }
            (Phase::Finished(_), Key::Escape) => return self.leave_finished(ExitAction::Menu),
            (Phase::Finished(_), Key::Retry) => {
                if let Some(session) = &mut self.session
                    && session.record_status() == Some(RecordStatus::Failed)
                {
                    session.set_record_status(RecordStatus::Pending);
                    return Self::save_effect(session);
                }
            }
            _ => {}
        }
        ConsoleEffect::None
    }

    fn leave_finished(&mut self, action: ExitAction) -> ConsoleEffect {
        match self.session.as_ref().and_then(Session::record_status) {
            Some(RecordStatus::Failed) => {
                self.dialog = Some(Dialog::new(DialogKind::DiscardUnsaved(action), false));
            }
            Some(RecordStatus::Saved) => self.apply_exit_action(action),
            _ => {}
        }
        ConsoleEffect::None
    }

    fn apply_exit_action(&mut self, action: ExitAction) {
        match action {
            ExitAction::Menu => self.return_to_menu(),
            ExitAction::Replay => {
                if let Some(session) = self.session.take() {
                    self.create_session(session.game(), session.difficulty());
                }
            }
        }
    }

    fn return_to_menu(&mut self) {
        self.session = None;
        self.navigation.return_to_menu();
    }

    fn handle_dialog_key(&mut self, key: Key) -> ConsoleEffect {
        let Some(dialog) = &mut self.dialog else {
            return ConsoleEffect::None;
        };
        let action = dialog.handle_key(key);
        if action == DialogAction::None {
            return ConsoleEffect::None;
        }
        let Some(dialog) = self.dialog.take() else {
            return ConsoleEffect::None;
        };
        match (action, dialog.kind) {
            (DialogAction::Cancel, DialogKind::Abandon)
                if dialog.resume_on_cancel && self.window.usable() =>
            {
                if let Some(session) = &mut self.session {
                    session.set_phase(Phase::Running);
                }
            }
            (DialogAction::Confirm, DialogKind::ExitApplication) => {
                return ConsoleEffect::CloseApplication;
            }
            (DialogAction::Confirm, DialogKind::Abandon) => self.return_to_menu(),
            (DialogAction::Confirm, DialogKind::DiscardUnsaved(action)) => {
                self.apply_exit_action(action)
            }
            _ => {}
        }
        ConsoleEffect::None
    }

    fn save_effect(session: &Session) -> ConsoleEffect {
        ConsoleEffect::SaveScore {
            session_id: session.id(),
            game: session.game(),
            difficulty: session.difficulty(),
            score: session.score().value(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConsoleEffect, ConsoleState, WindowState};
    use crate::console::{Catalog, Choice, DialogKind, Navigation, RecordStatus};
    use crate::game::{Difficulty, GameId, Outcome, Phase};
    use crate::input::Key;

    fn console(game: GameId) -> ConsoleState {
        ConsoleState::new(Navigation::new(Catalog::from_available(&[game])))
    }

    fn select_game(console: &mut ConsoleState) {
        console.handle_key(Key::Enter);
        assert!(console.session().is_none());
        console.handle_key(Key::Down);
        console.handle_key(Key::Enter);
        assert_eq!(console.session().unwrap().phase(), Phase::Waiting);
        assert_eq!(console.session().unwrap().difficulty(), Difficulty::Hard);
    }

    #[test]
    fn waiting_and_running_accept_only_valid_transitions() {
        let mut console = console(GameId::Tank);
        select_game(&mut console);
        assert!(!console.can_advance());
        assert!(console.start_game());
        assert!(console.can_advance());
        assert!(!console.start_game());
        console.add_score(4);
        console.handle_key(Key::Pause);
        assert!(!console.can_advance());
        console.add_score(8);
        assert_eq!(console.finish(Outcome::Lost), ConsoleEffect::None);
        console.handle_key(Key::Pause);
        assert!(console.can_advance());
        assert_eq!(console.session().unwrap().score().value(), 4);
        console.handle_key(Key::Escape);
        assert_eq!(console.dialog().unwrap().kind, DialogKind::Abandon);
        assert_eq!(console.dialog().unwrap().choice, Choice::No);
        assert!(!console.can_advance());
        console.handle_key(Key::Enter);
        assert!(console.can_advance());
    }

    #[test]
    fn abandonment_destroys_session_without_saving() {
        let mut console = console(GameId::Tank);
        select_game(&mut console);
        assert!(console.start_game());
        console.add_score(100);
        console.handle_key(Key::Escape);
        console.handle_key(Key::Right);
        assert_eq!(console.handle_key(Key::Enter), ConsoleEffect::None);
        assert!(console.session().is_none());
        assert!(console.dialog().is_none());
        assert_eq!(console.navigation().selected_game(), Some(GameId::Tank));
    }

    #[test]
    fn focus_loss_during_dialog_prevents_automatic_resume() {
        for window in [
            WindowState {
                focused: false,
                ..WindowState::default()
            },
            WindowState {
                visible: false,
                ..WindowState::default()
            },
            WindowState {
                layout_usable: false,
                ..WindowState::default()
            },
        ] {
            let mut console = console(GameId::Snake);
            select_game(&mut console);
            assert!(console.start_game());
            console.handle_key(Key::Escape);
            console.set_window_state(window);
            console.set_window_state(WindowState::default());
            console.handle_key(Key::Escape);
            assert_eq!(console.session().unwrap().phase(), Phase::Paused);
            assert!(!console.can_advance());
            console.handle_key(Key::Pause);
            assert!(console.can_advance());
            console.set_window_state(window);
            console.handle_key(Key::Pause);
            assert_eq!(console.session().unwrap().phase(), Phase::Paused);
        }
    }

    #[test]
    fn waiting_can_return_and_exit_requires_confirmation() {
        let mut console = console(GameId::Snake);
        select_game(&mut console);
        console.handle_key(Key::Escape);
        assert!(console.session().is_none());
        console.handle_key(Key::Escape);
        assert_eq!(console.dialog().unwrap().choice, Choice::No);
        assert_eq!(console.handle_key(Key::Enter), ConsoleEffect::None);
        console.handle_key(Key::Escape);
        console.handle_key(Key::Down);
        assert_eq!(
            console.handle_key(Key::Enter),
            ConsoleEffect::CloseApplication
        );
    }

    #[test]
    fn finish_saves_once_and_replay_creates_a_new_waiting_session() {
        let mut console = console(GameId::Snake);
        select_game(&mut console);
        let id = console.session().unwrap().id();
        assert!(console.start_game());
        assert_eq!(
            console.finish(Outcome::Won),
            ConsoleEffect::SaveScore {
                session_id: id,
                game: GameId::Snake,
                difficulty: Difficulty::Hard,
                score: 0,
            }
        );
        assert_eq!(console.finish(Outcome::Lost), ConsoleEffect::None);
        assert_eq!(
            console.session().unwrap().phase(),
            Phase::Finished(Outcome::Won)
        );
        console.record_result(id, true);
        console.handle_key(Key::Space);
        let replay = console.session().unwrap();
        assert_ne!(replay.id(), id);
        assert_eq!(replay.difficulty(), Difficulty::Hard);
        assert_eq!(replay.phase(), Phase::Waiting);
        assert_eq!(replay.score().value(), 0);
        assert_eq!(replay.record_status(), None);
    }

    #[test]
    fn failed_record_requires_discard_or_retry() {
        let mut console = console(GameId::Tank);
        select_game(&mut console);
        let id = console.session().unwrap().id();
        assert!(console.start_game());
        let save = console.finish(Outcome::Lost);
        console.record_result(id, false);
        console.handle_key(Key::Space);
        assert!(console.dialog().is_none());
        console.handle_key(Key::Enter);
        assert!(console.dialog().is_some());
        console.handle_key(Key::Escape);
        assert_eq!(
            console.session().unwrap().record_status(),
            Some(RecordStatus::Failed)
        );
        assert_eq!(console.handle_key(Key::Retry), save);
        console.record_result(id, false);
        console.handle_key(Key::Escape);
        console.handle_key(Key::Right);
        console.handle_key(Key::Enter);
        assert!(console.session().is_none());
    }
}
