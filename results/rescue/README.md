# First rescues by bozo

Made with `lab/gate bozo 30`, as the [drain gate](../gate/README.md): 22 machines on one worker, 30 s of notice, then the worker is killed. Survived means: runs on another worker, with the same token in memory, and still counts.

| Neighbours | Survived of 22 | Never stopped | Slept, then woken by bozo | Asleep until there was room | Server empty after |
|---|---|---|---|---|---|
| With room | 22, 22, 22 | 19, 21, 22 | 3, 1, 0 | 0, 0, 0 | 15.6, 13.7, 12.1 s |
| Full | 22, 22 | 8, 7 | 0, 1 | 14, 14 | 10.3, 10.2 s |

`vx node drain` saved 12, 12 and 12 with room. It was not run with full neighbours.

With full neighbours, the machines that slept were woken by the test after the worker was dead and room was made. Their memory was right.

29 December 2026, virtax 0.1.25, the nested lab on one boxd machine. bozo was told that the lab saves 400 MiB/s (`--save-rate`). It does not measure that itself yet. The `empty_after_s` outside `bozo` in the raw lines is the test's own clock.

## Not clean

- One round with full neighbours never began: the test could not place its 22 machines on the worker, which had just come back from the kill. bozo was not involved.
- In the first run Virtax called off 3 moves, because the other worker did not take the last of the machine within 1 s. bozo put those machines to sleep. This is what the sleep is for, but it also says that its pace was too high at that moment.

## Not tested

Busy machines, large ones, and connections from outside. **A busy machine is the known danger:** Virtax refuses to hibernate a machine that is moving, and a move cannot be taken back, so one that never ends takes its machine down with the server. The test `a_move_that_never_ends_costs_only_its_own_machine` shows that it costs no other.
