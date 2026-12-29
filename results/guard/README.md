# Large machines on a slow network, with and without the guard

`SLOW=400mbit MEMORY_MIB=1200 WAIT=160 lab/gate agent 30 5 900`: 5 machines of 1,200 MiB with 900 MiB of random data each. Their server sends at most 400 Mbit/s, which was 42 MiB/s in practice. So a notice of 30 s leaves time for about 1 GiB, and there are 5. The server is then killed. A machine survived when it runs elsewhere, has its token, goes on counting, and the checksum of its 900 MiB is right.

| Way | Unsaved at the notice | Survived of 5 | Server empty after |
|---|---|---|---|
| Agent with the guard | 679, 469 MiB | **5, 5** | 19.0, 18.1 s |
| Agent without it, told the speed (`SAVE_RATE=45`) | 5,152, 5,151 MiB | 1, 1 | never |
| Agent without it, not told | 5,150, 5,150 MiB | 0, 0 | never |
| `vx node drain` | 5,150 MiB | 0 | never |

29 December 2026, virtax 0.1.26, the nested lab. Raw lines: [2026-12-29.jsonl](2026-12-29.jsonl).

**What the guard did.** It began at bozo's guess of 250 MiB/s, took a point of one machine, saw that this took 19 s for 790 MiB, and lowered its number. Then it saved the others one after the other, in about two minutes. All that was before the notice.

**What changed between the runs.** In the first run without the guard bozo hibernated all five at once, and none was over in time. Since then it saves only as many as fit, the small ones first. That needs the right speed: told 45 MiB/s it saves the one that fits. Not told, it still loses all five, because it believes in 250 MiB/s until the first save is over. The guard measures the speed, so with it this does not happen.

## Not clean

- One run without the guard is left out: the notice came while the machines were still filling their memory. The test now waits until all of them count.
- **With a busy machine of 2.5 GiB beside three of 1,000 MiB, 4 of 4 survived, and that was partly luck.** 40 s before the notice the guard had said `NOT SAFE: 1446 MiB are unsaved, a notice leaves time for 732`. It was right. A point of the busy machine was then under way when the notice came, and had already sent a part. The 276 MiB in the raw line leave that point out.
- **A guard is not free for a machine that never rests.** It may take a point of it every minute, and right after a point each page it writes costs about 0.5 ms in this lab: a program made to write 200 MiB/s reached 8. bozo should leave such a machine alone and only say that it is not safe.

## Not tested

The guard on a real server, on machines that change between calm and busy, over hours, and with many machines. What it costs a busy machine was measured only once per case ([early points](../early/README.md)).
