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
    /// How fast the server sends memory to others, all moves together, until moves have been timed.
    pub send_mib_s: f64,
    /// A move is begun only when it would be over in time though it took so many times as long as reckoned.
    pub doubt_calm: f64,
    /// The same for a machine that is busy, or does not say. Our lab saw busy ones take up to twice as long.
    pub doubt_busy: f64,
    /// How long machines may take to say how they are doing.
    pub ask_for: Duration,
    pub moves_at_first: usize,
    /// Moves that choke each other cannot be taken back either, so this is never found out by trying. Our lab moved
    /// 6 at once well, and 22 at once not at all.
    pub moves_at_most: usize,
    pub sleeps_at_once: usize,
    /// So many are hibernated first where a wrong idea of the speed could cost machines, to see how fast it goes.
    pub sleeps_to_measure: usize,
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
            send_mib_s: 50.0,
            doubt_calm: 2.0,
            doubt_busy: 4.0,
            ask_for: Duration::from_secs(2),
            moves_at_first: 3,
            moves_at_most: 6,
            sleeps_at_once: 32,
            sleeps_to_measure: 4,
            wakes_at_once: 4,
            wake_for: Duration::from_secs(120),
        }
    }

    fn to_save(&self, mib: u64, mib_s: f64) -> Duration {
        if mib == 0 {
            return Duration::ZERO;
        }
        self.save_overhead + Duration::from_secs_f64(mib as f64 / mib_s)
    }
}

/// What a rescue says as it goes, one JSON line each.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Event {
    Began {
        machines: usize,
        mib: u64,
        deadline_s: f64,
    },
    /// How many machines said how they are doing, how many of those are busy, and what all have to carry.
    Asked {
        said: usize,
        busy: usize,
        carry_mib: u64,
    },
    Moved {
        machine: String,
        took_s: f64,
    },
    MoveFailed {
        machine: String,
        why: String,
    },
    /// So many programs have waited for each of the server's processors for a while. Moves would crawl, so all machines are hibernated at once: each one that
    /// stops leaves more time for saving the others.
    Overloaded {
        queue: f64,
    },
    /// These cannot be moved in time any more, and are hibernated.
    Sleeping {
        machines: Vec<String>,
        moving: usize,
    },
    Slept {
        machine: String,
        took_s: f64,
    },
    SleepFailed {
        machine: String,
        why: String,
    },
    /// It stopped by itself, or somebody stopped it. It has no memory left to rescue.
    Stopped {
        machine: String,
    },
    /// No machine is on the server any more.
    Empty,
    /// The cluster says that the server holds nothing at all: it can go.
    Clear,
    WakeFailed {
        machine: String,
        why: String,
    },
    Woke {
        machine: String,
        took_s: f64,
    },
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
    /// Stopped during the rescue, by itself or by somebody else.
    pub stopped: Vec<String>,
    /// Still on the server when its time was up.
    pub lost: Vec<String>,
    /// When the server held none of them any more.
    pub empty_after_s: Option<f64>,
    /// When the cluster said that it held nothing at all, unsaved writes to disks included.
    pub clear_after_s: Option<f64>,
}

const TELLS_SPEED_MIB: f64 = 256.0;

/// A server on which more programs than this wait for each processor is overloaded. 100 machines on
/// 2 processors made it 30 to 40, and 24 machines on 3 processors up to 6.
const QUEUE: f64 = 10.0;

/// How long each step of finding out how fast a server can send takes.
const STEP: Duration = Duration::from_millis(500);
/// A server that seemed full is tried with more again after this long: something else may have been in the way.
const FULL_FOR: Duration = Duration::from_secs(3);
/// More machines at once are worth it while they make it this much faster.
const FASTER: f64 = 1.2;

/// How fast a server can send, found by saving ever more machines at once until that makes it no faster.
///
/// What a few machines reach says nothing yet: each is slow by itself, and the server may have room for many more.
struct Sending {
    at_once: usize,
    /// What `at_once` was before it was last raised.
    before: usize,
    since: Option<(Instant, f64)>,
    most_mib_s: Option<f64>,
    /// Since when more at once made it no faster.
    full: Option<Instant>,
}

