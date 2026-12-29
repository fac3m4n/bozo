//! Keeping a server such that a notice can be met at all.
//!
//! What a server has not saved has to fit in the time a notice leaves. Where it grows past that, points are taken
//! ahead of any notice: what a point has kept does not have to be saved again. A point slows a busy machine for a
//! while, so none is taken before it is needed, and then of the machine that frees the most and feels it least.
//!
//! This holds the decisions only. [`crate::agent`] acts on them.

use std::collections::BTreeMap;
use std::time::Duration;

use tokio::time::Instant;

use crate::rescue::Settings;

/// Between a notice and the first hibernation: hearing it, fencing the server, asking the machines.
const TO_BEGIN: Duration = Duration::from_secs(4);
/// Points begin when this much of what fits is used, so that machines may write on while one is taken.
const BEGIN_AT: f64 = 0.7;
/// A point that frees less is not worth what it costs.
const WORTH_MIB: u64 = 64;
/// How long after a point its machine has written again to all it keeps writing to, and is left alone.
const SETTLED: Duration = Duration::from_secs(20);
const LEAVE_ALONE: Duration = Duration::from_secs(60);
/// A machine that was too busy for a point to help may have come to rest since: then it is tried again.
const FORGET_BUSY: Duration = Duration::from_secs(600);
/// A smaller point says more about its overhead than about the way to the pool.
const TELLS_SPEED_MIB: u64 = 256;

#[derive(Clone, Copy, Debug, Default)]
struct Known {
    point_at: Option<Instant>,
    /// What it had unsaved again once it had settled after a point: the part that a point cannot free.
    busy_mib: Option<u64>,
}

#[derive(Debug)]
pub struct Guard {
    /// Those of a rescue with the notice this cloud gives.
    settings: Settings,
    /// Somebody said how fast the server saves: measuring may only lower that.
    told: Option<f64>,
    speeds: Vec<f64>,
    known: BTreeMap<String, Known>,
}

/// What to do about the server now.
#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    /// All that is unsaved fits.
    Fits,
    /// Take a point of this machine.
    Point(String),
    /// It does not fit, and no point would help now.
    TooMuch,
}

impl Guard {
    pub fn new(settings: Settings, told: Option<f64>) -> Self {
        Self {
            settings,
            told,
            speeds: Vec::new(),
            known: BTreeMap::new(),
        }
    }

    /// How fast the server saves, in MiB a second, as far as is known.
    pub fn save_mib_s(&self) -> f64 {
        let mut speeds = self.speeds.clone();
        speeds.sort_by(f64::total_cmp);
        // A fifth less than usual: a server that is taken back may be slower on just that day.
        let measured = speeds.get(speeds.len() / 2).map(|speed| speed * 0.8);
        match (self.told, measured) {
            (Some(told), Some(measured)) => told.min(measured),
            (Some(told), None) => told,
            (None, Some(measured)) => measured,
            (None, None) => self.settings.save_mib_s,
        }
    }

    /// What can be hibernated within the notice, in MiB.
    pub fn fits_mib(&self) -> u64 {
        let time = self
            .settings
            .notice
            .saturating_sub(self.settings.margin + self.settings.save_overhead + TO_BEGIN);
        (time.as_secs_f64() * self.save_mib_s()) as u64
    }

    /// `unsaved` is what every machine on the server has not saved, in MiB.
    pub fn next(&mut self, now: Instant, unsaved: &BTreeMap<String, u64>) -> Next {
        self.known.retain(|id, _| unsaved.contains_key(id));
        for (id, &mib) in unsaved {
            let known = self.known.entry(id.clone()).or_default();
            if known.busy_mib.is_none() && known.point_at.is_some_and(|at| now >= at + SETTLED) {
                known.busy_mib = Some(mib);
            }
        }
        let (all, fits) = (unsaved.values().sum::<u64>(), self.fits_mib());
        if (all as f64) < fits as f64 * BEGIN_AT {
            return Next::Fits;
        }
        let best = unsaved
            .iter()
            .filter_map(|(id, &mib)| {
                let known = self.known.get(id).copied().unwrap_or_default();
                if known.point_at.is_some_and(|at| now < at + LEAVE_ALONE) {
                    return None;
                }
                let long_ago = known.point_at.is_none_or(|at| now >= at + FORGET_BUSY);
                let busy = known.busy_mib.filter(|_| !long_ago).unwrap_or(0);
                let frees = mib.saturating_sub(busy);
                // Every busy page costs its machine once a point, so of two that free as much the calmer one goes.
                (frees >= WORTH_MIB).then_some((frees.saturating_sub(busy), frees, id))
            })
            .max();
        match best {
            Some((_, _, id)) => Next::Point(id.clone()),
            None if all <= fits => Next::Fits,
            None => Next::TooMuch,
        }
    }

