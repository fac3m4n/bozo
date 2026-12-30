# bozo: the plan

**What:** when a cloud takes a server back, bozo gets every running Virtax machine off it before the deadline, memory and connections included.

**Problem:** spot servers cost much less, but vanish 30 to 120 s after a notice, with everything in memory. Virtax's own drain saved 12 of 22 machines in 30 s. By its code it cannot start more than 2 moves every 5 s ([results](../results/gate/README.md)).

**Promise:** at every moment, what a server has not saved yet fits in the notice it would get. So a server that gives notice loses no machine. Where the promise cannot be kept, bozo says so before any notice comes. Answers are not held back one by one, unlike in Understudy and Outlive, which also cover servers that die without a word. Saving early does slow a busy machine for a while, so it is done only on servers that need it.

## Parts

- `bozo guard`: measures how fast each server can save, tracks what each machine has not saved, and takes points early only when the rest would no longer fit. Machines whose memory mostly rests go first: they give the most room and feel it least ([test](../results/early/README.md)).
- `bozo rescue`: at the notice, fences the server, moves what must stay connected, hibernates the rest in time, and wakes it where there is room.
- `bozo agent`, on each worker: hears the notice (AWS, Google, or a test trigger).

## Steps

| # | Build | Done when |
|---|---|---|
| 0 | **Test: do early points bound the rest for busy machines, at a bearable cost?** | **Done.** Yes for resting memory, at a slowdown of 12 to 17 s. No for a machine that is busy in 1 GiB: leave that for the notice |
| 1 | `bozo rescue` in Rust, with a pace that adjusts itself | **Done**: 22, 22, 22 ([results](../results/rescue/README.md)) |
| 2 | Hibernation as the safety net | **Done** for small machines: nothing lost in 2 runs |
| 2b | Busy and large machines: never begin a move that may not end in time | **Done** for one busy machine among small ones ([lab](../results/hard/README.md), [EC2](../results/aws/README.md)). Processor time alone tells busy from calm badly |
| 3 | `bozo guard`, as a part of the agent | **Done** for large machines at rest: 5 of 5 with it and 0 of 5 without ([results](../results/guard/README.md)) |
| 3b | The guard leaves alone a machine that points do not help | **Done**: back at full speed in the third minute, and before never ([results](../results/guard/README.md)) |
| 4 | Agent and notice listeners | **Done** with a made-up EC2 notice: 22 of 22 in 4 runs, also when the agent dies with its server ([results](../results/agent/README.md)). Google's is tested without a server only |
| 4b | Be done in time when the agent runs on the server itself | One run ended 0.7 s before the server did. Not seen again in 7 runs ([results](../results/agent/README.md)) |
| 5 | README, 3-minute video, **first hand-in by 31 December** | Handed in |
| 6 | Scale and proof: about 100 machines on a server, hundreds of cuts, connections, other processors | Every run published, failures too |
| 7 | Real servers on AWS: **first session done** ([results](../results/aws/README.md)). One server was really terminated by AWS, with all 22 machines and connections kept ([results](../results/connections/README.md)). Still to do: that on video. A real spot notice needs another plan than our free one | On video. Final hand-in by 2 January, 23:59 CET |
| 8 | A real spot notice | **Done on Google Cloud**: Google gave it, and took the server, five times ([results](../results/google/README.md)). AWS does not let us make spot servers |

## Main risks

- **The guard may rarely be needed.** Where the network can save a whole server in its notice, `bozo rescue` alone is enough. It decides on servers with much memory for their network.
- **Hibernating may be all we need.** It was the fastest way in one run. If it stays so on bigger machines, bozo gets simpler: hibernate first, move only what must not pause.
- **Lab against reality.** All lab servers share one host. Only step 7 shows a real network.
- **Machines stop by themselves on EC2.** 3 to 6 of 22 within minutes, without bozo. Keeping their threads on one CPU avoids it ([results](../results/ec2-stops/README.md)), so a demo there needs `lab/pin`.
- **Waking needs room.** Without `put_away` Virtax wakes a machine only where up to twice its memory is free. bozo should say so before a notice comes.
- **Processors.** A machine only goes on where the processor has the same features.
