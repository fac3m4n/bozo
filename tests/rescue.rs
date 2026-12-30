//! Rescues from a server that is not there, in time that is not real.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bozo::cluster::{Cluster, Did, Load, Subject, Whereabouts};
use bozo::rescue::{Report, Settings, rescue};
use tokio::time::{Instant, sleep};

const CALM: Load = Load {
    used_mib: u64::MAX,
    processors: 0.0,
};
const BUSY: Load = Load {
    used_mib: u64::MAX,
    processors: 1.0,
};

/// A server whose moves and saves share its bandwidth, with neighbours of so much room. It is gone at `gone`.
#[derive(Clone)]
struct Fake(Arc<Mutex<State>>);

struct State {
    machines: BTreeMap<String, (Subject, Whereabouts)>,
    gone: Instant,
    room_mib: u64,
    mib_s: f64,
    /// What part of its share a move makes use of. The rest is memory sent again because it was written to.
    moves_use: f64,
    /// What one machine alone can be saved at, however fast the server is.
    each_mib_s: f64,
    busy: usize,
    /// More moves than this at once never end.
    chokes_above: usize,
    /// Machines whose moves never end, because they write faster than the server sends.
    stubborn: Vec<String>,
    /// How many hibernations fail before one works.
    sleep_fails: usize,
    /// What of each machine is in the pool already, when the rescue runs where that is known.
    kept: Option<u64>,
    /// The machines use all of the processors, and leave the more for sending the fewer of them run.
    overloaded: bool,
    stopped: usize,
    /// What the server has sent, which is only known where that is.
    sent_mib: f64,
}

impl Fake {
    fn new(memory: &[u64], notice: u64) -> Self {
        let machines = memory
            .iter()
            .enumerate()
            .map(|(n, &memory_mib)| {
                let id = format!("m{n:03}");
                let one = Subject {
                    id: id.clone(),
                    name: id.clone(),
                    memory_mib,
                    only_sleep: false,
                    load: Some(CALM),
                };
                (id, (one, Whereabouts::On("w0".into())))
            })
            .collect();
        Self(Arc::new(Mutex::new(State {
            machines,
            gone: Instant::now() + Duration::from_secs(notice),
            room_mib: u64::MAX,
            mib_s: 400.0,
            moves_use: 1.0,
            each_mib_s: f64::MAX,
            busy: 0,
            chokes_above: 8,
            stubborn: Vec::new(),
            sleep_fails: 0,
            kept: None,
            overloaded: false,
            stopped: 0,
            sent_mib: 0.0,
        })))
    }

    fn with(self, change: impl FnOnce(&mut State)) -> Self {
        change(&mut self.0.lock().unwrap());
        self
    }

    fn memory(&self, id: &str) -> u64 {
        self.0.lock().unwrap().machines[id].0.memory_mib
    }

    /// Sends a machine's memory in pieces, at its part of the bandwidth. False when the server was gone by then.
    async fn send(&self, mib: u64, use_of_it: f64) -> bool {
        self.0.lock().unwrap().busy += 1;
        let mut left = mib as f64;
        while left > 0.0 {
            let part = {
                let state = self.0.lock().unwrap();
                let free = if state.overloaded {
                    0.1 + 0.9 * state.stopped as f64 / state.machines.len() as f64
                } else {
                    1.0
                };
                (state.mib_s * free / state.busy as f64).min(state.each_mib_s)
            };
            left -= part * use_of_it * 0.05;
            self.0.lock().unwrap().sent_mib += part * 0.05;
            sleep(Duration::from_millis(50)).await;
        }
        let mut state = self.0.lock().unwrap();
        state.busy -= 1;
        Instant::now() < state.gone
    }

    fn stopped(&self, id: &str) -> bool {
        matches!(self.0.lock().unwrap().machines[id].1, Whereabouts::Lost(_))
    }

    fn put(&self, id: &str, at: Whereabouts) {
        self.0.lock().unwrap().machines.get_mut(id).unwrap().1 = at;
    }
}

impl Cluster for Fake {
    async fn fence(&self, _: &str) -> anyhow::Result<()> {
        Ok(())
    }

    async fn machines_on(&self, worker: &str) -> anyhow::Result<Vec<Subject>> {
        let state = self.0.lock().unwrap();
        Ok(state
            .machines
            .values()
            .filter(|(_, at)| *at == Whereabouts::On(worker.into()))
            .map(|(one, _)| one.clone())
            .collect())
    }

