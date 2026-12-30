//! A real cluster, through Virtax's own SDK.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::Context;
use tokio_stream::StreamExt;
use virtax::{Arrival, Client, Error, Health, Machine, Member, Membership, Phase, Placement, PointState};

use crate::cluster::{Cluster, Did, Load, Subject, Whereabouts};

/// The label by which a machine's owner says how it is to leave: `bozo=sleep` never moves it live.
pub const LABEL: &str = "bozo";

/// The label of a machine that bozo hibernated and that is to be woken: the worker it had to leave.
pub const MARK: &str = "bozo.wake";

/// The label of a point that bozo took ahead of a notice, and that it removes when a later one is ready.
pub const AHEAD: &str = "bozo.ahead";

/// What of a machine is on its way to the pool, in MiB, by the machine's id.
type OnItsWay = Arc<Mutex<BTreeMap<String, u64>>>;

#[derive(Clone, Debug)]
pub struct Virtax {
    client: Client,
    /// There when this program runs on a worker, as root: then it knows what the machines there have not saved.
    here: Option<OnItsWay>,
}

impl Virtax {
    /// Connects as `vx` does, from `VIRTAX_API` and `VIRTAX_API_KEY`.
    pub async fn from_env() -> anyhow::Result<Self> {
        let client = Client::from_env().await.context("connecting to Virtax's control API")?;
        Ok(Self { client, here: None })
    }

    /// The same on a worker, where Virtax's kernel module can be asked. Says why when it cannot.
    pub fn on_a_worker(mut self) -> anyhow::Result<Self> {
        crate::unsaved::unsaved()?;
        self.here = Some(OnItsWay::default());
        Ok(self)
    }

    /// Takes a point of a machine ahead of a notice, and ends once it is in the pool. Says how long that took.
    pub async fn keep(&self, id: &str, mib: u64) -> anyhow::Result<Duration> {
        let on_its_way = |mib: Option<u64>| {
            if let Some(here) = &self.here {
                let mut here = here.lock().unwrap_or_else(PoisonError::into_inner);
                match mib {
                    Some(mib) => here.insert(id.to_owned(), mib),
                    None => here.remove(id),
                };
            }
        };
        // The kernel counts nothing of it any more the moment the point is taken, and it is not in the pool for a
        // while yet. Should this be given up half way, it stays counted: too much is safer than too little.
        on_its_way(Some(mib));
        let from = Instant::now();
        let point = self.client.machine(id).capture().label(AHEAD, "").wait().await?;
        if let PointState::Failed { why } = point.state {
            anyhow::bail!("{why}");
        }
        on_its_way(None);
        Ok(from.elapsed())
    }

    /// Removes the points taken ahead that no machine needs: all but the last that is ready, and all of a machine
    /// that does not run any more. What a machine keeps of them is Virtax's to know.
    pub async fn tidy(&self) -> anyhow::Result<()> {
        let mut of: BTreeMap<String, Vec<virtax::Point>> = BTreeMap::new();
        for point in self.client.points().list().await? {
            if point.labels.contains_key(AHEAD) {
                of.entry(point.of.to_string()).or_default().push(point);
            }
        }
        if of.is_empty() {
            return Ok(());
        }
        let machines = self.client.machines().list().await?;
        for (id, mut points) in of {
            let runs = machines
                .iter()
                .any(|one| one.id.to_string() == id && matches!(one.phase, Phase::Running | Phase::Paused));
            points.sort_by_key(|point| point.made);
            let last_ready = points
                .iter()
                .rposition(|point| matches!(point.state, PointState::Ready));
            for (n, point) in points.iter().enumerate() {
                let failed = matches!(point.state, PointState::Failed { .. });
                if !runs || failed || last_ready.is_some_and(|last| n < last) {
                    self.client.point(&point.id).remove().await?;
                }
            }
        }
        Ok(())
    }
}

/// What a machine takes of its worker beside its memory, in MiB.
const BESIDE_MIB: u64 = 64;

/// The part of a worker's memory that is left free when machines are woken there.
const SPARE: f64 = 0.15;

/// So many machines are woken at once by the agents.
const WAKES_AT_ONCE: usize = 4;

