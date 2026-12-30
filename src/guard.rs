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
/// The same while the speed is only a guess. The first point then says how fast the server really saves.
const BEGIN_UNMEASURED_AT: f64 = 0.3;
/// A server with less of its memory left than this takes no points. They need memory while they are kept, and one that
/// has none left can save nothing any more.
pub const MEMORY_LEFT: f64 = 0.15;
/// A point that frees less is not worth what it costs.
const WORTH_MIB: u64 = 64;
/// How long after a point its machine has written again to all it keeps writing to, and is left alone.
const SETTLED: Duration = Duration::from_secs(20);
const LEAVE_ALONE: Duration = Duration::from_secs(60);
/// Every page a machine writes after a point costs it, so a point has to last. One that is undone faster than this
/// is not repeated before this time is over, and then only after twice as long each time. The machine may come to
/// rest one day, so it is never given up for good.
const TO_LAST: Duration = Duration::from_secs(600);
const AT_MOST: Duration = Duration::from_secs(4 * 3600);
/// A machine that was still loading when its first point was taken looks just like one that never rests. So each gets
/// one more point this soon, and only what comes back after that one counts against it.
const SECOND_CHANCE: Duration = Duration::from_secs(120);
/// A smaller point says more about its overhead than about the way to the pool.
const TELLS_SPEED_MIB: u64 = 128;

#[derive(Clone, Copy, Debug, Default)]
struct Known {
    point_at: Option<Instant>,
    /// What it had unsaved again once it had settled after a point: the part that a point cannot free.
    busy_mib: Option<u64>,
    /// What the last point kept.
    kept_mib: u64,
    /// How many points in a row did not last.
    in_vain: u32,
    /// Whether it has had its second chance. It gets a new one once a point has lasted.
    had_chance: bool,
}

impl Known {
    fn lasted(&self, mib: u64) -> bool {
        self.point_at.is_none() || mib < self.kept_mib.div_ceil(2) || mib > 2 * self.kept_mib
    }

