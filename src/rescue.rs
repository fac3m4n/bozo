//! Emptying a server by a deadline.
//!
//! A live move keeps a machine running, but cannot be taken back once begun. Hibernating stops it for a while, but
//! needs only the pool, and is quick. So machines are moved while there is time, and at every moment enough time is
//! kept back to hibernate all that have not left. When that time comes, everything still waiting is hibernated.
//! Machines that sleep are woken elsewhere once the server holds nothing that could be lost.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use serde::Serialize;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, sleep_until, timeout, timeout_at};

use crate::cluster::{Cluster, Did, Subject, Whereabouts};
use crate::pace::Pace;

#[derive(Clone, Debug)]
pub struct Settings {
    /// From now until the server is gone.
    pub notice: Duration,
    /// Kept free at the end, for what nobody foresaw.
    pub margin: Duration,
    /// How fast the server saves memory to the pool, all machines together.
    pub save_mib_s: f64,
    /// What a hibernation takes beside its memory.
    pub save_overhead: Duration,
    /// How fast one live move goes, until moves have been timed.
    pub move_mib_s: f64,
    pub moves_at_first: usize,
    pub moves_at_most: usize,
    pub sleeps_at_once: usize,
    pub wakes_at_once: usize,
    /// How long to go on trying to wake machines once the server is empty.
    pub wake_for: Duration,
}

impl Settings {
    pub fn new(notice: Duration) -> Self {
        Self {
            notice,
            margin: (notice / 10).clamp(Duration::from_secs(2), Duration::from_secs(10)),
            save_mib_s: 250.0,
            save_overhead: Duration::from_secs(2),
            move_mib_s: 100.0,
            moves_at_first: 3,
            moves_at_most: 16,
            sleeps_at_once: 32,
            wakes_at_once: 4,
            wake_for: Duration::from_secs(120),
        }
    }

    fn to_save(&self, mib: u64) -> Duration {
        if mib == 0 {
            return Duration::ZERO;
        }
        self.save_overhead + Duration::from_secs_f64(mib as f64 / self.save_mib_s)
    }
}

/// What a rescue says as it goes, one JSON line each.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Event {
    Began { machines: usize, mib: u64, deadline_s: f64 },
    Moved { machine: String, took_s: f64 },
    MoveFailed { machine: String, why: String },
    Sleeping { waiting: usize, moving: usize },
    Slept { machine: String, took_s: f64 },
    SleepFailed { machine: String, why: String },
    Empty,
    Woke { machine: String, took_s: f64 },
}

/// How a rescue ended.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub machines: usize,
    /// Never stopped, and runs on another worker.
    pub moved: usize,
    /// Slept, and runs on another worker again.
    pub woken: usize,
    /// Safe in the pool, and waits for room.
    pub asleep: usize,
    /// Still on the server when its time was up, or without its memory.
    pub lost: Vec<String>,
    /// When the server held none of them any more.
    pub empty_after_s: Option<f64>,
}

enum Over {
    Move(Subject, Duration, Did),
    Sleep(Subject, Duration, Did),
}

