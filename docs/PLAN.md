# bozo: the plan

**What:** when a cloud takes a server back, bozo gets every running Virtax machine off it before the deadline, memory and connections included.

**Problem:** spot servers cost much less, but vanish 30 to 120 s after a notice, with everything in memory. Virtax's own drain saved 12 of 22 machines in 30 s. By its code it cannot start more than 2 moves every 5 s ([results](../results/gate/README.md)).

**Promise:** no machine is lost to a server that gave notice. It runs elsewhere, or sleeps in shared storage. Where that cannot be kept, bozo says so before the notice comes, not after.

## Parts

- `bozo agent`, on each worker: hears the notice (AWS, Google, or a test trigger).
- `bozo rescue`: fences the server, plans, paces moves, hibernates the rest in time, wakes them where there is room.
- `bozo check`: says now whether a server could be emptied in its notice.

## Steps

Each step ends with something that could be handed in.

| # | Build | Done when |
|---|---|---|
| 1 | `bozo rescue` with a fixed pace, in Rust | Saves 22 of 22 in the gate, three runs in a row |
| 2 | Pace that adjusts itself, and the hibernation safety net | Saves every machine when the other workers are full |
| 3 | Agent and notice listeners | A fake AWS or Google notice starts the rescue by itself |
| 4 | Hard cases: busy memory, disk writes, open connections, a different processor | A table of what is saved and what is not, next to plain drain |
| 5 | README, 3-minute video, **first hand-in by 31 December** | Handed in |
| 6 | If time allows: a real spot interruption on AWS, then points taken ahead for busy machines, then `bozo check` | Handed in again by 2 January, 23:59 CET |

If time runs short, cut from the bottom of step 6 upwards. Steps 1, 2 and 4 are what the judges score.

## Main risks

- **Hibernating may be all we need.** It was the fastest way in one run. If it stays so on bigger machines, bozo gets simpler: hibernate first, move only what must not pause.
- **Lab against reality.** All lab servers share one host. Only step 6 shows a real network.
- **Processors.** A machine only goes on where the processor has the same features.