    /// Whether another point of it may be taken, now that it has `mib` unsaved.
    fn may(&self, now: Instant, mib: u64) -> bool {
        let Some(at) = self.point_at else { return true };
        let wait = if !self.lasted(mib) {
            TO_LAST.saturating_mul(2u32.saturating_pow(self.in_vain)).min(AT_MOST)
        } else if mib > 2 * self.kept_mib {
            // That is not what it had before, written again, but new.
            LEAVE_ALONE
        } else {
            // The part that came back, against the part of the time that is over: at this pace, would it last?
            TO_LAST.mul_f64(mib as f64 / self.kept_mib.max(1) as f64)
        };
        let wait = if self.had_chance { wait } else { wait.min(SECOND_CHANCE) };
        now >= at + wait.max(LEAVE_ALONE)
    }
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
        let guessed = self.told.is_none() && self.speeds.is_empty();
        if (all as f64) < fits as f64 * if guessed { BEGIN_UNMEASURED_AT } else { BEGIN_AT } {
            return Next::Fits;
        }
        let best = unsaved
            .iter()
            .filter_map(|(id, &mib)| {
                let known = self.known.get(id).copied().unwrap_or_default();
                if !known.may(now, mib) {
                    return None;
                }
                // One that is tried again after long may have changed: what it kept writing to then says nothing now.
                let busy = known.busy_mib.filter(|_| known.lasted(mib)).unwrap_or(0);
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

    /// A point was taken of a machine that had `mib` unsaved. It was in the pool after `took`, or could not be kept.
    pub fn pointed(&mut self, now: Instant, id: &str, mib: u64, took: Option<Duration>) {
        let before = self.known.get(id).copied().unwrap_or_default();
        let lasted = before.lasted(mib);
        let long = before.point_at.is_some_and(|at| now >= at + TO_LAST);
        self.known.insert(
            id.to_owned(),
            Known {
                point_at: Some(now),
                busy_mib: None,
                kept_mib: mib,
                // The second chance itself is not held against it.
                in_vain: if lasted || !before.had_chance {
                    0
                } else {
                    before.in_vain + 1
                },
                had_chance: before.point_at.is_some() && !(lasted && long),
            },
        );
        if let Some(took) = took.filter(|_| mib >= TELLS_SPEED_MIB) {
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
        assert_eq!(
            guard.next(now, &unsaved(&[("a", 900), ("b", 1000), ("c", 30)])),
            Next::Point("b".into())
        );
        guard.pointed(now, "b", 1000, Some(Duration::from_secs(5)));
        // It writes again at once, and still another one goes next.
        assert_eq!(
            guard.next(now, &unsaved(&[("a", 900), ("b", 990), ("c", 30)])),
            Next::Point("a".into())
        );
        guard.pointed(now, "a", 900, Some(Duration::from_secs(5)));
        // 1,920 MiB is more than it likes and still fits.
        assert_eq!(
            guard.next(now, &unsaved(&[("a", 900), ("b", 990), ("c", 30)])),
            Next::Fits
        );
    }

    /// How often a machine is pointed in `hours`, that writes `mib_s` until it has written to all of `mib` again.
    fn points_of(mib: u64, mib_s: f64, hours: u64) -> usize {
        let (mut guard, begun, mut last, mut points) = (guard(), Instant::now(), None, 0);
        for look in 0..hours * 1800 {
            let now = begun + Duration::from_secs(2 * look);
            let has = last.map_or(mib, |last: Instant| ((now - last).as_secs_f64() * mib_s) as u64);
            let has = has.min(mib);
            // The other one writes to all of its memory again within a moment.
            match guard.next(now, &unsaved(&[("one", has), ("other", 1500)])) {
                Next::Point(id) if id == "one" => {
                    guard.pointed(now, "one", has, Some(Duration::from_secs(20)));
                    (last, points) = (Some(now), points + 1);
                }
                Next::Point(id) => guard.pointed(now, &id, 1500, Some(Duration::from_secs(12))),
                Next::Fits | Next::TooMuch => {}
            }
        }
        points
    }

    #[tokio::test(start_paused = true)]
    async fn a_machine_that_never_rests_is_tried_ever_more_rarely() {
        // At once, after 2 minutes, then after 10, 20, 40 and 80, and one more for the slowest. Every minute would be
        // 240.
        for mib_s in [8.0, 16.0, 30.0, 400.0] {
            let points = points_of(2400, mib_s, 4);
            assert!((1..=7).contains(&points), "{mib_s} MiB/s: {points}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn machines_that_were_still_loading_get_another_point_soon() {
        // Five machines load 1,000 MiB each in a minute, and then rest. All that fits is 2,100 MiB.
        let (mut guard, begun) = (guard(), Instant::now());
        let mut kept: BTreeMap<String, u64> = (0..5).map(|n| (format!("m{n}"), 0)).collect();
        let (mut free_at, mut safe_since) = (begun, None);
        for second in 0..600 {
            let now = begun + Duration::from_secs(second);
            let loaded = 1000 * second.min(60) / 60;
            if now < free_at {
                continue;
            }
            let has: BTreeMap<String, u64> = kept.iter().map(|(id, kept)| (id.clone(), loaded - kept)).collect();
            match guard.next(now, &has) {
                Next::Point(id) => {
                    let took = Duration::from_secs(has[&id] / 100 + 1);
                    guard.pointed(now, &id, has[&id], Some(took));
                    kept.insert(id, loaded);
                    (free_at, safe_since) = (now + took, None);
                }
                Next::Fits if second > 60 => _ = safe_since.get_or_insert(second),
                Next::Fits | Next::TooMuch => safe_since = None,
            }
        }
        assert!(safe_since.is_some_and(|second| second < 300), "{safe_since:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_server_that_no_point_helps_is_said_not_to_be_safe() {
        let mut guard = guard();
        let begun = Instant::now();
        let all = unsaved(&[("busy", 2500)]);
        assert_eq!(guard.next(begun, &all), Next::Point("busy".into()));
        guard.pointed(begun, "busy", 2500, Some(Duration::from_secs(25)));
        for after in [21, 90, 119] {
            assert_eq!(guard.next(begun + Duration::from_secs(after), &all), Next::TooMuch);
        }
        // Its second chance, and then none for ten minutes.
        let second = begun + Duration::from_secs(120);
        assert_eq!(guard.next(second, &all), Next::Point("busy".into()));
        guard.pointed(second, "busy", 2500, Some(Duration::from_secs(25)));
        for after in [21, 120, 599] {
            assert_eq!(guard.next(second + Duration::from_secs(after), &all), Next::TooMuch);
        }
        assert_eq!(
            guard.next(second + Duration::from_secs(600), &all),
            Next::Point("busy".into())
        );
    }

    #[tokio::test(start_paused = true)]
    async fn of_two_that_free_as_much_the_calmer_one_goes() {
        let mut guard = guard();
        let begun = Instant::now();
        for id in ["calm", "hot"] {
            guard.pointed(begun, id, 4000, None);
        }
        guard.next(begun + Duration::from_secs(20), &unsaved(&[("calm", 10), ("hot", 600)]));
        let later = unsaved(&[("calm", 810), ("hot", 1400)]);
        assert_eq!(
            guard.next(begun + Duration::from_secs(300), &later),
            Next::Point("calm".into())
        );
    }

    #[test]
    fn what_was_told_is_only_lowered_by_measuring_and_a_guess_is_replaced() {
        let now = Instant::now();
        let mut told = guard();
        told.pointed(now, "a", 1000, Some(Duration::from_secs(2)));
        assert_eq!(told.save_mib_s(), 100.0);
        for _ in 0..3 {
            told.pointed(now, "a", 1000, Some(Duration::from_secs(20)));
        }
        assert_eq!(told.save_mib_s(), 40.0);
        let mut guessed = Guard::new(Settings::new(Duration::from_secs(30)), None);
        assert_eq!(guessed.save_mib_s(), 250.0);
        guessed.pointed(now, "a", 10, Some(Duration::from_secs(1)));
        assert_eq!(guessed.save_mib_s(), 250.0);
        guessed.pointed(now, "a", 1000, Some(Duration::from_secs(1)));
        assert_eq!(guessed.save_mib_s(), 800.0);
    }
}