/// The MiB that machines woken on a worker may still take. Virtax itself lets a worker that puts memory away be given
/// more than it has. Many machines woken there at once need all of theirs at once, and the kernel ends some of them.
/// What is in use is told with some delay, and what is given at once, so both have to leave room.
fn room_mib(total: u64, in_use: u64, given: u64) -> u64 {
    let may = (total as f64 * (1.0 - SPARE)) as u64;
    may.saturating_sub(in_use.max(given)) >> 20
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

impl Virtax {
    /// Marks a machine, or takes the mark away. Virtax replaces a machine's labels as a whole, so the others are
    /// read and given again.
    async fn mark(&self, id: &str, mark: Option<&str>) -> Result<(), Error> {
        let machine = self.client.machine(id);
        let mut labels = machine.get().await?.labels;
        let had = labels.remove(MARK);
        if had.as_deref() == mark {
            return Ok(());
        }
        if let Some(mark) = mark {
            labels.insert(MARK.into(), mark.into());
        }
        machine.update().labels(labels).await?;
        Ok(())
    }

    /// The first, by name, of the workers that are alive and take machines.
    pub async fn first_worker(&self) -> anyhow::Result<Option<String>> {
        let nodes = self.client.nodes().await?;
        Ok(nodes
            .members
            .into_iter()
            .filter_map(|member| match member {
                Member::Worker(worker) => Some(worker),
                _ => None,
            })
            .filter(|worker| {
                worker.health == Health::Alive
                    && worker.membership == Membership::Serving
                    && worker.placement == Placement::Included
            })
            .map(|worker| worker.name.to_string())
            .min())
    }

    /// The most room that one worker has for machines that are woken. A worker that has not said counts for nothing.
    async fn most_room_mib(&self) -> Result<u64, Error> {
        let nodes = self.client.nodes().await?;
        Ok(nodes
            .members
            .iter()
            .filter_map(|member| match member {
                Member::Worker(worker)
                    if worker.health == Health::Alive
                        && worker.membership == Membership::Serving
                        && worker.placement == Placement::Included =>
                {
                    let given = worker.memory_given.map_or(0, |given| given.get());
                    Some(room_mib(worker.memory_total?.get(), worker.memory_in_use?.get(), given))
                }
                _ => None,
            })
            .max()
            .unwrap_or(0))
    }

    /// Wakes every marked machine that sleeps, and takes the mark from those that run. Says which it asked to wake.
    pub async fn tend(&self) -> anyhow::Result<Vec<String>> {
        let mut woken = Vec::new();
        let machines = self.client.machines().list().await?;
        // While a server still has machines to save, waking others would take from what it has left of its pool and
        // its network. Once it is dead, what is recorded on it is not coming back and holds nobody up.
        let nodes = self.client.nodes().await?;
        let alive = |name: &str| {
            nodes.members.iter().any(|member| {
                matches!(member, Member::Worker(worker) if worker.name.as_str() == name && worker.health == Health::Alive)
            })
        };
        let rescuing = |name: &str| {
            alive(name)
                && machines
                    .iter()
                    .any(|one| one.on.as_ref().is_some_and(|on| on.as_str() == name))
        };
        let mut waking = machines
            .iter()
            .filter(|one| one.phase == Phase::Hibernated && one.wanted == Phase::Running)
            .count();
        for machine in &machines {
            if !machine.labels.contains_key(MARK) {
                continue;
            }
            let id = machine.id.to_string();
            match (machine.phase, machine.wanted) {
                (Phase::Hibernated, Phase::Hibernated)
                    if !machine.labels.get(MARK).is_some_and(|from| rescuing(from)) =>
                {
                    // No room now, or somebody else was quicker: it is looked at again at the next turn.
                    let needs = machine.shape.memory.get().div_ceil(1 << 20) + BESIDE_MIB;
                    if waking < WAKES_AT_ONCE
                        && self.most_room_mib().await? >= needs
                        && self.client.machine(&machine.id).wake().await.is_ok()
                    {
                        waking += 1;
                        woken.push(id);
                    }
                }
                // Not while its hibernation is under way: then the mark is what it will need.
                (Phase::Running, Phase::Running)
                    if machine.on.as_ref().map(ToString::to_string) != machine.labels.get(MARK).cloned() =>
                {
                    self.mark(&id, None).await?;
                }
                _ => {}
            }
        }
        Ok(woken)
    }

    /// The worker whose address is one of this host's own.
    pub async fn this_worker(&self) -> anyhow::Result<String> {
        let nodes = self.client.nodes().await?;
        nodes
            .members
            .into_iter()
            .find_map(|member| match member {
                // An address can be bound only on the host that has it.
                Member::Worker(worker) if std::net::UdpSocket::bind((worker.at.as_str(), 0)).is_ok() => {
                    Some(worker.name.to_string())
                }
                _ => None,
            })
            .context("no worker of the cluster is at an address of this host: say which it is with --worker")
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

    async fn unsaved(&self) -> Option<BTreeMap<String, u64>> {
        let here = self.here.as_ref()?;
        let mut unsaved = crate::unsaved::unsaved().ok()?;
        for (id, mib) in here.lock().unwrap_or_else(PoisonError::into_inner).iter() {
            if let Some(own) = unsaved.get_mut(id) {
                *own += mib;
            }
        }
        Some(unsaved)
    }

    async fn queue(&self) -> Option<f64> {
        self.here.as_ref()?;
        let (all, unused) = crate::unsaved::processor_time()?;
        tokio::time::sleep(Duration::from_secs(1)).await;
        let (all_now, unused_now) = crate::unsaved::processor_time()?;
        let passed = all_now.checked_sub(all).filter(|passed| *passed > 0)?;
        // A second in which all are busy is nothing special. A minute's queue is.
        let spare = unused_now.saturating_sub(unused) as f64 / passed as f64;
        if spare > 0.05 {
            Some(0.0)
        } else {
            crate::unsaved::load_each()
        }
    }

    async fn sent_mib(&self) -> Option<f64> {
        self.here.as_ref()?;
        crate::unsaved::sent_mib()
    }

    async fn move_away(&self, id: &str) -> Did {
        self.became(id, self.client.machine(id).move_().wait().await).await
    }

    async fn sleep(&self, id: &str) -> Did {
        // Marked first: should this program end with the server, somebody else has to know. A mark that cannot be
        // made is no reason not to save the machine.
        if let Ok(Ok(machine)) = tokio::time::timeout(Duration::from_secs(2), self.client.machine(id).get()).await
            && let Some(on) = machine.on
        {
            let _ = tokio::time::timeout(Duration::from_secs(2), self.mark(id, Some(on.as_ref()))).await;
        }
        let did = self.became(id, self.client.machine(id).hibernate().wait().await).await;
        // The call can fail though the hibernation goes on: the control node was not to be reached for a while, or it
        // had been asked already. What the cluster says of the machine counts then, and asking again would not help.
        if !matches!(did, Did::Not(_)) {
            return did;
        }
        loop {
            match self.client.machines().get(id).await {
                Ok(machine) if machine.phase == Phase::Hibernated => return Did::Done,
                Ok(machine) if machine.wanted == Phase::Hibernated => {}
                _ => return did,
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    async fn wake(&self, id: &str) -> Did {
        // Asleep in the pool it is safe. On a worker that runs out of memory it is not.
        if let (Ok(machine), Ok(room)) = (self.client.machines().get(id).await, self.most_room_mib().await)
            && machine.phase == Phase::Hibernated
            && machine.wanted == Phase::Hibernated
            && room < machine.shape.memory.get().div_ceil(1 << 20) + BESIDE_MIB
        {
            return Did::NoRoom;
        }
        let did = self.became(id, self.client.machine(id).wake().wait().await).await;
        // An agent may have been quicker. What counts is that it runs.
        let runs = matches!(self.whereabouts(id).await, Ok(Whereabouts::On(_)));
        if did == Did::Done || runs {
            let _ = self.mark(id, None).await;
            return Did::Done;
        }
        did
    }

    async fn clear(&self, worker: &str) -> anyhow::Result<()> {
        // A worker is drained once it has let go of every machine and every disk.
        self.client.node(worker).drain().wait().await?;
        Ok(())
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
    fn a_worker_is_never_filled_to_the_brim() {
        const GIB: u64 = 1 << 30;
        assert_eq!(room_mib(8 * GIB, 2 * GIB, 0), 4915);
        // Given already, though it is not in use yet.
        assert_eq!(room_mib(8 * GIB, 2 * GIB, 6 * GIB), 819);
        assert_eq!(room_mib(8 * GIB, 7 * GIB, 0), 0);
        assert_eq!(room_mib(0, 0, 0), 0);
    }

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