/// Gets every machine off `worker` in time. `say` is told of each step with the seconds since the start.
pub async fn rescue<C: Cluster>(
    cluster: &C,
    worker: &str,
    settings: &Settings,
    mut say: impl FnMut(f64, Event),
) -> anyhow::Result<Report> {
    let begun = Instant::now();
    let deadline = begun + settings.notice.saturating_sub(settings.margin);
    // Failing to fence is no reason to leave the machines there: at worst one more arrives.
    let _ = timeout(Duration::from_secs(3), cluster.fence(worker)).await;
    let all = cluster.machines_on(worker).await?;
    say(
        begun.elapsed().as_secs_f64(),
        Event::Began {
            machines: all.len(),
            mib: all.iter().map(|one| one.memory_mib).sum(),
            deadline_s: (deadline - begun).as_secs_f64(),
        },
    );

    // Small ones first: the most machines that never stop.
    let mut ordered = all.clone();
    ordered.sort_by_key(|one| (one.memory_mib, one.id.clone()));
    let (only_sleep, may_move): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|one| one.only_sleep);
    let mut waiting: VecDeque<Subject> = may_move.into();
    let mut to_sleep: VecDeque<Subject> = only_sleep.into();
    let mut moving: BTreeMap<String, u64> = BTreeMap::new();
    let mut saving: BTreeMap<String, u64> = BTreeMap::new();
    let mut slept: Vec<Subject> = Vec::new();
    let mut under_way: JoinSet<Over> = JoinSet::new();
    let mut pace = Pace::new(settings.moves_at_first, settings.moves_at_most, begun.elapsed());
    let mut slowest_mib_s = settings.move_mib_s;
    let mut timed = false;
    let mut moved = 0;

    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        // All that would have to be saved if every move under way failed at once.
        let at_risk: u64 = waiting.iter().chain(&to_sleep).map(|one| one.memory_mib).sum::<u64>()
            + moving.values().sum::<u64>()
            + saving.values().sum::<u64>();
        let sleep_at = deadline.checked_sub(settings.to_save(at_risk)).unwrap_or(now);

        // A move is begun only when it would be over, twice as slow as the slowest so far, before that time.
        while moving.len() < pace.at_once() {
            let fits = waiting.front().is_some_and(|one| {
                let long = Duration::from_secs_f64(2.0 * one.memory_mib as f64 / slowest_mib_s);
                now + long <= sleep_at
            });
            if !fits {
                break;
            }
            let Some(one) = waiting.pop_front() else { break };
            moving.insert(one.id.clone(), one.memory_mib);
            let cluster = cluster.clone();
            under_way.spawn(async move {
                let from = Instant::now();
                let did = cluster.move_away(&one.id).await;
                Over::Move(one, from.elapsed(), did)
            });
        }
        // The rest cannot be moved in time: it is hibernated now, not at the last moment.
        if moving.len() < pace.at_once() && !waiting.is_empty() {
            say(
                begun.elapsed().as_secs_f64(),
                Event::Sleeping { waiting: waiting.len(), moving: moving.len() },
            );
            to_sleep.extend(waiting.drain(..));
        }
        while saving.len() < settings.sleeps_at_once {
            let Some(one) = to_sleep.pop_front() else { break };
            saving.insert(one.id.clone(), one.memory_mib);
            let cluster = cluster.clone();
            under_way.spawn(async move {
                let from = Instant::now();
                let did = cluster.sleep(&one.id).await;
                Over::Sleep(one, from.elapsed(), did)
            });
        }
        if under_way.is_empty() {
            break;
        }

        let over = tokio::select! {
            over = under_way.join_next() => over,
            // Waiting ones are looked at again when their time comes, though no move has ended by then.
            () = sleep_until(sleep_at.max(now + Duration::from_millis(50))), if !waiting.is_empty() => continue,
            () = sleep_until(deadline) => break,
        };
        let at = begun.elapsed();
        match over {
            Some(Ok(Over::Move(one, took, did))) => {
                moving.remove(&one.id);
                match did {
                    Did::Done => {
                        let mib_s = one.memory_mib as f64 / took.as_secs_f64().max(0.001);
                        slowest_mib_s = if timed { slowest_mib_s.min(mib_s) } else { mib_s };
                        timed = true;
                        pace.moved(one.memory_mib, at);
                        moved += 1;
                        say(at.as_secs_f64(), Event::Moved { machine: one.name, took_s: took.as_secs_f64() });
                    }
                    Did::NoRoom => {
                        say(at.as_secs_f64(), Event::MoveFailed { machine: one.name.clone(), why: "no worker has room".into() });
                        to_sleep.push_back(one);
                    }
                    Did::Not(why) => {
                        pace.called_off(at);
                        say(at.as_secs_f64(), Event::MoveFailed { machine: one.name.clone(), why });
                        to_sleep.push_back(one);
                    }
                }
            }
            Some(Ok(Over::Sleep(one, took, did))) => {
                saving.remove(&one.id);
                match did {
                    Did::Done => {
                        say(at.as_secs_f64(), Event::Slept { machine: one.name.clone(), took_s: took.as_secs_f64() });
                        slept.push(one);
                    }
                    Did::NoRoom | Did::Not(_) => {
                        let why = if let Did::Not(why) = did { why } else { "the pool has no room".into() };
                        say(at.as_secs_f64(), Event::SleepFailed { machine: one.name.clone(), why });
                        // Never given up before the deadline, and never in a busy loop.
                        sleep(Duration::from_millis(100)).await;
                        to_sleep.push_back(one);
                    }
                }
            }
            // A task that panicked: its machine is looked for at the end, like every other.
            Some(Err(_)) | None => {}
        }
    }

    let empty = under_way.is_empty() && waiting.is_empty() && to_sleep.is_empty();
    let empty_after_s = empty.then(|| begun.elapsed().as_secs_f64());
    if empty {
        say(begun.elapsed().as_secs_f64(), Event::Empty);
    } else {
        // What is under way may still make it: the margin is theirs.
        let gone = begun + settings.notice;
        while let Ok(Some(over)) = timeout_at(gone, under_way.join_next()).await {
            match over {
                Ok(Over::Move(_, _, Did::Done)) => moved += 1,
                Ok(Over::Sleep(one, _, Did::Done)) => slept.push(one),
                _ => {}
            }
        }
        under_way.abort_all();
    }

    let woken = wake(cluster, slept, settings, |event| say(begun.elapsed().as_secs_f64(), event)).await;

    // What counts is what the cluster says, not what we think we did.
    let (mut asleep, mut lost, mut elsewhere) = (0, Vec::new(), 0);
    for one in &all {
        match cluster.whereabouts(&one.id).await {
            Ok(Whereabouts::On(on)) if on != worker => elsewhere += 1,
            Ok(Whereabouts::Asleep) => asleep += 1,
            Ok(Whereabouts::On(_) | Whereabouts::Lost(_)) | Err(_) => lost.push(one.name.clone()),
        }
    }
    let woken = woken.min(elsewhere);
    Ok(Report {
        machines: all.len(),
        moved: moved.min(elsewhere - woken),
        woken,
        asleep,
        lost,
        empty_after_s,
    })
}

async fn wake<C: Cluster>(
    cluster: &C,
    slept: Vec<Subject>,
    settings: &Settings,
    mut say: impl FnMut(Event),
) -> usize {
    let until = Instant::now() + settings.wake_for;
    let mut waiting: VecDeque<Subject> = slept.into();
    let mut under_way = JoinSet::new();
    let mut woken = 0;
    loop {
        while under_way.len() < settings.wakes_at_once {
            let Some(one) = waiting.pop_front() else { break };
            let cluster = cluster.clone();
            under_way.spawn(async move {
                let from = Instant::now();
                let did = cluster.wake(&one.id).await;
                if did != Did::Done {
                    // Room comes when somebody makes it, not by asking faster.
                    sleep(Duration::from_secs(2)).await;
                }
                (one, from.elapsed(), did)
            });
        }
        match timeout_at(until, under_way.join_next()).await {
            Ok(Some(Ok((one, took, Did::Done)))) => {
                woken += 1;
                say(Event::Woke { machine: one.name, took_s: took.as_secs_f64() });
            }
            Ok(Some(Ok((one, _, _)))) => waiting.push_back(one),
            Ok(Some(Err(_))) => {}
            Ok(None) | Err(_) => return woken,
        }
    }
}
