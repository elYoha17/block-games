mod clock;

use std::time::Instant;

use crate::console::{ConsoleEffect, ConsoleState, WindowState};
use crate::input::Key;
use clock::SimulationClock;

pub use clock::TICK_DURATION;

#[derive(Debug, Default)]
pub struct Runtime {
    console: ConsoleState,
    clock: SimulationClock,
}

impl Runtime {
    #[cfg(test)]
    pub(crate) fn with_test_games(games: &[crate::game::GameId]) -> Self {
        Self {
            console: ConsoleState::with_test_games(games),
            ..Self::default()
        }
    }

    pub fn console(&self) -> &ConsoleState {
        &self.console
    }

    pub fn set_window_state(&mut self, window: WindowState) -> ConsoleEffect {
        self.set_window_state_at(window, Instant::now())
    }

    pub(crate) fn set_window_state_at(
        &mut self,
        window: WindowState,
        now: Instant,
    ) -> ConsoleEffect {
        let effect = if !window.usable() && self.console.can_advance() {
            self.advance_at(now, ConsoleState::advance_game_tick)
        } else {
            ConsoleEffect::None
        };
        self.console.set_window_state(window);
        self.sync_clock(now);
        effect
    }

    pub fn record_result(&mut self, session_id: u64, saved: bool) {
        self.console.record_result(session_id, saved);
    }

    pub fn suspend_input(&mut self) {
        self.console.suspend_input();
        self.clock.suspend();
    }

    pub fn advance(
        &mut self,
        tick: impl FnMut(&mut ConsoleState) -> ConsoleEffect,
    ) -> ConsoleEffect {
        self.advance_at(Instant::now(), tick)
    }

    pub(crate) fn advance_at(
        &mut self,
        now: Instant,
        mut tick: impl FnMut(&mut ConsoleState) -> ConsoleEffect,
    ) -> ConsoleEffect {
        let mut effect = ConsoleEffect::None;
        let console = &mut self.console;
        self.clock.advance(now, || {
            if !console.advance_tick() {
                return false;
            }
            effect = tick(console);
            console.can_advance() && effect == ConsoleEffect::None
        });
        self.sync_clock(now);
        effect
    }

    pub fn handle_key(
        &mut self,
        key: Key,
        tick: impl FnMut(&mut ConsoleState) -> ConsoleEffect,
    ) -> ConsoleEffect {
        self.handle_key_at(key, Instant::now(), tick)
    }

    pub(crate) fn handle_key_at(
        &mut self,
        key: Key,
        now: Instant,
        tick: impl FnMut(&mut ConsoleState) -> ConsoleEffect,
    ) -> ConsoleEffect {
        let was_running = self.console.can_advance();
        let was_waiting = self
            .console
            .session()
            .is_some_and(|s| s.phase() == crate::game::Phase::Waiting);
        let effect = self.advance_at(now, tick);
        // A key received before a finishing tick must not act on the new view.
        if effect != ConsoleEffect::None || (was_running && !self.console.can_advance()) {
            return effect;
        }
        let effect = self.console.handle_key(key);
        if was_waiting && self.console.can_advance() {
            self.clock.reset(now);
        } else {
            self.sync_clock(now);
        }
        effect
    }

    fn sync_clock(&mut self, now: Instant) {
        if self.console.can_advance() {
            self.clock.resume(now);
        } else {
            self.clock.suspend();
        }
    }

    #[cfg(test)]
    pub(crate) fn console_mut(&mut self) -> &mut ConsoleState {
        &mut self.console
    }
}

#[cfg(test)]
mod tests {
    use super::Runtime;
    use crate::console::{ConsoleEffect, ConsoleState, WindowState};
    use crate::game::{GameId, Outcome, Phase};
    use crate::input::Key;
    use std::time::{Duration, Instant};

    fn no_game_tick(_: &mut ConsoleState) -> ConsoleEffect {
        ConsoleEffect::None
    }

    fn running(now: Instant) -> Runtime {
        let mut runtime = Runtime {
            console: ConsoleState::with_test_games(&[GameId::Snake]),
            ..Runtime::default()
        };
        runtime.handle_key_at(Key::Enter, now, no_game_tick);
        runtime.handle_key_at(Key::Enter, now, no_game_tick);
        runtime.handle_key_at(Key::Right, now, no_game_tick);
        assert!(runtime.console.can_advance());
        runtime
    }

