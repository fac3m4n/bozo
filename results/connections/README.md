# Connections stay open, on real servers

`CALLS=1 lab/gate ...` holds one TCP connection open to every machine, from another server and through the cluster's public address (`lab/calls`). Ten times a second it sends the next number, and the machine sends it back. It is never opened again. A connection was kept when it is the same one after the server's death, and every number came back once and in order.

Four EC2 servers `m7i-flex.large` (2 vCPUs, 8 GiB) with nested virtualization and [`lab/pin`](../ec2-stops/README.md), virtax 0.1.26, 30 December 2026. The notice has EC2's form and is ours.

| Way | Machines saved | Connections kept | Pause, median | Longest pause |
|---|---|---|---|---|
| bozo, 3 runs | 22, 22, 22 of 22 | **22, 22, 22** | 0.21, 0.21, 0.18 s | 13.1, 13.5, 0.3 s |
| bozo, **the server terminated by AWS** | 22 of 22 | **22** | 0.18 s | 0.34 s |
| bozo, all only hibernated, 2 runs | 22, 22 of 22 | **22, 22** | 13.4, 13.4 s | 15.9, 28.4 s |
| bozo, beside a machine of 2.5 GiB that never rests | 15 of 15 | **14 of 14** | 0.18 s | 7.1 s |
| bozo, 45 machines, notice of 60 s | 45 of 45 | **45** | 0.31 s | 38.2 s |
| `vx node drain`, 2 runs | 12, 12 of 22 | 12, 12. The other 10 were reset | 0.23, 0.19 s | not counted |

A machine that moves live pauses for a moment. One that is hibernated is silent until it wakes elsewhere, and its connections wait for it. The busy machine has none, as its image lacks the program that answers.

**The real end.** In the other runs we reset the server's kernel. In this one AWS terminated the instance at the deadline (`terminate-instances --skip-os-shutdown`, `lab/aws end`). bozo was done 8.0 s after the notice, all 22 machines had moved live, and the server answered its last ping after 31.3 s ([bozo's log](terminated-by-aws.txt)). One run. It was not a spot instance: our AWS plan does not allow them.

**Where it ends.** With 60 machines of 96 MiB the server of 8 GiB stopped answering while they were being made, before any notice. That run has no result.

**Not tested.** Connections that carry much data, that a machine opened itself, or between machines. Clients that give up sooner than a hibernated machine wakes.

Raw lines: [2026-12-30.jsonl](2026-12-30.jsonl).

## Again, with a later version

The same tests on three workers `r7i.large` (2 vCPUs, 16 GiB), later on 30 December, with the bozo that relieves overloaded servers and wakes machines only where there is room ([raw](2026-12-30-final.jsonl)):

| Way | Machines saved | Connections kept | Pause, median | Longest pause |
|---|---|---|---|---|
| bozo, 3 runs | 22, 22, 22 of 22 | 22, 22, 22 | 0.18, 0.19, 0.17 s | 6.6, 0.3, 0.3 s |
| bozo, **the server terminated by AWS** | 22 of 22 | 22 | 0.20 s | 6.7 s |
| bozo, all only hibernated | 22 of 22 | 22 | 13.4 s | 16.2 s |
| bozo, beside a machine that never rests | 15 of 15 | 14 of 14 | 0.15 s | 0.2 s |

AWS's termination was the second one: the server answered its last ping 31.3 s after the notice, and bozo had been done for 23 s by the test's clock ([its log](terminated-by-aws-2.txt)).

**AWS's own metadata service.** For 20 s the agent on `w0` asked the real one instead of ours. It was answered, and there was no notice, as was right. A real notice we have not seen: only spot instances get one, and AWS does not let us make one yet.