impl Sending {
    fn look(&mut self, now: Instant, sent_mib: Option<f64>, saving: usize) {
        let Some(sent_mib) = sent_mib.filter(|_| saving > 0) else {
            self.since = None;
            return;
        };
        let (at, then) = *self.since.get_or_insert((now, sent_mib));
        if now - at < STEP {
            return;
        }
        self.since = Some((now, sent_mib));
        let mib_s = (sent_mib - then) / (now - at).as_secs_f64();
        match self.most_mib_s {
            // With fewer than were allowed, it is no wonder that it is no faster.
            Some(most) if mib_s < most * FASTER => {
                if self.full.is_some_and(|full| now - full >= FULL_FOR) {
                    self.full = None;
                } else if self.full.is_none() && saving >= self.at_once {
                    // The last ones made it no faster. They only make each other end later.
                    self.full = Some(now);
                    self.at_once = self.before;
                }
            }
            _ => self.full = None,
        }
        self.most_mib_s = Some(self.most_mib_s.map_or(mib_s, |most| most.max(mib_s)));
        // Only as many more as there is reason for: what is begun cannot be taken back.
        if self.full.is_none() && saving >= self.at_once {
            self.before = self.at_once;
            self.at_once += self.at_once.div_ceil(2);
        }
    }

    /// What the server can do, once that is known.
    fn mib_s(&self) -> Option<f64> {
        self.most_mib_s.filter(|_| self.full.is_some())
    }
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