    fn ticks(runtime: &Runtime) -> u64 {
        runtime.console().session().unwrap().active_ticks()
    }

    fn snake(runtime: &Runtime) -> &crate::games::snake::Snake {
        runtime.console().session().unwrap().snake().unwrap()
    }

    #[test]
    fn s12_c08_c09_pause_clears_turn_and_preserves_remaining_time() {
        use crate::grid::{Direction, Position};

        let now = Instant::now();
        let mut runtime = running(now);
        let game_tick = ConsoleState::advance_game_tick;
        runtime.handle_key_at(Key::Up, now + Duration::from_millis(75), game_tick);
        runtime.handle_key_at(Key::Pause, now + Duration::from_millis(85), game_tick);
        let frozen = snake(&runtime).clone();
        assert_eq!(ticks(&runtime), 3);
        runtime.advance_at(now + Duration::from_secs(5), game_tick);
        assert_eq!(snake(&runtime), &frozen);
        assert_eq!(ticks(&runtime), 3);
        runtime.handle_key_at(Key::Up, now + Duration::from_secs(5), game_tick);
        runtime.handle_key_at(Key::Pause, now + Duration::from_secs(5), game_tick);
        runtime.advance_at(now + Duration::from_millis(5064), game_tick);
        assert_eq!(ticks(&runtime), 5);
        assert_eq!(snake(&runtime).body(), frozen.body());
        runtime.advance_at(now + Duration::from_millis(5065), game_tick);
        assert_eq!(ticks(&runtime), 6);
        assert_eq!(
            snake(&runtime).body().front(),
            Some(&Position { x: 7, y: 12 })
        );
        assert_eq!(snake(&runtime).direction(), Direction::Right);
    }

    #[test]
    fn c10_focus_loss_clears_turn_and_requires_manual_resume() {
        use crate::grid::Direction;

        let now = Instant::now();
        let mut runtime = running(now);
        let game_tick = ConsoleState::advance_game_tick;
        runtime.handle_key_at(Key::Up, now + Duration::from_millis(75), game_tick);
        runtime.set_window_state_at(
            WindowState {
                focused: false,
                ..WindowState::default()
            },
            now + Duration::from_millis(85),
        );
        let frozen = snake(&runtime).clone();
        runtime.set_window_state_at(WindowState::default(), now + Duration::from_secs(5));
        runtime.advance_at(now + Duration::from_secs(10), game_tick);
        assert_eq!(runtime.console().session().unwrap().phase(), Phase::Paused);
        assert_eq!(snake(&runtime), &frozen);
        assert_eq!(ticks(&runtime), 3);
        runtime.handle_key_at(Key::Pause, now + Duration::from_secs(10), game_tick);
        runtime.advance_at(now + Duration::from_millis(10065), game_tick);
        assert_eq!(ticks(&runtime), 6);
        assert_eq!(snake(&runtime).direction(), Direction::Right);
    }

    #[test]
    fn c11_abandon_cancel_restores_phase_and_confirmation_does_not_save() {
        let now = Instant::now();
        let mut runtime = running(now);
        let game_tick = ConsoleState::advance_game_tick;
        runtime.handle_key_at(Key::Escape, now + Duration::from_millis(75), game_tick);
        let frozen = snake(&runtime).clone();
        runtime.advance_at(now + Duration::from_secs(5), game_tick);
        assert_eq!(snake(&runtime), &frozen);
        assert_eq!(ticks(&runtime), 3);
        runtime.handle_key_at(Key::Escape, now + Duration::from_secs(5), game_tick);
        assert_eq!(runtime.console().session().unwrap().phase(), Phase::Running);
        runtime.handle_key_at(Key::Pause, now + Duration::from_secs(5), game_tick);
        runtime.handle_key_at(Key::Escape, now + Duration::from_secs(5), game_tick);
        runtime.handle_key_at(Key::Escape, now + Duration::from_secs(5), game_tick);
        assert_eq!(runtime.console().session().unwrap().phase(), Phase::Paused);
        runtime.handle_key_at(Key::Escape, now + Duration::from_secs(5), game_tick);
        runtime.handle_key_at(Key::Right, now + Duration::from_secs(5), game_tick);
        assert_eq!(
            runtime.handle_key_at(Key::Enter, now + Duration::from_secs(5), game_tick),
            ConsoleEffect::None
        );
        assert!(runtime.console().session().is_none());
    }