    /// A point of `mib` was in the pool after `took`, or could not be taken.
    pub fn pointed(&mut self, now: Instant, id: &str, kept: Option<(u64, Duration)>) {
        self.known.insert(
            id.to_owned(),
            Known {
                point_at: Some(now),
                busy_mib: None,
            },
        );
        if let Some((mib, took)) = kept.filter(|(mib, _)| *mib >= TELLS_SPEED_MIB) {
            self.speeds.push(mib as f64 / took.as_secs_f64().max(0.001));
            if self.speeds.len() > 5 {
                self.speeds.remove(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 30 s of notice at 100 MiB/s: 3 s of margin, 2 of overhead and 4 to begin leave 21 s, so 2,100 MiB.
    fn guard() -> Guard {
        Guard::new(Settings::new(Duration::from_secs(30)), Some(100.0))
    }

    fn unsaved(all: &[(&str, u64)]) -> BTreeMap<String, u64> {
        all.iter().map(|(id, mib)| ((*id).to_owned(), *mib)).collect()
    }

    #[tokio::test(start_paused = true)]
    async fn nothing_is_done_while_all_fits() {
        let mut guard = guard();
        assert_eq!(guard.fits_mib(), 2100);
        assert_eq!(
            guard.next(Instant::now(), &unsaved(&[("a", 700), ("b", 700)])),
            Next::Fits
        );
        assert_eq!(guard.next(Instant::now(), &BTreeMap::new()), Next::Fits);
    }

    #[tokio::test(start_paused = true)]
    async fn the_machine_that_frees_the_most_goes_first_and_is_then_left_alone() {
        let mut guard = guard();
        let now = Instant::now();
        let before = unsaved(&[("a", 900), ("b", 1000), ("c", 30)]);
        assert_eq!(guard.next(now, &before), Next::Point("b".into()));
        guard.pointed(now, "b", None);
        assert_eq!(guard.next(now, &before), Next::Point("a".into()));
        guard.pointed(now, "a", None);
        // 1,930 MiB is more than it likes and still fits.
        assert_eq!(guard.next(now, &before), Next::Fits);
    }

    #[tokio::test(start_paused = true)]
    async fn a_machine_that_a_point_does_not_help_is_not_asked_again_for_nothing() {
        let mut guard = guard();
        let begun = Instant::now();
        let all = unsaved(&[("busy", 2500)]);
        assert_eq!(guard.next(begun, &all), Next::Point("busy".into()));
        guard.pointed(begun, "busy", Some((2500, Duration::from_secs(25))));
        // It has written to all of it again 20 s later, and is no better a minute after that.
        assert_eq!(guard.next(begun + Duration::from_secs(21), &all), Next::TooMuch);
        assert_eq!(guard.next(begun + Duration::from_secs(90), &all), Next::TooMuch);
        // Ten minutes later it may have calmed down.
        assert_eq!(
            guard.next(begun + Duration::from_secs(601), &all),
            Next::Point("busy".into())
        );
    }

    #[tokio::test(start_paused = true)]
    async fn of_two_that_free_as_much_the_calmer_one_goes() {
        let mut guard = guard();
        let begun = Instant::now();
        for id in ["calm", "hot"] {
            guard.pointed(begun, id, None);
        }
        guard.next(begun + Duration::from_secs(20), &unsaved(&[("calm", 10), ("hot", 600)]));
        let later = unsaved(&[("calm", 810), ("hot", 1400)]);
        assert_eq!(
            guard.next(begun + Duration::from_secs(90), &later),
            Next::Point("calm".into())
        );
    }

    #[test]
    fn what_was_told_is_only_lowered_by_measuring_and_a_guess_is_replaced() {
        let now = Instant::now();
        let mut told = guard();
        told.pointed(now, "a", Some((1000, Duration::from_secs(2))));
        assert_eq!(told.save_mib_s(), 100.0);
        for _ in 0..3 {
            told.pointed(now, "a", Some((1000, Duration::from_secs(20))));
        }
        assert_eq!(told.save_mib_s(), 40.0);
        let mut guessed = Guard::new(Settings::new(Duration::from_secs(30)), None);
        assert_eq!(guessed.save_mib_s(), 250.0);
        guessed.pointed(now, "a", Some((10, Duration::from_secs(1))));
        assert_eq!(guessed.save_mib_s(), 250.0);
        guessed.pointed(now, "a", Some((1000, Duration::from_secs(1))));
        assert_eq!(guessed.save_mib_s(), 800.0);
    }
}
