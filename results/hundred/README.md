# 100 machines on one server

`CALLS=1 MEMORY_MIB=96 DISK_MIB=1 lab/gate WAY 120 100 8`: 100 machines of 96 MiB on one worker, a TCP connection held open to each, and a notice of 2 minutes, as EC2 gives it. Three workers `r7i.large` (2 vCPUs, 16 GiB) with nested virtualization and [`lab/pin`](../ec2-stops/README.md), eu-north-1, virtax 0.1.26, 30 December 2026. The notice is ours, and the server's kernel is reset at its end.

| Way | Survived of 100 | Connections kept | Server empty after | Pause, median | Longest pause |
|---|---|---|---|---|---|
| `vx node drain` | 1 | 1 | never | - | - |
| bozo, before | 52 | 52 | never | 146 s | 175 s |
| bozo, now, 3 runs | 98, 100, 99 | **100, 100, 100** | 56.3, 57.4, 57.9 s | 60, 59, 35 s | 189, 159, 178 s |

Raw lines: [before](before.jsonl), [after](after.jsonl). The third line of the latter is the usual test with 22 machines and 30 s, to see that it did not get worse: 22 of 22, all connections kept, a median pause of 0.18 s.

**Why it was hard.** The 100 machines alone used all of the server's processor time. Live moves crawled, and bozo waited 43 s for the first ones ([its log](bozo-before.txt)). It now asks how many programs wait for each processor. Where that is more than 10, it hibernates all machines side by side: each that stops leaves more time for saving the others ([its log](bozo-after.txt)). In exchange, all of them pause.

**The missing 2 and 1.** In the first run two machines did not go on counting within half a second, on servers that were still very busy. Their connections were answered all the time. The test did not ask twice then, and we cannot say more about them now.

**Not the same version in each run.** The first two ran before bozo woke machines only where there is room, and the last one with that. None ran with the queue of a minute as the sign of an overloaded server. They judged by one second without idle time.
