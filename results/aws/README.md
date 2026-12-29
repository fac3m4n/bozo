# On four EC2 servers

`lab/aws up`: four `m7i-flex.large` (2 vCPUs, 8 GiB, Xeon Platinum 8488C, Ubuntu 26.04, kernel 7.0.0-1021-aws) in eu-north-1, with nested virtualization. One is the control node and the pool, on a gp3 volume of 500 MB/s. The notice is ours, not AWS's: 30 s after it the server's kernel is reset at once (`sysrq b`). 29 December 2026, virtax 0.1.25.

| Test | Way | Survived | Never stopped | Server empty after |
|---|---|---|---|---|
| 22 small machines | bozo, first version | 22 | 1 | 9.5 s |
| | bozo, once it timed its first move | **22, 22, 22** | **22, 22, 22** | 7.3, 7.3, 7.3 s |
| | `vx node drain` | 12, 12, 12, 12 | 12, 12, 12, 12 | never |
| 22 small, the other workers full | bozo | 19, 22, 20 | 10, 10, 10 | 21.3, 7.8, 7.3 s |
| 14 small and a busy one | bozo | 14, 14, 14 of 15 | 14, 14, 14 | 7.9, 8.3, 7.8 s |
| | `vx node drain` | 12, 12 of 15 | 12, 12 | never |

All disks were right. Raw lines: [2026-12-29.jsonl](2026-12-29.jsonl).

## The second session: the agent, on virtax 0.1.26

The same servers, with every vmm thread kept on one CPU ([why](../ec2-stops/README.md)). `bozo agent` runs on each worker and hears a notice of EC2's form, which we send. It dies with its server.

| Test | Survived | Never stopped | Server empty after |
|---|---|---|---|
| 22 small machines, 3 runs | 22, 22, 22 | not recorded | 8.5, 9.5, 9.0 s |
| the same, all labelled `bozo=sleep` | 22 of 22 | none | 11.2 s |
| 15 small and a busy one of 2.5 GiB, notice of 60 s | 16 of 16 | not recorded | 10.6 s |
| 22 small, the other workers full (`bozo rescue`, 2 runs) | 22, 22 | none | 9.0, 9.0 s |

In the last test all 22 slept until the test made room, and then woke with the right memory. In the first session bozo moved 10 of them there, because the neighbours were not quite as full. No machine stopped by itself in these runs. The busy machine woke this time: `put_away` was on.

Two earlier runs with full neighbours are left out. The test could not find the `bozo` program and nothing was rescued. `lab/gate` now refuses to begin then. Raw lines: [2026-12-29-agent.jsonl](2026-12-29-agent.jsonl).

## Where machines are missing

- **Full neighbours, 19 and 20.** The missing 3 and 2 had stopped by themselves, see below. In the run of 20, they were gone before bozo began. In the run of 19 bozo made it worse: it asked the dead ones again ten times a second, and that held up seven healthy machines for some 15 s. They made it, but a shorter notice would have cost them. Fixed, with a test.
- **The busy one, 14 of 15.** It was not lost. It slept in the pool and could not wake within a minute: Virtax wants up to twice a machine's memory free for that (`it may take 4.69 GiB`, and there were 4.41). With `put_away` it does not, and in the second session it woke.
- **bozo took the busy one for a calm one** in two of three runs. It wrote 400 MiB/s with less than 5% of a processor. It was hibernated all the same, as it was too large to move in time. The limit is 2% now, which is better and still a guess.

## Machines that stop by themselves

On these servers 4 or 5 of 22 machines stopped within four minutes of their start, with nobody touching them and bozo not running, in each of five series ([log](machines-that-stopped.txt)). Virtax says: `the host's kernel refused to enter a processor of the machine: entry failed on cpu 0: 0x7`. The same machines never did that on our AMD lab.

What we tried: turning off APICv, and then KVM's preemption timer too. Neither helped. Virtax's guide for AWS uses metal instances. Keeping the threads on one CPU does help: [ec2-stops](../ec2-stops/README.md).
