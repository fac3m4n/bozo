# A real spot notice, and a real end, by Google

Here nothing is ours: `w0` is a spot VM of Google Cloud, Google gives it the notice, and Google takes it away. It does that when asked to ([simulate-maintenance-event](https://docs.cloud.google.com/compute/docs/instances/create-use-spot), Google's own way to test preemption), and calls it `Instance was preempted` ([its log](google-says.txt)).

`lab/gcp up`, then `KILL=none CALLS=1 lab/gate spot 120 22 64` and `lab/gcp interrupt w0`: three workers `n2-standard-2` (2 vCPUs, 8 GiB, nested virtualization, [`lab/pin`](../ec2-stops/README.md)), one `e2-standard-2` for control, ingress and the pool, in europe-west4-a. virtax 0.1.26, 30 December 2026. 22 machines with 64 MiB of random memory, and a connection held open to each from another server.

| Google's notice | Machines saved of 22 | Connections kept | bozo was done after | The server's last ping |
|---|---|---|---|---|
| 120 s, 3 runs | **22, 22, 22** | **22, 22, 22** | 10.4, 9.4, 10.5 s | 122.2, 121.4, 122.6 s |
| Google's default, as Ubuntu comes | none that we know of | - | never | about 15 s |
| Google's default, with [logind-spot.conf](../../deploy/logind-spot.conf) | **22** | **22** | 12.3 s | 30.1 s |

The median pause of a connection was 0.18 to 0.33 s, and the longest 7.7 s. All disks were right.

**Google's default is a trap.** Unless a spot VM is made with `--preemption-notice-duration=120s`, Google presses its power button in the moment of the notice. Ubuntu then shuts down, and stops bozo and Virtax first: bozo was ended 1 s after it had heard the notice. Told to ignore the power button, the server runs on until Google cuts its power, 30 s later in our one run. Google calls that time best effort.

**First without a cluster:** `examples/notice.rs` is bozo's own listening code alone, on an `e2-small`. It heard the notice within a second or so of Google's own value turning `TRUE`, and the server was gone 2.5 minutes later ([log](first-notice.txt)).

Raw: [2026-12-30.jsonl](2026-12-30.jsonl). The raw lines of the first two runs were lost by a mistake in a script; what the test had printed of them is there, marked `shortened`. bozo's logs: [1](bozo-1.txt), [2](bozo-2.txt), [3](bozo-3.txt), [5](bozo-5-default-notice.txt).

**Not tested:** a preemption that Google decides on by itself, several servers taken at once, virtax's own drain here. With 120 s drain would have time for all 22, if somebody started it.
