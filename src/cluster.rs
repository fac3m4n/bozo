//! What a rescue needs of a cluster, and nothing more.

use std::future::Future;

use serde::Serialize;

/// A machine to rescue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    pub id: String,
    pub name: String,
    /// The most it can have to save or send: all the memory it was given.
    pub memory_mib: u64,
    /// Its owner said, by the label `bozo=sleep`, that it is to be hibernated and never moved live.
    pub only_sleep: bool,
}

/// How an attempt on a machine ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    Done,
    /// No worker has room for it now.
    NoRoom,
    /// It is where it was, and may be tried again.
    Not(String),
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
    fn machines_on(
        &self,
        worker: &str,
    ) -> impl Future<Output = anyhow::Result<Vec<Subject>>> + Send;
    /// Moves a machine live. Once Virtax has agreed to a move, only stopping the machine ends it early, so this is
    /// a commitment: the machine can be neither hibernated nor paused until the move is over.
    fn move_away(&self, id: &str) -> impl Future<Output = Did> + Send;
    /// Hibernates a machine. Done means that its memory is in the pool.
    fn sleep(&self, id: &str) -> impl Future<Output = Did> + Send;
    /// Wakes a machine wherever there is room.
    fn wake(&self, id: &str) -> impl Future<Output = Did> + Send;
    fn whereabouts(&self, id: &str) -> impl Future<Output = anyhow::Result<Whereabouts>> + Send;
}
