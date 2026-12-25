use std::time::{Duration, Instant};

pub const TICK_DURATION: Duration = Duration::from_millis(25);
const MAX_TICKS_PER_ADVANCE: u128 = 10;

#[derive(Debug, Default)]
pub(super) struct SimulationClock {
    last: Option<Instant>,
    remainder: Duration,
}

impl SimulationClock {
    pub(super) fn reset(&mut self, now: Instant) {
        self.remainder = Duration::ZERO;
        self.last = Some(now);
    }

    pub(super) fn resume(&mut self, now: Instant) {
        if self.last.is_none() {
            self.last = Some(now);
        }
    }

    pub(super) fn suspend(&mut self) {
        self.last = None;
    }

    pub(super) fn advance(&mut self, now: Instant, mut tick: impl FnMut() -> bool) {
        let Some(last) = self.last else {
            return;
        };
        // An older sample must not move the reference backward.
        let Some(elapsed) = now.checked_duration_since(last) else {
            return;
        };
        self.last = Some(now);
        let total = self.remainder.saturating_add(elapsed);
        let step = TICK_DURATION.as_nanos();
        let ticks = (total.as_nanos() / step).min(MAX_TICKS_PER_ADVANCE);
        // Discard overdue whole ticks beyond the cap and retain the fraction.
        self.remainder = Duration::from_nanos((total.as_nanos() % step) as u64);
        for _ in 0..ticks {
            if !tick() {
                self.suspend();
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SimulationClock;
    use std::time::{Duration, Instant};

    #[test]
    fn irregular_samples_preserve_fraction_and_cap_catch_up() {
        let now = Instant::now();
        let mut clock = SimulationClock::default();
        let mut ticks = 0;
        clock.reset(now);
        for (milliseconds, expected) in [(24, 0), (25, 1), (63, 2), (863, 12), (875, 13)] {
            clock.advance(now + Duration::from_millis(milliseconds), || {
                ticks += 1;
                true
            });
            assert_eq!(ticks, expected);
        }
    }

    #[test]
    fn pause_preserves_fraction_without_counting_suspended_time() {
        let now = Instant::now();
        let mut clock = SimulationClock::default();
        let mut ticks = 0;
        clock.reset(now);
        clock.advance(now + Duration::from_millis(10), || {
            ticks += 1;
            true
        });
        clock.suspend();
        clock.advance(now + Duration::from_secs(5), || {
            ticks += 1;
            true
        });
        clock.resume(now + Duration::from_secs(10));
        clock.advance(now + Duration::from_millis(10_014), || {
            ticks += 1;
            true
        });
        assert_eq!(ticks, 0);
        clock.advance(now + Duration::from_millis(10_015), || {
            ticks += 1;
            true
        });
        assert_eq!(ticks, 1);
    }

    #[test]
    fn stops_immediately_when_a_tick_ends_the_session() {
        let now = Instant::now();
        let mut clock = SimulationClock::default();
        let mut ticks = 0;
        clock.reset(now);
        clock.advance(now + Duration::from_millis(800), || {
            ticks += 1;
            ticks < 3
        });
        clock.advance(now + Duration::from_secs(1), || {
            ticks += 1;
            true
        });
        assert_eq!(ticks, 3);
    }

    #[test]
    fn older_samples_do_not_count_time_twice() {
        let now = Instant::now();
        let mut clock = SimulationClock::default();
        let mut ticks = 0;
        clock.reset(now);
        for milliseconds in [20, 10, 25] {
            clock.advance(now + Duration::from_millis(milliseconds), || {
                ticks += 1;
                true
            });
        }
        assert_eq!(ticks, 1);
    }
}
