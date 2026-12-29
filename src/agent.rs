//! What runs on every worker: it hears the notice for its own server, and looks after machines that others left asleep.
//!
//! A rescue may run on the very server that is about to go, and end with it before every machine it hibernated is
//! awake again. So each such machine carries a mark in Virtax itself ([`crate::virtax::MARK`]), and one of the agents
//! that are left wakes it. Nothing is kept anywhere else.

use std::time::Duration;

use tokio::time::{MissedTickBehavior, interval};

use crate::notice::{Source, Watch};
use crate::rescue::{Event, Report, Settings, rescue};
use crate::virtax::Virtax;

const LOOK_EVERY: Duration = Duration::from_secs(1);
const TEND_EVERY: Duration = Duration::from_secs(5);

/// What an agent says as it goes.
#[derive(Debug)]
pub enum Said {
    Notice(Duration),
    Step(f64, Event),
    Ended(Report),
    Woken(Vec<String>),
    /// Something went wrong that it goes on after.
    Trouble(String),
}

/// Runs until it is stopped. `settings` makes a rescue's settings from the time a notice leaves.
pub async fn run(
    cluster: Virtax,
    worker: String,
    source: Source,
    settings: impl Fn(Duration) -> Settings,
    say: impl Fn(Said) + Send + Sync + Clone + 'static,
) -> anyhow::Result<()> {
    let mut watch = Watch::new(source)?;
    let tending = tokio::spawn(tend(cluster.clone(), worker.clone(), say.clone()));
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
        match rescue(&cluster, &worker, &settings(left), |at, event| {
            say(Said::Step(at, event))
        })
        .await
        {
            Ok(report) => say(Said::Ended(report)),
            Err(error) => say(Said::Trouble(format!("the rescue could not be done: {error:#}"))),
        }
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
    }
}
