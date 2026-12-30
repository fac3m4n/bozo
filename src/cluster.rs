//! What a rescue needs of a cluster, and nothing more.

use std::collections::BTreeMap;
use std::future::Future;

use serde::Serialize;

/// A machine to rescue.
#[derive(Clone, Debug, PartialEq)]
pub struct Subject {
    pub id: String,
    pub name: String,
    /// The most it can have to save or send: all the memory it was given.
    pub memory_mib: u64,
    /// Its owner said, by the label `bozo=sleep`, that it is to be hibernated and never moved live.
    pub only_sleep: bool,
    /// What it said of itself when it was asked; none when it could not say.
    pub load: Option<Load>,
}

/// How a machine is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    /// The memory it uses, its file cache too: all that a move or a hibernation has to carry.
    pub used_mib: u64,
    /// How many processors it keeps busy.
    pub processors: f64,
}

impl Subject {
    /// What a move or a hibernation of it has to carry, at most.
    pub fn carries_mib(&self) -> u64 {
        self.load
            .map_or(self.memory_mib, |load| load.used_mib.min(self.memory_mib))
            .max(1)
    }

    /// Whether it writes so little that a move of it is sure to end. A move sends again what is written meanwhile,
    /// and a machine at rest cannot write much. One that does not say how it is doing is taken for a busy one.
    pub fn calm(&self) -> bool {
        self.load.is_some_and(|load| load.processors < 0.02)
    }
}

/// How an attempt on a machine ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    Done,
    /// No worker has room for it now.
    NoRoom,
    /// It is where it was, and may be tried again.
    Not(String),
    /// It is stopped or removed: there is no memory left to rescue, and nothing to try again.
    Gone,
}

/// Where a machine is, once all is over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Whereabouts {
    /// It runs, or is paused, on this worker.
    On(String),
    /// It is hibernated: its memory is in the pool, and it needs no worker.
    Asleep,
    /// It lost its memory, or is gone.
    Lost(String),
}

pub trait Cluster: Clone + Send + Sync + 'static {
    /// Keeps new machines off `worker`.
    fn fence(&self, worker: &str) -> impl Future<Output = anyhow::Result<()>> + Send;
    fn machines_on(&self, worker: &str) -> impl Future<Output = anyhow::Result<Vec<Subject>>> + Send;
    /// How a machine is doing, over a second or so. None when it does not say.
    fn load(&self, one: &Subject) -> impl Future<Output = Option<Load>> + Send;
    /// What each machine on this server has not saved yet, in MiB: what a hibernation of it would have to carry.
    /// None where that is not known, as it is only on the server itself.
    fn unsaved(&self) -> impl Future<Output = Option<BTreeMap<String, u64>>> + Send;
    /// How many MiB this server has sent over its network since it started. None anywhere but on the server itself.
    fn sent_mib(&self) -> impl Future<Output = Option<f64>> + Send;
    /// How many programs have waited for each processor of this server over the last minute, or 0 while its processors
    /// have time to spare. None anywhere but on the server itself.
    fn queue(&self) -> impl Future<Output = Option<f64>> + Send;
    /// Moves a machine live. Once Virtax has agreed to a move, only stopping the machine ends it early, so this is
    /// a commitment: the machine can be neither hibernated nor paused until the move is over.
    fn move_away(&self, id: &str) -> impl Future<Output = Did> + Send;
    /// Hibernates a machine. Done means that its memory is in the pool.
    fn sleep(&self, id: &str) -> impl Future<Output = Did> + Send;
    /// Wakes a machine wherever there is room.
    fn wake(&self, id: &str) -> impl Future<Output = Did> + Send;
    /// Ends once the cluster itself says that `worker` holds nothing any more, no unsaved write to a disk either.
    fn clear(&self, worker: &str) -> impl Future<Output = anyhow::Result<()>> + Send;
    fn whereabouts(&self, id: &str) -> impl Future<Output = anyhow::Result<Whereabouts>> + Send;
}
