//! A real cluster, through Virtax's own SDK.

use anyhow::Context;
use virtax::{Arrival, Client, Error, Machine, Phase};

use crate::cluster::{Cluster, Did, Subject, Whereabouts};

/// The label by which a machine's owner says how it is to leave: `bozo=sleep` never moves it live.
pub const LABEL: &str = "bozo";

#[derive(Clone, Debug)]
pub struct Virtax {
    client: Client,
}

impl Virtax {
    /// Connects as `vx` does, from `VIRTAX_API` and `VIRTAX_API_KEY`.
    pub async fn from_env() -> anyhow::Result<Self> {
        let client = Client::from_env().await.context("connecting to Virtax's control API")?;
        Ok(Self { client })
    }
}

fn did(arrival: Result<Arrival, Error>) -> Did {
    match arrival {
        Ok(Arrival::Arrived(_)) => Did::Done,
        Ok(Arrival::CalledOff { why, .. }) => Did::Not(why),
        Ok(Arrival::Overtaken(machine)) => Did::Not(format!("somebody else wants it {}", machine.wanted)),
        Err(Error::Exhausted(_)) => Did::NoRoom,
        Err(error) => Did::Not(error.to_string()),
    }
}

fn subject(machine: Machine) -> Subject {
    Subject {
        id: machine.id.to_string(),
        memory_mib: machine.shape.memory.get().div_ceil(1 << 20),
        only_sleep: machine.labels.get(LABEL).is_some_and(|how| how == "sleep"),
        name: if machine.name.is_empty() { machine.id.to_string() } else { machine.name },
    }
}

impl Cluster for Virtax {
    async fn fence(&self, worker: &str) -> anyhow::Result<()> {
        self.client.node(worker).exclude().await?;
        Ok(())
    }

    async fn machines_on(&self, worker: &str) -> anyhow::Result<Vec<Subject>> {
        let machines = self.client.machines().list().on(worker).await?;
        Ok(machines
            .into_iter()
            .filter(|machine| matches!(machine.phase, Phase::Running | Phase::Paused))
            .map(subject)
            .collect())
    }

    async fn move_away(&self, id: &str) -> Did {
        did(self.client.machine(id).move_().wait().await)
    }

    async fn sleep(&self, id: &str) -> Did {
        did(self.client.machine(id).hibernate().wait().await)
    }

    async fn wake(&self, id: &str) -> Did {
        did(self.client.machine(id).wake().wait().await)
    }

    async fn whereabouts(&self, id: &str) -> anyhow::Result<Whereabouts> {
        let machine = self.client.machines().get(id).await?;
        Ok(match (machine.phase, machine.on) {
            (Phase::Hibernated, _) => Whereabouts::Asleep,
            (Phase::Running | Phase::Paused, Some(on)) => Whereabouts::On(on.to_string()),
            (phase, _) => Whereabouts::Lost(phase.to_string()),
        })
    }
}
