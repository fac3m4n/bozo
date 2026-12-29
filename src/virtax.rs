//! A real cluster, through Virtax's own SDK.

use std::time::{Duration, Instant};

use anyhow::Context;
use tokio_stream::StreamExt;
use virtax::{Arrival, Client, Error, Machine, Phase};

use crate::cluster::{Cluster, Did, Load, Subject, Whereabouts};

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
        load: None,
        name: if machine.name.is_empty() {
            machine.id.to_string()
        } else {
            machine.name
        },
    }
}

/// The processor time a machine's programs have had, in hundredths of a second: `/proc/stat`'s first line, without
/// what it spent idle, waiting for a disk, or was not given by its host.
fn busy_ticks(stat: &str) -> Option<u64> {
    let mut words = stat.lines().next()?.split_whitespace();
    if words.next()? != "cpu" {
        return None;
    }
    let ticks: Vec<u64> = words.map_while(|word| word.parse().ok()).collect();
    (ticks.len() >= 7).then(|| ticks[0] + ticks[1] + ticks[2] + ticks[5] + ticks[6])
}

fn free_mib(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|line| line.strip_prefix("MemFree:"))?;
    let kib: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kib / 1024)
}

impl Virtax {
    /// What became of a machine by a call. One that failed is looked at: a machine that has stopped fails every call.
    async fn became(&self, id: &str, arrival: Result<Arrival, Error>) -> Did {
        let did = did(arrival);
        if matches!(did, Did::Done) {
            return did;
        }
        match self.client.machines().get(id).await {
            Ok(machine) if machine.phase == Phase::Stopped => Did::Gone,
            Err(Error::Missing(_)) => Did::Gone,
            _ => did,
        }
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

    async fn load(&self, one: &Subject) -> Option<Load> {
        // Read through Virtax's own init in the machine: nothing is installed, and no shell is needed.
        let fs = self.client.machine(one.id.as_str()).fs();
        let read = async |path: &str| -> Option<String> {
            let mut pieces = fs.read(path, None, None).await.ok()?;
            let mut whole = Vec::new();
            while let Some(piece) = pieces.next().await {
                if let virtax::Read::Chunk(bytes) = piece.ok()? {
                    whole.extend(bytes);
                }
            }
            String::from_utf8(whole).ok()
        };
        let free = free_mib(&read("/proc/meminfo").await?)?;
        let (before, from) = (busy_ticks(&read("/proc/stat").await?)?, Instant::now());
        tokio::time::sleep(Duration::from_secs(1)).await;
        let after = busy_ticks(&read("/proc/stat").await?)?;
        Some(Load {
            used_mib: one.memory_mib.saturating_sub(free),
            processors: after.saturating_sub(before) as f64 / 100.0 / from.elapsed().as_secs_f64(),
        })
    }

    async fn move_away(&self, id: &str) -> Did {
        self.became(id, self.client.machine(id).move_().wait().await).await
    }

    async fn sleep(&self, id: &str) -> Did {
        self.became(id, self.client.machine(id).hibernate().wait().await).await
    }

    async fn wake(&self, id: &str) -> Did {
        self.became(id, self.client.machine(id).wake().wait().await).await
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machines_own_words_are_read() {
        assert_eq!(
            busy_ticks("cpu  11 1 128 200 2 3 4 50 0 0\ncpu0 1 1\n"),
            Some(11 + 1 + 128 + 3 + 4)
        );
        assert_eq!(
            free_mib("MemTotal:         213452 kB\nMemFree:          184104 kB\n"),
            Some(179)
        );
    }

    #[test]
    fn what_is_not_understood_is_no_load() {
        for said in ["", "cpu", "cpu 1 2", "intr 1 2 3 4 5 6 7 8"] {
            assert_eq!(busy_ticks(said), None, "{said:?}");
        }
        for said in ["", "MemFree: much", "MemFree: 12 MB"] {
            assert_eq!(free_mib(said), None, "{said:?}");
        }
    }
}
