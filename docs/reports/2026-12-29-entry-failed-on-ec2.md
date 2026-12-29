# Draft for #virtax-bugs

Not posted yet. Checked against the issues on 29 December 2026: none names this failure.

---

**On EC2 with nested virtualization, about 1 in 5 idle machines stops by itself within minutes: "entry failed on cpu 0: 0x7"**

**What I ran.** Virtax 0.1.25 on four `m7i-flex.large` (not metal), eu-north-1, with `CpuOptions NestedVirtualization=enabled`. One control and ingress node that also serves the pool over NVMe/TCP, and three workers.

- Xeon Platinum 8488C, 2 vCPUs, 8 GiB
- Ubuntu 26.04, kernel `7.0.0-1021-aws`

I make 22 `oci` machines on one worker (busybox 1.37, 1 vCPU, 256 MiB, 64 MiB of random data in `/dev/shm`, then a shell loop that counts five times a second), and touch nothing.

**What I expected.** They keep running. On AMD servers with nested KVM the same machines do.

**What happened.** In each of five series, 4 or 5 of the 22 stopped within four minutes, most of them in the first 90 seconds. `vx machine get`:

```text
      Phase: stopped
 Called off: run, 2026-12-29 08:56:10Z: the host's kernel refused to enter a processor of the machine: entry failed on cpu 0: 0x7
```

The worker's log:

```text
WARN virtax_worker::work: the machine's vmm ended by a fault while it ran: it is stopped, and says why id=mch_99e96d98ab6895b165db why="the host's kernel refused to enter a processor of the machine: entry failed on cpu 0: 0x7"
```

With `kvm_intel.dump_invalid_vmcs=1`, from one of them:

```text
kvm_intel: *** Control State ***
kvm_intel: CPUBased=0xb5a06dfa SecondaryExec=0x061010fa TertiaryExec=0x0000000000000000
kvm_intel: PinBased=0x0000007f EntryControls=000053ff ExitControls=000befff
kvm_intel: VMEntry: intr_info=000000ec errcode=00000000 ilen=00000000
kvm_intel: VMExit: intr_info=00000000 errcode=00000000 ilen=00000002
kvm_intel:         reason=0000000a qualification=0000000000000000
kvm_intel: TSC Offset = 0xfffffdc6a282fff2
kvm_intel: TSC Multiplier = 0x0001000000000000
TPR Threshold = 0x00
```

**What I tried.** `kvm_intel` loaded with `enable_apicv=0`: 5 of 22 still stopped, twice. Then with `preemption_timer=0` as well: 4 and 5 of 22.

**What I do not know.** Whether this is Virtax's, the kernel's or EC2's. I have not tried 0.1.26, another kernel, or a metal instance. I know the AWS guide uses metal. If you know that nested EC2 does not work, a line in the guide or a check in `virtax-install` would have saved me the search.

I can make the servers again within minutes and collect whatever helps.
