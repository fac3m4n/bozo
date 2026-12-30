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

## What it costs a machine that never rests

`lab/hurt`: three machines at rest and one of 2.5 GiB, on the same slow server. Two programs in the big one each want to write 200 MiB/s to 512 MiB of their memory. No notice comes. This is what one program reached, minute by minute, once both had begun:

| Guard | MiB/s in each minute | Points of the busy machine |
|---|---|---|
| None | 200 all the time | 0 |
| The first version | 9, 23, 15, 12, 14, 18, 12 | 8 |
| The second version | 9, 92, 200, 200, 200, 200, 200, 200, 200, 190, 23 | 1, and a second one begun after 10 minutes |
| As it is now, 30 December | 7, 13, 129, 200, 200, 200, 200, 200, 200, 200, 200 | 2 |

One run of each, virtax 0.1.26, 29 December 2026 ([raw](2026-12-29-cost.jsonl)). No page was wrong. The first version gave fewer minutes, because its programs were too slow to report each second.

**Why.** After a point, each page costs its machine once when it is first written again. The first version looked after 20 s how much had come back. This machine was so slowed by then that little had, so the next point looked worthwhile, and that slowed it again. Now the guard asks whether a point would last 10 minutes at the pace seen so far. One that does not is repeated after 10 minutes, then 20, then 40, up to 4 hours. Meanwhile it says `NOT SAFE`.

**What is left of it.** One or two slow minutes at each try. A server whose machines never rest is not made safe by this, only told of.

## A guard that left the wrong machines alone

The second version left a machine alone for 10 minutes when a point of it did not last. Then the table at the top was not true any more: in the same test 2 of 5 survived ([raw](2026-12-30.jsonl), first line). Machines that are still loading look like ones that never rest. The guard had taken points while they filled their memory, saw it grow, and left them alone, and the notice came before the 10 minutes were over. We found it only when we rehearsed the video.

Now each machine gets one more point after 2 minutes, and the long waits begin after that one. With it 5 and 5 of 5 survived (the other two lines). A third run gave no result, as its machines had not filled their memory in the 5 minutes that the test allowed. For a machine that never rests this costs one more slow minute.

Those two rescues were over 22 and 25 s after the notice, with 26 s to use, though hardly anything was left to save. bozo had waited for a live move to be timed, and none had begun, as the machines were too large. It does not wait for that any more: in three more runs 5, 5 and 5 of 5 survived, and the server was empty after 9.6, 8.6 and 9.1 s (the last three lines).

## Not tested

The guard on a real server, on machines that change between calm and busy, over hours, and with many machines. What it costs a busy machine was measured only once per case ([early points](../early/README.md)).