    async fn load(&self, one: &Subject) -> Option<Load> {
        sleep(Duration::from_secs(1)).await;
        self.0.lock().unwrap().machines[&one.id].0.load
    }

    async fn unsaved(&self) -> Option<BTreeMap<String, u64>> {
        let state = self.0.lock().unwrap();
        let kept = state.kept?;
        Some(
            state
                .machines
                .iter()
                .map(|(id, (one, _))| (id.clone(), one.memory_mib - kept))
                .collect(),
        )
    }

    async fn queue(&self) -> Option<f64> {
        sleep(Duration::from_secs(1)).await;
        let state = self.0.lock().unwrap();
        state.kept.map(|_| if state.overloaded { 35.0 } else { 4.0 })
    }

    async fn sent_mib(&self) -> Option<f64> {
        let state = self.0.lock().unwrap();
        state.kept.map(|_| state.sent_mib)
    }

    async fn move_away(&self, id: &str) -> Did {
        if self.stopped(id) {
            return Did::Gone;
        }
        let memory = self.memory(id);
        let stuck = {
            let mut state = self.0.lock().unwrap();
            if state.room_mib < memory {
                return Did::NoRoom;
            }
            state.room_mib -= memory;
            state.stubborn.iter().any(|one| one == id) || state.busy >= state.chokes_above
        };
        if stuck {
            std::future::pending::<()>().await;
        }
        let moves_use = self.0.lock().unwrap().moves_use;
        if self.send(memory, moves_use).await {
            self.put(id, Whereabouts::On("w1".into()));
        }
        Did::Done
    }

    async fn sleep(&self, id: &str) -> Did {
        if self.stopped(id) {
            return Did::Gone;
        }
        let fails = {
            let mut state = self.0.lock().unwrap();
            let fails = state.sleep_fails > 0;
            state.sleep_fails = state.sleep_fails.saturating_sub(1);
            fails
        };
        if fails {
            return Did::Not("the pool did not answer".into());
        }
        sleep(Duration::from_millis(300)).await;
        self.0.lock().unwrap().stopped += 1;
        let left = self.memory(id) - self.0.lock().unwrap().kept.unwrap_or(0);
        if self.send(left, 1.0).await {
            self.put(id, Whereabouts::Asleep);
        }
        Did::Done
    }

    async fn wake(&self, id: &str) -> Did {
        let memory = self.memory(id);
        {
            let mut state = self.0.lock().unwrap();
            if state.room_mib < memory {
                return Did::NoRoom;
            }
            state.room_mib -= memory;
        }
        sleep(Duration::from_millis(500)).await;
        self.put(id, Whereabouts::On("w2".into()));
        Did::Done
    }

    async fn clear(&self, _: &str) -> anyhow::Result<()> {
        sleep(Duration::from_secs(2)).await;
        Ok(())
    }

    async fn whereabouts(&self, id: &str) -> anyhow::Result<Whereabouts> {
        Ok(self.0.lock().unwrap().machines[id].1.clone())
    }
}

async fn run(fake: &Fake, notice: u64) -> Report {
    let mut settings = Settings::new(Duration::from_secs(notice));
    settings.save_mib_s = 300.0;
    rescue(fake, "w0", &settings, |_, _| {}).await.unwrap()
}

