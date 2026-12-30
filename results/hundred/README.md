# 100 machines on one server

`CALLS=1 MEMORY_MIB=96 DISK_MIB=1 lab/gate WAY 120 100 8`: 100 machines of 96 MiB on one worker, a TCP connection held open to each, and a notice of 2 minutes, as EC2 gives it. Three workers `r7i.large` (2 vCPUs, 16 GiB) with nested virtualization and [`lab/pin`](../ec2-stops/README.md), eu-north-1, virtax 0.1.26, 30 December 2026. The notice is ours, and the server's kernel is reset at its end.

| Way | Survived of 100 | Connections kept | Server empty after | Pause, median | Longest pause |
|---|---|---|---|---|---|
| `vx node drain` | 1 | 1 | never | - | - |
| bozo, before | 52 | 52 | never | 146 s | 175 s |
| bozo, that night, 3 runs | 98, 100, 99 | 100, 100, 100 | 56.3, 57.4, 57.9 s | 60, 59, 35 s | 189, 159, 178 s |
| **bozo, final version, 2 runs** | **100, 100** | **100, 100** | 56.4, 59.0 s | 38, 44 s | 142, 157 s |

Raw lines: [before](before.jsonl), [that night](after.jsonl), [final version](final.jsonl). The third line of the latter is the usual test with 22 machines and 30 s, to see that it did not get worse: 22 of 22, all connections kept, a median pause of 0.18 s.

**Why it was hard.** The 100 machines alone used all of the server's processor time. Live moves crawled, and bozo waited 43 s for the first ones ([its log](bozo-before.txt)). It now asks how many programs wait for each processor. Where that is more than 10, it hibernates all machines side by side: each that stops leaves more time for saving the others ([its log](bozo-after.txt), final version). In exchange, all of them pause.

**The missing 2 and 1.** In the first run two machines did not go on counting within half a second, on servers that were still very busy. Their connections were answered all the time. The test did not ask twice then, and we cannot say more about them now.

**The versions.** The first two runs of that night were made before bozo woke machines only where there is room. All three judged a server by one second without idle time. The final version goes by the queue of a minute.

**A run without a result.** One more run of the final version, earlier that day, was cut off by the test's own limit of 40 minutes while it still checked the machines one by one. bozo's log says that all 100 were saved. We do not count it. The test checks 8 at a time now.
