# The agent hears the notice by itself, and may die with its server

`lab/gate agent 30`: `bozo agent` runs on all three workers. A metadata service of the lab's own, on `w0`, answers as EC2's does and gives a notice of 30 s. The agent on `w0` does the rescue, and `w0` is killed. 22 machines, 16 MiB written to every disk just before.

| Server killed | Survived of 22 | Asleep at that moment | Server empty after |
|---|---|---|---|
| At the deadline | 22, 22 | 0, 13 | 23.5, **29.3** s |
| When it was empty, every machine labelled `bozo=sleep` | 22, 22 | 20, 22 | 14.7, 15.3 s |

What slept was woken by the agent on `w1`. It knew of it by the label `bozo.wake`, which the first agent had put on each machine before it hibernated it. No such label was left afterwards, and the owner's own label was still on all 22. No disk was wrong.

29 December 2026, virtax 0.1.26, the nested lab.

## Open: 29.3 of 30 seconds

One rescue was over 0.7 s before the server went. bozo means to be done 3 s before. Nothing was lost, but by luck. Why it took so long is not known: the end of the agent's log was lost with the server. Rescues also took longer with the agent on the server itself (23.5 and 29.3 s) than when bozo ran outside it (12 to 16 s, on 0.1.25).
