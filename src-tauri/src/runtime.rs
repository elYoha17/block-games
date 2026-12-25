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

    pub fn start_game(&mut self) -> bool {
        self.start_game_at(Instant::now())
    }

    fn start_game_at(&mut self, now: Instant) -> bool {
        if self.console.start_game() {
            self.clock.reset(now);
            return true;
        }
        false
    }

    pub fn set_window_state(&mut self, window: WindowState) {
        self.console.set_window_state(window);
        self.sync_clock(Instant::now());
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

    fn advance_at(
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

    fn handle_key_at(
        &mut self,
        key: Key,
        now: Instant,
        tick: impl FnMut(&mut ConsoleState) -> ConsoleEffect,
    ) -> ConsoleEffect {
        let was_running = self.console.can_advance();
        let effect = self.advance_at(now, tick);
        // A key received before a finishing tick must not act on the new view.
        if effect != ConsoleEffect::None || (was_running && !self.console.can_advance()) {
            return effect;
        }
        let effect = self.console.handle_key(key);
        self.sync_clock(now);
        effect
    }

    fn sync_clock(&mut self, now: Instant) {
        if self.console.can_advance() {
            self.clock.resume(now);
        } else {
            self.clock.suspend();
        }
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
        assert!(runtime.start_game_at(now));
        runtime
    }

    fn ticks(runtime: &Runtime) -> u64 {
        runtime.console().session().unwrap().active_ticks()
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
