# A busy machine, a slow network, and disks

`BUSY=1 NET=1gbit lab/gate WAY 60 14`: 14 small machines and one of 2.5 GiB that writes to memory all the time. The server sends at most 1 Gbit/s, to the pool and the other workers together. Every machine writes 16 MiB to its disk just before the notice of 60 s, and its checksum is compared afterwards.

| Way | Survived of 15 | Disks wrong | Server empty after |
|---|---|---|---|
| bozo | 15, 15 | 0, 0 | 35.8, 36.8 s |
| `vx node drain` | 14, 14 | 0, 0 | never |

bozo moved 12 and woke 3 in the first run, and moved 1 and woke 14 in the second. It judged the network too slow there. The way it decides was changed afterwards: it now times the first move before it decides about the rest.

29 December 2026, virtax 0.1.25, the nested lab.

**Why a move is a commitment.** With `lab/busy` and the same kind of machine, a move took 23 s at 1 Gbit/s and 73 s at 400 Mbit/s. An idle machine of 1 GiB took 25 s at 400 Mbit/s. Virtax refuses to hibernate a machine that is moving.