    let (mut ordered, queue) = if all.is_empty() {
        (Vec::new(), None)
    } else {
        tokio::join!(ask(cluster, all.clone(), settings.ask_for), cluster.queue())
    };
    let overloaded = queue.is_some_and(|queue| queue > QUEUE);
    say(
        begun.elapsed().as_secs_f64(),
        Event::Asked {
            said: ordered.iter().filter(|one| one.load.is_some()).count(),
            busy: ordered.iter().filter(|one| one.load.is_some() && !one.calm()).count(),
            carry_mib: ordered.iter().map(Subject::carries_mib).sum(),
        },
    );
    // Calm ones first, and of those the small ones: the most machines that never stop.
    ordered.sort_by_key(|one| (!one.calm(), one.carries_mib(), one.id.clone()));
    if let Some(queue) = queue.filter(|_| overloaded) {
        say(begun.elapsed().as_secs_f64(), Event::Overloaded { queue });
    }
    let (only_sleep, may_move): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|one| one.only_sleep || overloaded);
    let mut waiting: VecDeque<Subject> = may_move.into();
    let mut to_sleep: VecDeque<Subject> = only_sleep.into();
    let mut moving: BTreeMap<String, u64> = BTreeMap::new();
    let mut saving: BTreeMap<String, u64> = BTreeMap::new();
    let mut slept: Vec<Subject> = Vec::new();
    let mut under_way: JoinSet<Over> = JoinSet::new();
    let mut pace = Pace::new(settings.moves_at_first, settings.moves_at_most, begun.elapsed());
    let mut send_mib_s = settings.send_mib_s;
    let (mut first_move, mut moved_mib) = (None, 0);
    // Never taken for faster than we were told, only for slower: a server is slow on just the day it is taken back.
    let mut save_mib_s;
    let (mut saved_mib, mut saved_for, mut saving_since) = (0, Duration::ZERO, None);
    let mut moved = 0;
    let mut by_saves_mib_s = None::<f64>;
    let mut sending = Sending {
        at_once: settings.sleeps_to_measure,
        before: settings.sleeps_to_measure,
        since: None,
        most_mib_s: None,
        full: None,
    };

    loop {
        // On the server itself it is known what every machine has not saved, and that grows until it is hibernated.
        // Elsewhere all that a machine uses is counted.
        let unsaved = cluster.unsaved().await;
        let left_mib = |one: &Subject| {
            let known = unsaved.as_ref().and_then(|unsaved| unsaved.get(&one.id));
            known.map_or(one.carries_mib(), |&mib| mib.clamp(1, one.memory_mib.max(1)))
        };
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        // What is told may be wrong. The server's own count says better how fast it is than the saves that are over.
        let sent_mib = cluster.sent_mib().await;
        sending.look(now, sent_mib, saving.len());
        let measured = if sent_mib.is_some() {
            sending.mib_s()
        } else {
            by_saves_mib_s
        };
        save_mib_s = settings.save_mib_s.min(measured.unwrap_or(f64::MAX)).max(1.0);
        // All that would have to be saved if every move under way failed at once.
        let at_risk: u64 = waiting.iter().chain(&to_sleep).map(left_mib).sum::<u64>()
            + moving.values().sum::<u64>()
            + saving.values().sum::<u64>();
        let sleep_at = deadline
            .checked_sub(settings.to_save(at_risk, save_mib_s))
            .unwrap_or(now);

        // A move cannot be taken back, so it is begun only when it would be over before that time even if it took
        // much longer than reckoned.
        let long = |one: &Subject, beside: u64| {
            let doubt = if one.calm() {
                settings.doubt_calm
            } else {
                settings.doubt_busy
            };
            Duration::from_secs_f64(doubt * (beside + one.carries_mib()) as f64 / send_mib_s)
        };
        // Those that would not make it even with the server to themselves are hibernated now, not at the last moment.
        // How fast the server sends is not known before a move has been timed: until then calm ones wait for that,
        // as long as there is time to hibernate them after all.
        // Where no move is under way and none can begin, there is nothing to wait for.
        let timing = !moving.is_empty() || waiting.iter().any(|one| now + long(one, 0) <= sleep_at);
        let (may, cannot): (VecDeque<_>, VecDeque<_>) = waiting.drain(..).partition(|one| {
            if moved_mib == 0 && one.calm() && timing {
                now < sleep_at
            } else {
                now + long(one, 0) <= sleep_at
            }
        });
        waiting = may;
        if !cannot.is_empty() {
            say(
                begun.elapsed().as_secs_f64(),
                Event::Sleeping {
                    machines: cannot.iter().map(|one| one.name.clone()).collect(),
                    moving: moving.len(),
                },
            );
            to_sleep.extend(cannot);
        }
        // The rest go as soon as there is room on the way beside what is under way already.
        // Hibernations take their part of it too.
        while moving.len() + saving.len() < pace.at_once()
            && waiting
                .front()
                .is_some_and(|one| now + long(one, moving.values().sum()) <= sleep_at)
        {
            let Some(one) = waiting.pop_front() else { break };
            moving.insert(one.id.clone(), one.carries_mib());
            first_move.get_or_insert(now);
            let cluster = cluster.clone();
            under_way.spawn(async move {
                let from = Instant::now();
                let did = cluster.move_away(&one.id).await;
                Over::Move(one, from.elapsed(), did)
            });
        }
        let look_again = if moved_mib == 0 {
            sleep_at
        } else {
            waiting
                .iter()
                .filter_map(|one| sleep_at.checked_sub(long(one, 0)))
                .min()
                .unwrap_or(sleep_at)
        };
        let look_again = if unsaved.is_some() {
            look_again.min(now + Duration::from_millis(250))
        } else {
            look_again
        };
        // Saved side by side they all end at the same time. Where there is no time for all, that would be none of
        // them, so only as many are begun as will be over, the small ones first: the most machines that are saved.
        to_sleep
            .make_contiguous()
            .sort_by_key(|one| (left_mib(one), one.id.clone()));
        let time = (deadline - now).saturating_sub(settings.save_overhead);
        let fits_mib = (time.as_secs_f64() * save_mib_s) as u64;
        // Were it much slower than thought, would there still be time for all? Then there is no need to measure first.
        let sure = at_risk as f64 <= 0.4 * fits_mib as f64;
        let at_once = if sent_mib.is_none() || sure || overloaded {
            settings.sleeps_at_once
        } else {
            settings.sleeps_at_once.min(sending.at_once)
        };
        while saving.len() < at_once {
            let begun_mib: u64 = saving.values().sum();
            if !saving.is_empty() && to_sleep.front().is_some_and(|one| begun_mib + left_mib(one) > fits_mib) {
                break;
            }
            let Some(one) = to_sleep.pop_front() else { break };
            saving.insert(one.id.clone(), left_mib(&one));
            saving_since.get_or_insert(now);
            let cluster = cluster.clone();
            under_way.spawn(async move {
                let from = Instant::now();
                let did = cluster.sleep(&one.id).await;
                if matches!(did, Did::NoRoom | Did::Not(_)) {
                    // It is tried again until the deadline, but not in a busy loop.
                    sleep(Duration::from_millis(200)).await;
                }
                Over::Sleep(one, from.elapsed(), did)
            });
        }
        if under_way.is_empty() && waiting.is_empty() {
            break;
        }

        let over = tokio::select! {
            over = under_way.join_next(), if !under_way.is_empty() => over,
            // Waiting ones are looked at again when their time comes, though no move has ended by then.
            () = sleep_until(look_again.max(now + Duration::from_millis(50))),
                if !waiting.is_empty() || (unsaved.is_some() && !to_sleep.is_empty()) => continue,
            () = sleep_until(deadline) => break,
        };
        let at = begun.elapsed();
        match over {
            Some(Ok(Over::Move(one, took, did))) => {
                moving.remove(&one.id);
                match did {
                    Did::Done => {
                        // What is still under way is not counted, so this errs to the slow side.
                        moved_mib += one.carries_mib();
                        if let Some(first) = first_move {
                            send_mib_s = moved_mib as f64 / first.elapsed().as_secs_f64().max(0.001);
                        }
                        pace.moved(one.carries_mib(), at);
                        moved += 1;
                        say(
                            at.as_secs_f64(),
                            Event::Moved {
                                machine: one.name,
                                took_s: took.as_secs_f64(),
                            },
                        );
                    }
                    Did::NoRoom => {
                        say(
                            at.as_secs_f64(),
                            Event::MoveFailed {
                                machine: one.name.clone(),
                                why: "no worker has room".into(),
                            },
                        );
                        to_sleep.push_back(one);
                    }
                    Did::Gone => say(at.as_secs_f64(), Event::Stopped { machine: one.name }),
                    Did::Not(why) => {
                        pace.called_off(at);
                        say(
                            at.as_secs_f64(),
                            Event::MoveFailed {
                                machine: one.name.clone(),
                                why,
                            },
                        );
                        to_sleep.push_back(one);
                    }
                }
            }
            Some(Ok(Over::Sleep(one, took, did))) => {
                let mib = saving.remove(&one.id).unwrap_or(0);
                // Only the time in which something was being saved counts.
                let busy_for = saved_for + saving_since.map_or(Duration::ZERO, |since: Instant| since.elapsed());
                if saving.is_empty() {
                    (saved_for, saving_since) = (busy_for, None);
                }
                match did {
                    Did::Done => {
                        // They are saved side by side and end together, so what is under way counts for half.
                        saved_mib += mib;
                        let so_far = saved_mib as f64 + saving.values().sum::<u64>() as f64 / 2.0;
                        let sending_for = busy_for.saturating_sub(settings.save_overhead).as_secs_f64();
                        // A little memory says more about the overhead than about the way to the pool.
                        if so_far >= TELLS_SPEED_MIB {
                            by_saves_mib_s = Some(so_far / sending_for.max(0.001));
                        }
                        say(
                            at.as_secs_f64(),
                            Event::Slept {
                                machine: one.name.clone(),
                                took_s: took.as_secs_f64(),
                            },
                        );
                        slept.push(one);
                    }
                    Did::Gone => say(at.as_secs_f64(), Event::Stopped { machine: one.name }),
                    Did::NoRoom | Did::Not(_) => {
                        let why = if let Did::Not(why) = did {
                            why
                        } else {
                            "the pool has no room".into()
                        };
                        say(
                            at.as_secs_f64(),
                            Event::SleepFailed {
                                machine: one.name.clone(),
                                why,
                            },
                        );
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

    // Machines are woken meanwhile: they are safe, and the server may still have a disk's last writes to push.
    let gone = begun + settings.notice;
    let clear = {
        let (cluster, worker) = (cluster.clone(), worker.to_owned());
        tokio::spawn(async move {
            let said = empty && matches!(timeout_at(gone, cluster.clear(&worker)).await, Ok(Ok(())));
            said.then(|| begun.elapsed().as_secs_f64())
        })
    };

    let woken = wake(cluster, slept, settings, |event| {
        say(begun.elapsed().as_secs_f64(), event)
    })
    .await;

    let clear_after_s = clear.await.ok().flatten();
    if let Some(at) = clear_after_s {
        say(at, Event::Clear);
    }

    // What counts is what the cluster says, not what we think we did.
    let (mut asleep, mut stopped, mut lost, mut elsewhere) = (0, Vec::new(), Vec::new(), 0);
    for one in &all {
        match cluster.whereabouts(&one.id).await {
            Ok(Whereabouts::On(on)) if on != worker => elsewhere += 1,
            Ok(Whereabouts::Asleep) => asleep += 1,
            Ok(Whereabouts::Lost(_)) => stopped.push(one.name.clone()),
            Ok(Whereabouts::On(_)) | Err(_) => lost.push(one.name.clone()),
        }
    }
    let woken = woken.min(elsewhere);
    Ok(Report {
        machines: all.len(),
        moved: moved.min(elsewhere - woken),
        woken,
        asleep,
        stopped,
        lost,
        empty_after_s,
        clear_after_s,
    })
}

/// Asks every machine how it is doing, all at once.
async fn ask<C: Cluster>(cluster: &C, machines: Vec<Subject>, within: Duration) -> Vec<Subject> {
    let mut asked = JoinSet::new();
    for (n, one) in machines.iter().cloned().enumerate() {
        let cluster = cluster.clone();
        asked.spawn(async move { (n, timeout(within, cluster.load(&one)).await.ok().flatten()) });
    }
    let mut machines = machines;
    while let Some(said) = asked.join_next().await {
        if let Ok((n, load)) = said {
            machines[n].load = load;
        }
    }
    machines
}

async fn wake<C: Cluster>(cluster: &C, slept: Vec<Subject>, settings: &Settings, mut say: impl FnMut(Event)) -> usize {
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
                say(Event::Woke {
                    machine: one.name,
                    took_s: took.as_secs_f64(),
                });
            }
            Ok(Some(Ok((_, _, Did::Gone)))) => {}
            Ok(Some(Ok((one, _, did)))) => {
                let why = if let Did::Not(why) = did {
                    why
                } else {
                    "no worker has room".into()
                };
                say(Event::WakeFailed {
                    machine: one.name.clone(),
                    why,
                });
                waiting.push_back(one);
            }
            Ok(Some(Err(_))) => {}
            Ok(None) | Err(_) => return woken,
        }
    }
}
