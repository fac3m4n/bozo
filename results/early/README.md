# Do early points bound what is left to save, and at what cost?

Made with `lab/early`: one machine with a 2 GiB program (`lab/guest/dirty.c`) that writes pages at random places of its busy part, at a set rate. Then it is hibernated, as at a notice. Memory was compared after each wake: no wrong page in any run.

| Busy part, rate | Early points | Left to save | Hibernated in | Rate the program reached |
|---|---|---|---|---|
| 256 MiB, 50 MiB/s | none | 2,202 MiB | 5.4 s | 50 |
| 256 MiB, 50 MiB/s | one, a minute before | 274 MiB | 1.1 s | 17 at the lowest, full again after 12 s |
| 256 MiB, 50 MiB/s | every 10 s | 143 MiB | 0.8 s | 20 on average, never full again |
| 256 MiB, 200 MiB/s | none | 2,202 MiB | 5.4 s | 200 |
| 256 MiB, 200 MiB/s | one, a minute before | 275 MiB | 1.0 s | 14 at the lowest, full again after 17 s |
| 1 GiB, 200 MiB/s | one, a minute before | 690 MiB | 2.1 s | 16 at the lowest, 36 at the end: **not back within the test** |

29 December 2026, virtax 0.1.25, the lab of three nested workers on one boxd machine. One run each.

## What it says

- **One point is enough for memory that rests.** What is left is then the busy part and little more.
- **Each busy page costs once per point.** Here that is about 0.2 ms, so some 20 MiB/s, on machines three levels of virtualization deep. Others measured 0.06 to 0.13 ms at two levels ([#2412](https://github.com/boxd-sh/virtax/issues/2412)), which is what a cloud server would give. We have not measured that.
- **So points by the clock are wrong.** Take them only when a server's unsaved memory nears what fits in the notice, and from machines whose memory mostly rests. Leave very busy machines for the notice itself.
- **This lab does not need early points.** It saves about 400 MiB/s, so 30 s is enough for all 8 GiB of a worker. They matter where memory is large for the network, or the notice is short.

## Not clean

- The run with a point every 5 s failed: the machine did not answer for its log in time. The test now asks again.
- The first run of the second set began while an earlier one was still ending on the same worker.
