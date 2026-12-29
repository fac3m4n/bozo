//! What runs on every worker: it hears the notice for its own server, and looks after machines that others left asleep.
//!
//! A rescue may run on the very server that is about to go, and end with it before every machine it hibernated is
//! awake again. So each such machine carries a mark in Virtax itself ([`crate::virtax::MARK`]), and one of the agents
//! that are left wakes it. Nothing is kept anywhere else.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::{Instant, MissedTickBehavior, interval, timeout};

use crate::cluster::Cluster;
use crate::guard::{Guard, MEMORY_LEFT, Next};
use crate::notice::{Source, Watch};
use crate::rescue::{Event, Report, Settings, rescue};
use crate::virtax::Virtax;

const LOOK_EVERY: Duration = Duration::from_secs(1);
const TEND_EVERY: Duration = Duration::from_secs(5);
const GUARD_EVERY: Duration = Duration::from_secs(2);
/// A point that takes longer than this is not waited for: it would have been no help in a notice either.
const POINT_WITHIN: Duration = Duration::from_secs(120);

/// What an agent says as it goes.
#[derive(Debug)]
pub enum Said {
    Notice(Duration),
    Step(f64, Event),
    Ended(Report),
    Woken(Vec<String>),
    /// A point was taken ahead of any notice: of which machine, how many MiB, and how long it took.
    Ahead(String, u64, Duration),
    /// The server has more unsaved than a notice leaves time to save: so many MiB, of which so many fit.
    TooMuch(u64, u64),
    /// A point would be needed, and the server has too little memory left to take one.
    NoMemory(u64, u64),
    /// It all fits again.
    Fits(u64, u64),
    /// Something went wrong that it goes on after.
    Trouble(String),
}

/// Runs until it is stopped. `settings` makes a rescue's settings from the time a notice leaves.
pub async fn run(
    cluster: Virtax,
    worker: String,
    source: Source,
    settings: impl Fn(Duration) -> Settings,
    guard: Option<Guard>,
    say: impl Fn(Said) + Send + Sync + Clone + 'static,
) -> anyhow::Result<()> {
    let mut watch = Watch::new(source)?;
    let tending = tokio::spawn(tend(cluster.clone(), worker.clone(), say.clone()));
    let guard = guard.map(|guard| Arc::new(Mutex::new(guard)));
    let start = || {
        let guard = guard.clone()?;
        Some(tokio::spawn(keep_ahead(cluster.clone(), guard, say.clone())))
    };
    let mut guarding = start();
    let mut looks = interval(LOOK_EVERY);
    looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut trouble = String::new();
    loop {
        looks.tick().await;
        let left = match watch.look().await {
            Ok(left) => {
                trouble.clear();
                left
            }
            Err(error) => {
                // Said once, and not every second.
                let now = format!("cannot look for a notice: {error:#}");
                if now != trouble {
                    say(Said::Trouble(now.clone()));
                    trouble = now;
                }
                None
            }
        };
        let Some(left) = left else { continue };
        say(Said::Notice(left));
        // A point that is under way is given up. What it had to keep is still counted as unsaved.
        if let Some(guarding) = guarding.take() {
            guarding.abort();
        }
        let mut settings = settings(left);
        if let Some(guard) = &guard {
            settings.save_mib_s = guard.lock().unwrap_or_else(PoisonError::into_inner).save_mib_s();
        }
        match rescue(&cluster, &worker, &settings, |at, event| say(Said::Step(at, event))).await {
            Ok(report) => say(Said::Ended(report)),
            Err(error) => say(Said::Trouble(format!("the rescue could not be done: {error:#}"))),
        }
        // The server may stay after all.
        guarding = start();
        if tending.is_finished() {
            anyhow::bail!("the part that wakes machines has ended");
        }
    }
}

async fn tend(cluster: Virtax, worker: String, say: impl Fn(Said)) {
    let mut turns = interval(TEND_EVERY);
    turns.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        turns.tick().await;
        // One agent is enough. Which one follows from what the cluster says of its workers, so nobody has to agree.
        let mine = cluster
            .first_worker()
            .await
            .is_ok_and(|first| first.as_deref() == Some(worker.as_str()));
        if !mine {
            continue;
        }
        match cluster.tend().await {
            Ok(woken) if woken.is_empty() => {}
            Ok(woken) => say(Said::Woken(woken)),
            Err(error) => say(Said::Trouble(format!("cannot look after sleeping machines: {error:#}"))),
        }
        if let Err(error) = cluster.tidy().await {
            say(Said::Trouble(format!("cannot remove old points: {error:#}")));
        }
    }
}

/// Keeps what is unsaved on this server within what a notice leaves time to save.
async fn keep_ahead(cluster: Virtax, guard: Arc<Mutex<Guard>>, say: impl Fn(Said)) {
    let mut turns = interval(GUARD_EVERY);
    turns.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let (mut too_much, mut no_memory) = (false, false);
    loop {
        turns.tick().await;
        let Some(unsaved) = cluster.unsaved().await else {
            continue;
        };
        let (next, fits) = {
            let mut guard = guard.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.next(Instant::now(), &unsaved), guard.fits_mib())
        };
        let all = unsaved.values().sum();
        match next {
            Next::Fits if std::mem::take(&mut too_much) => say(Said::Fits(all, fits)),
            Next::TooMuch if !std::mem::replace(&mut too_much, true) => say(Said::TooMuch(all, fits)),
            Next::Fits | Next::TooMuch => {}
            Next::Point(_) if crate::unsaved::memory_left().is_some_and(|left| left < MEMORY_LEFT) => {
                if !std::mem::replace(&mut no_memory, true) {
                    say(Said::NoMemory(all, fits));
                }
            }
            Next::Point(id) => {
                no_memory = false;
                let mib = unsaved.get(&id).copied().unwrap_or(0);
                let took = match timeout(POINT_WITHIN, cluster.keep(&id, mib)).await {
                    Ok(Ok(took)) => {
                        say(Said::Ahead(id.clone(), mib, took));
                        Some(took)
                    }
                    Ok(Err(error)) => {
                        say(Said::Trouble(format!("no point of {id}: {error:#}")));
                        None
                    }
                    Err(_) => {
                        say(Said::Trouble(format!(
                            "a point of {id} took more than {} s",
                            POINT_WITHIN.as_secs()
                        )));
                        None
                    }
                };
                guard
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .pointed(Instant::now(), &id, mib, took);
            }
        }
    }
}