#[tokio::test(start_paused = true)]
async fn with_time_and_room_nothing_ever_stops() {
    let fake = Fake::new(&[256; 22], 60);
    let report = run(&fake, 60).await;
    assert_eq!(
        (report.moved, report.woken, report.asleep, report.lost.len()),
        (22, 0, 0, 0),
        "{report:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_fast_network_is_found_out_and_used() {
    // As on EC2: saving it all would take most of the notice, and a move is over in a moment.
    let fake = Fake::new(&[160; 22], 30).with(|state| state.mib_s = 1200.0);
    let mut settings = Settings::new(Duration::from_secs(30));
    settings.save_mib_s = 200.0;
    let report = rescue(&fake, "w0", &settings, |_, _| {}).await.unwrap();
    assert!(report.moved >= 20 && report.lost.is_empty(), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn what_cannot_be_moved_in_time_sleeps_and_wakes_elsewhere() {
    let fake = Fake::new(&[256; 30], 34);
    let report = run(&fake, 34).await;
    assert!(report.lost.is_empty(), "{report:?}");
    assert_eq!(report.moved + report.woken, 30, "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn a_server_slower_than_we_were_told_is_noticed() {
    // It saves 160 MiB/s and not 400, and moves are slower still. The four that are to sleep show it early.
    let fake = Fake::new(&[256; 14], 30).with(|state| {
        (state.mib_s, state.moves_use) = (160.0, 0.2);
        for n in 0..4 {
            state.machines.get_mut(&format!("m{n:03}")).unwrap().0.only_sleep = true;
        }
    });
    let mut settings = Settings::new(Duration::from_secs(30));
    settings.save_mib_s = 400.0;
    let report = rescue(&fake, "w0", &settings, |_, _| {}).await.unwrap();
    assert!(report.lost.is_empty(), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn what_was_saved_ahead_leaves_time_to_move() {
    // 30 s at 100 MiB/s are enough for none of it all, and for all that is not saved yet.
    let fake = |kept| {
        Fake::new(&[1024; 6], 30).with(|state| {
            state.mib_s = 100.0;
            state.kept = kept;
        })
    };
    let mut settings = Settings::new(Duration::from_secs(30));
    settings.save_mib_s = 100.0;
    let without = rescue(&fake(None), "w0", &settings, |_, _| {}).await.unwrap();
    assert!(without.lost.len() >= 4, "{without:?}");
    let with = rescue(&fake(Some(900)), "w0", &settings, |_, _| {}).await.unwrap();
    assert!(with.lost.is_empty(), "{with:?}");
}

#[tokio::test(start_paused = true)]
async fn a_server_half_as_fast_as_thought_saves_what_it_can() {
    // As in round 4 of results/rounds: 24 machines, no time for all of them, and the speed was only a guess.
    let mut saved = Vec::new();
    for knows_what_it_sends in [false, true] {
        let fake = Fake::new(&[256; 24], 50).with(|state| {
            (state.mib_s, state.moves_use) = (110.0, 0.1);
            state.kept = knows_what_it_sends.then_some(0);
        });
        let mut settings = Settings::new(Duration::from_secs(50));
        settings.save_mib_s = 250.0;
        let report = rescue(&fake, "w0", &settings, |_, _| {}).await.unwrap();
        saved.push(24 - report.lost.len());
    }
    // One slow move takes half of the network all the while. What is left is enough for about ten.
    assert!(saved[0] <= 1 && saved[1] >= 10, "{saved:?}");
}

#[tokio::test(start_paused = true)]
async fn a_few_slow_machines_are_not_taken_for_a_slow_server() {
    // As in round 3 of seed 3: each is saved slowly, and all of them together fast. All at once they need 12 s.
    let fake = Fake::new(&[120; 22], 30).with(|state| {
        (state.mib_s, state.each_mib_s, state.kept) = (1000.0, 10.0, Some(0));
        for (one, _) in state.machines.values_mut() {
            one.only_sleep = true;
        }
    });
    let mut settings = Settings::new(Duration::from_secs(30));
    settings.save_mib_s = 250.0;
    let report = rescue(&fake, "w0", &settings, |_, _| {}).await.unwrap();
    assert!(report.lost.is_empty(), "{report:?}");
    assert!(report.empty_after_s.is_some_and(|after| after < 17.0), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn an_overloaded_server_is_relieved_first() {
    // As in results/hundred: 100 machines that leave the server no processor time, and two minutes.
    let mut lost = Vec::new();
    for says_so in [false, true] {
        let fake = Fake::new(&[96; 100], 120).with(|state| {
            (state.mib_s, state.moves_use, state.overloaded) = (150.0, 0.3, true);
            state.kept = says_so.then_some(19);
        });
        let report = rescue(&fake, "w0", &Settings::new(Duration::from_secs(120)), |_, _| {})
            .await
            .unwrap();
        lost.push(report.lost.len());
    }
    assert!(lost[0] > 0 && lost[1] == 0, "{lost:?}");
}

#[tokio::test(start_paused = true)]
async fn nobody_waits_for_a_move_that_is_never_begun() {
    // Each is too large to be moved in 30 s, and nearly all of it is saved already.
    let fake = Fake::new(&[1020; 5], 30).with(|state| {
        (state.mib_s, state.kept) = (42.0, Some(1000));
    });
    let mut settings = Settings::new(Duration::from_secs(30));
    settings.save_mib_s = 42.0;
    let report = rescue(&fake, "w0", &settings, |_, _| {}).await.unwrap();
    assert!(report.lost.is_empty(), "{report:?}");
    assert!(report.empty_after_s.is_some_and(|after| after < 8.0), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn full_neighbours_lose_nothing() {
    let fake = Fake::new(&[256; 22], 40).with(|state| state.room_mib = 512);
    let report = run(&fake, 40).await;
    assert!(report.lost.is_empty(), "{report:?}");
    assert_eq!((report.moved + report.woken, report.asleep), (2, 20), "{report:?}");
}

fn busy_and_stubborn(fake: Fake, id: &str, load: Option<Load>) -> Fake {
    fake.with(|state| {
        state.stubborn = vec![id.into()];
        state.machines.get_mut(id).unwrap().0.load = load;
    })
}

#[tokio::test(start_paused = true)]
async fn a_busy_machine_that_could_never_move_is_not_lost_to_the_try() {
    for load in [Some(BUSY), None] {
        let fake = busy_and_stubborn(Fake::new(&[256, 256, 256, 2048], 40), "m003", load);
        let report = run(&fake, 40).await;
        assert_eq!(
            (report.moved, report.woken, report.lost.len()),
            (3, 1, 0),
            "{load:?}: {report:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_calm_machine_whose_move_never_ends_costs_only_itself() {
    let fake = busy_and_stubborn(Fake::new(&[256; 12], 40), "m000", Some(CALM));
    let report = run(&fake, 40).await;
    assert_eq!(report.lost, ["m000"], "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn saves_that_fail_are_tried_again() {
    let fake = Fake::new(&[256; 10], 20).with(|state| {
        state.sleep_fails = 7;
        state.room_mib = 0;
    });
    let report = run(&fake, 20).await;
    assert_eq!((report.asleep, report.lost.len()), (10, 0), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn a_machine_said_to_sleep_is_never_moved() {
    let fake = Fake::new(&[256; 4], 60).with(|state| state.machines.get_mut("m002").unwrap().0.only_sleep = true);
    let report = run(&fake, 60).await;
    assert_eq!((report.moved, report.woken), (3, 1), "{report:?}");
}

#[tokio::test(start_paused = true)]
async fn more_than_the_notice_can_save_is_said_to_be_lost() {
    // 400 MiB/s for 20 s is 8 GiB, and there are 16.
    let fake = Fake::new(&[1024; 16], 20);
    let report = run(&fake, 20).await;
    assert!(!report.lost.is_empty());
    // Begun all at once, none would be over in time. At the 300 MiB/s it was told of, 16 s are enough for 4.
    assert!(report.lost.len() <= 12, "{report:?}");
    assert_eq!(
        report.moved + report.woken + report.asleep + report.lost.len(),
        16,
        "{report:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn an_empty_server_is_empty_at_once() {
    let report = run(&Fake::new(&[], 30), 30).await;
    assert_eq!(
        (report.machines, report.empty_after_s, report.clear_after_s),
        (0, Some(0.0), Some(2.0))
    );
}

#[tokio::test(start_paused = true)]
async fn nothing_is_lost_over_many_sizes_that_fit() {
    let mut seed = 7u64;
    for round in 0..2000 {
        let mut next = |below: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % below
        };
        let memory: Vec<u64> = (0..1 + next(30)).map(|_| 128 << next(4)).collect();
        // Time enough to hibernate it all, by the settings' own reckoning, and from none to twice as much again.
        let whole: u64 = memory.iter().sum();
        let least = 2 + whole / 300 + 1;
        let notice = (least + least / 4 + 5) + next(2 * least);
        let room = next(2 * whole);
        let fake = Fake::new(&memory, notice).with(|state| state.room_mib = room);
        let report = run(&fake, notice).await;
        assert!(
            report.lost.is_empty(),
            "round {round}: {memory:?} in {notice} s with room {room}: {report:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn machines_that_stop_meanwhile_hold_up_no_other() {
    let fake = Fake::new(&[256; 22], 40);
    let dying = fake.clone();
    tokio::spawn(async move {
        sleep(Duration::from_millis(1500)).await;
        for id in ["m010", "m012", "m019"] {
            dying.put(id, Whereabouts::Lost("stopped".into()));
        }
    });
    let report = run(&fake, 40).await;
    assert_eq!(report.stopped, ["m010", "m012", "m019"], "{report:?}");
    assert_eq!((report.moved, report.lost.len()), (19, 0), "{report:?}");
    assert!(report.empty_after_s.is_some_and(|after| after < 25.0), "{report:?}");
}
