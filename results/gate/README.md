# Gate: is there anything to win over `vx node drain`?

Made with `lab/gate`. 22 machines of 256 MiB, each with 64 MiB of random memory, all on worker `w0`. After a notice of 30 s, `w0` is killed (SIGKILL to its qemu). A machine survived when it runs on another worker, has the same token in memory and still counts.

| Way | Survived of 22, each run | Server empty after |
|---|---|---|
| `vx node drain`, as virtax ships it | 12, 12, 12 | never |
| Live moves, 3 at a time | 22, 22, 22 | 13.2 s, 13.3 s, 12.2 s |
| Hibernate and wake elsewhere, 3 at a time | 22, 22 | 13.8 s, 19.7 s |
| Live moves, all at once | 0 | never |
| Hibernate and wake elsewhere, all at once | 22 | 9.4 s |

29 December 2026, virtax 0.1.25, three workers of 3 vCPUs and 8 GiB, as VMs on one boxd machine (8 vCPUs, 32 GiB, AMD EPYC). Steal was 0 at the end of every run. Raw lines: [2026-12-29.jsonl](2026-12-29.jsonl).

**Why drain stops at 12.** Its loop wakes every 5 s and has at most 2 moves under way (`control/bin/src/drain.rs`: `EVERY`, `AT_A_TIME`). That allows about 12 machines in 30 s and 48 in 120 s, whatever the hardware.

**What this does not show.** The machines are small and mostly idle. The servers share one host, one pool device and no real network. One to three runs of each way. Busy machines, full neighbours, mixed processors and a real cloud notice are not tested yet.

**Runs left out.** On the lab's first version the pool was a buffered file, and its target failed reads. There, drain saved 10, moves 3 at a time 22 (12.7 s), everything moved at once 2, and everything hibernated at once 0. The hibernation runs of that lab say nothing about virtax.

**A run without a result.** The third run of hibernating 3 at a time wrote no line. Why is not known yet.
