# Virtax machines that stop by themselves on EC2, and what stops that

On EC2 instances with nested virtualization, idle machines stop with `entry failed on cpu 0: 0x7`, with or without bozo ([issue 3000](https://github.com/boxd-sh/virtax/issues/3000)). Here 22 machines run on one worker, nobody touches them for 4 minutes, and we count how many stop (`lab/dying`).

| The worker | Stopped of 22, each round |
|---|---|
| As it is | 6, 5, 5 |
| `waitpkg` hidden from its kernel (`lab/waitpkg`) | 3, 5, 6 |
| `waitpkg` shown again | 5 |
| Every thread of every vmm kept on one CPU (`lab/pin`) | **0, 0, 0** |
| Only the threads of virtual CPUs kept on one (`lab/pin virtax-cpu`) | **0, 0** |

29 December 2026, virtax 0.1.26, `m7i-flex.large` (Xeon Platinum 8488C, 2 vCPUs), kernel 7.0.0-1021-aws, eu-north-1.

**What it says.** The fault needs a thread that moves between CPUs. The processor features that Virtax's team suspected are not it: `waitpkg` changes nothing, and these instances show no PMU at all. [Others see the same](https://github.com/actions/runner-images/issues/15441) with QEMU and Firecracker, and found the same cure. We took the idea from there.

**What it does not say.** Which field the hypervisor below refuses, and whose fault it is. One instance type and one kernel only. Pinning is a workaround: it takes freedom from the scheduler, and a thread can still move in its first 50 ms.

Raw: `d-*.txt`, [waitpkg.txt](waitpkg.txt), [only-virtual-cpus.txt](only-virtual-cpus.txt), and the [kernel's log of a round with 5 failures](dmesg-of-a-round-with-5-failures.txt).
