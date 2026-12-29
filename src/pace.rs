//! How many live moves to have under way at once.
//!
//! Too few and the deadline comes first. Too many and they choke each other: in our lab 3 at once emptied a server
//! of 22 machines in 13 s, and 22 at once moved none in 30 s. The best number depends on the servers, so it is
//! looked for while moving: one more as long as that brings more memory over a second, one fewer when it brings less.

use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Pace {
    at_once: usize,
    most: usize,
    /// What the current step has brought over so far.
    moved_mib: u64,
    moves: usize,
    begun: Duration,
    /// MiB a second of the step before.
    before: Option<f64>,
    rising: bool,
}

impl Pace {
    /// `now` is the time since the rescue began, as in every call.
    pub fn new(start: usize, most: usize, now: Duration) -> Self {
        let most = most.max(1);
        Self {
            at_once: start.clamp(1, most),
            most,
            moved_mib: 0,
            moves: 0,
            begun: now,
            before: None,
            rising: true,
        }
    }

    pub fn at_once(&self) -> usize {
        self.at_once
    }

    /// A move is over. A step ends after as many moves as may be under way at once.
    pub fn moved(&mut self, mib: u64, now: Duration) {
        self.moved_mib += mib;
        self.moves += 1;
        if self.moves < self.at_once {
            return;
        }
        let spent = now.saturating_sub(self.begun).as_secs_f64().max(0.001);
        let rate = self.moved_mib as f64 / spent;
        if let Some(before) = self.before {
            if rate < before * 0.9 {
                self.rising = !self.rising;
            } else if rate < before * 1.05 {
                // No gain either way: stay, and look again from here.
                self.step(rate, now);
                return;
            }
        }
        self.at_once = if self.rising {
            (self.at_once + 1).min(self.most)
        } else {
            (self.at_once - 1).max(1)
        };
        self.step(rate, now);
    }

    /// A move was called off: the servers have too much on hand.
    pub fn called_off(&mut self, now: Duration) {
        self.at_once = (self.at_once / 2).max(1);
        self.rising = false;
        self.before = None;
        self.moved_mib = 0;
        self.moves = 0;
        self.begun = now;
    }

    fn step(&mut self, rate: f64, now: Duration) {
        self.before = Some(rate);
        self.moved_mib = 0;
        self.moves = 0;
        self.begun = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a pace against servers that bring over `rate(at_once)` MiB a second, and says where it settles.
    fn settles(rate: impl Fn(usize) -> f64) -> Vec<usize> {
        let mut now = 0.0;
        let mut pace = Pace::new(2, 32, Duration::ZERO);
        let mut seen = Vec::new();
        for _ in 0..40 {
            let at_once = pace.at_once();
            now += 256.0 * at_once as f64 / rate(at_once);
            for _ in 0..at_once {
                pace.moved(256, Duration::from_secs_f64(now));
            }
            seen.push(pace.at_once());
        }
        seen.split_off(20)
    }

    #[test]
    fn it_grows_while_more_at_once_brings_more() {
        assert!(settles(|at_once| 100.0 * at_once as f64).iter().all(|&n| n >= 16));
    }

    #[test]
    fn it_stays_near_the_best_when_too_many_choke() {
        let best = |at_once: usize| {
            if at_once <= 4 {
                100.0 * at_once as f64
            } else {
                1600.0 / at_once as f64
            }
        };
        let seen = settles(best);
        assert!(seen.iter().all(|&n| (2..=6).contains(&n)), "{seen:?}");
    }

    #[test]
    fn a_move_called_off_halves_it_and_never_below_one() {
        let mut pace = Pace::new(8, 32, Duration::ZERO);
        for want in [4, 2, 1, 1] {
            pace.called_off(Duration::ZERO);
            assert_eq!(pace.at_once(), want);
        }
    }
}
