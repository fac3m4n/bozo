# bozo with virtax 0.1.27

`VIRTAX=0.1.27 lab/aws up`: four EC2 servers `m7i-flex.large` with [`lab/pin`](../ec2-stops/README.md), 30 December 2026. bozo is the same program as with 0.1.26, with the SDK of 0.1.26. The kernel module's list of what is unsaved is the same in both (ABI 2).

| Way | Machines saved | Connections kept | Server empty after | Pause, median |
|---|---|---|---|---|
| bozo, 2 runs | 22, 22 of 22 | 22, 22 | 10.0, 9.5 s | 0.18, 0.19 s |
| bozo, all only hibernated | 22 of 22 | 22 | 11.2 s | 13.5 s |
| bozo, beside a machine that never rests | 15 of 15 | 14 of 14 | 14.2 s | 0.16 s |
| `vx node drain` | 12 of 22 | 12 | never | 0.31 s |

All disks were right. Raw lines: [2026-12-30.jsonl](2026-12-30.jsonl). `./replay` plays the first run and the last ([what it draws from](../replay/)).

**Not tested with 0.1.27:** 100 machines, full neighbours, the random rounds. boxd's kernels cannot run it yet, so our lab stays on 0.1.26.