    #[test]
    fn snake_collision_finishes_and_replay_resets_clock_and_session() {
        for replay in [Key::Enter, Key::Space] {
            let now = Instant::now();
            let mut runtime = running(now);
            let game_tick = ConsoleState::advance_game_tick;
            let id = runtime.console().session().unwrap().id();
            for movement in 1..6 {
                assert_eq!(
                    runtime.advance_at(now + Duration::from_millis(150 * movement), game_tick),
                    ConsoleEffect::None
                );
            }
            let effect = runtime.advance_at(now + Duration::from_millis(910), game_tick);
            let session = runtime.console().session().unwrap();
            assert_eq!(session.phase(), Phase::Finished(Outcome::Lost));
            assert!(
                matches!(effect, ConsoleEffect::SaveScore { session_id, score, .. } if session_id == id && score == session.score().value())
            );
            runtime.record_result(id, true);
            runtime.handle_key_at(replay, now + Duration::from_secs(2), game_tick);
            let session = runtime.console().session().unwrap();
            assert_ne!(session.id(), id);
            assert_eq!(session.phase(), Phase::Waiting);
            assert_eq!(session.score().value(), 0);
            assert_eq!(session.active_ticks(), 0);
            runtime.handle_key_at(Key::Right, now + Duration::from_secs(3), game_tick);
            runtime.advance_at(now + Duration::from_millis(3024), game_tick);
            assert_eq!(ticks(&runtime), 0);
            runtime.advance_at(now + Duration::from_millis(3025), game_tick);
            assert_eq!(ticks(&runtime), 1);
        }
    }

    #[test]
    fn pause_and_dialog_freeze_the_remaining_time() {
        let now = Instant::now();
        let mut runtime = running(now);
        runtime.handle_key_at(Key::Pause, now + Duration::from_millis(10), no_game_tick);
        runtime.handle_key_at(Key::Pause, now + Duration::from_secs(5), no_game_tick);
        runtime.advance_at(now + Duration::from_millis(5014), no_game_tick);
        assert_eq!(ticks(&runtime), 0);
        runtime.handle_key_at(Key::Escape, now + Duration::from_millis(5015), no_game_tick);
        assert_eq!(ticks(&runtime), 1);
        runtime.handle_key_at(Key::Escape, now + Duration::from_secs(20), no_game_tick);
        runtime.advance_at(now + Duration::from_millis(20025), no_game_tick);
        assert_eq!(ticks(&runtime), 2);
    }

    #[test]
    fn interruption_discards_unsimulated_time_and_requires_manual_resume() {
        let now = Instant::now();
        let mut runtime = running(now);
        runtime.advance_at(now + Duration::from_millis(10), no_game_tick);
        runtime.set_window_state(WindowState {
            focused: false,
            ..WindowState::default()
        });
        runtime.set_window_state(WindowState::default());
        runtime.advance_at(now + Duration::from_secs(10), no_game_tick);
        assert_eq!(ticks(&runtime), 0);
        assert_eq!(runtime.console().session().unwrap().phase(), Phase::Paused);
        runtime.handle_key_at(Key::Pause, now + Duration::from_secs(10), no_game_tick);
        runtime.advance_at(now + Duration::from_millis(10015), no_game_tick);
        assert_eq!(ticks(&runtime), 1);
    }

    #[test]
    fn finishing_tick_stops_catch_up_and_does_not_replay_on_old_key() {
        let now = Instant::now();
        let mut runtime = running(now);
        let effect =
            runtime.handle_key_at(Key::Enter, now + Duration::from_millis(800), |console| {
                if console.session().unwrap().active_ticks() == 3 {
                    console.finish(Outcome::Lost)
                } else {
                    ConsoleEffect::None
                }
            });
        assert!(matches!(effect, ConsoleEffect::SaveScore { .. }));
        assert_eq!(ticks(&runtime), 3);
        assert_eq!(
            runtime.console().session().unwrap().phase(),
            Phase::Finished(Outcome::Lost)
        );
        runtime.advance_at(now + Duration::from_secs(2), no_game_tick);
        assert_eq!(ticks(&runtime), 3);
    }
}
