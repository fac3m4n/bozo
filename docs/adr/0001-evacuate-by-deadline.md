# 1. Evacuate a worker by its deadline, from outside virtax

Date: 29 December 2026. Status: accepted.

## Context

A spot server is taken back 30 to 120 s after a notice. `vx node drain` starts at most 2 moves every 5 s and knows no deadline ([gate results](../../results/gate/README.md)). What is still on the server when it goes loses its memory and waits for a server that is not coming back.

## Decision

Build a separate program in Rust on the public `virtax` SDK. No patch to virtax for the first version.

1. **Hear the notice**: an agent on each worker for AWS, Google and a test trigger.
2. **Fence**: exclude the worker, so nothing new lands on it.
3. **Plan by deadline**: for each machine choose a live move, or hibernate and wake elsewhere. Those likeliest to miss the deadline go first.
4. **Pace by measurement**: start low, add work while throughput rises, back off when it falls. The gate shows that too few live moves at once lose machines, and too many do too. Hibernating took all at once well, in one run.
5. **Always end safe**: before the deadline, whatever cannot finish moving is hibernated into the pool, even if no worker has room to wake it yet.

Later, if time allows: points taken ahead for machines that write a lot, and a processor check before a destination is chosen.

## Consequences

- Works with released virtax, and a judge can run it on an existing cluster.
- We cannot change how fast one move goes, only which, when and how many.
- Hibernating needs only the pool, not a free worker. It is the safety net when neighbours are full.
