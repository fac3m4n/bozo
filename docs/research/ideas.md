# Ranked ideas

Written 29 December 2026. Scores are our judgement, out of 5. **Fit**: what it does with Virtax and how hard it is, which is all the judges score. **New**: distance from the 143 public entries in [entries.md](entries.md), not from products on the market. **Ship**: odds of a finished, measured entry by 2 January.

| # | Idea | Fit | New | Ship | Total |
|---|---|---|---|---|---|
| 1 | Run Virtax on spot servers: evacuate before the deadline | 5 | 5 | 4 | 14 |
| 2 | One processor baseline for mixed servers | 4 | 5 | 4 | 13 |
| 3 | Power off idle servers, bring them back on demand | 4 | 4 | 4 | 12 |
| 4 | A shared pool from the workers' own disks | 5 | 5 | 1 | 11 |
| 5 | Measure what forks leak to each other | 4 | 5 | 2 | 11 |
| 6 | Installer for AWS or Google Cloud | 2 | 4 | 4 | 10 |
| 7 | Import VMs from VMware or Proxmox | 2 | 3 | 4 | 9 |

## 1. Spot servers (recommended)

**In one line:** the cloud says "this server is gone in 120 seconds", and every machine on it is running somewhere else before it dies, memory and connections included.

**Why it matters.** Spot servers are cheap because they can be taken away. That rules out anything that keeps state in memory. AWS gives [two minutes](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/spot-instance-termination-notices.html). Google gives [up to 30 seconds, or 120 if asked](https://docs.cloud.google.com/compute/docs/instances/spot). AWS has allowed KVM on [ordinary instances](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/amazon-ec2-nested-virtualization.html) since February 2026, so Virtax workers may no longer need bare metal there. We have not tried it, and Virtax's AWS guide still uses metal instances.

**What Virtax does today.** `vx node drain` moves two machines at a time with no deadline. It waits if nobody has room, and a machine that writes memory fast can have its move called off. After the deadline, what is left is stuck with a server that is gone.

**What we would build**

1. An agent on each worker that hears the notice (AWS, Google, or a test command).
2. A planner that knows the deadline and picks for each machine: move it live, or hibernate it into the pool and wake it elsewhere. Riskiest first, as many at once as the network takes.
3. Points taken ahead of time, adjusted to each machine's write rate, so what is left to save always fits in the notice. In the source, a memory layer already in the pool "is not saved again".
4. A check beforehand that the other workers have the room and the processor features, with a warning while there is still time.
5. A test that really cuts the server off at the deadline and counts what survived, next to plain `vx node drain`.

**Prior work:** [SpotCheck](https://doi.org/10.1145/2741948.2741953) (EuroSys 2015) did bounded-time migration on Xen. We found no entry that mentions spot or preemption notices. Outside the hackathon the idea is not new: see [prior-art.md](prior-art.md).

**Nearest entries:** Understudy, Lazarus, Outlive and As You Were handle a server that dies *without* warning. Understudy holds every answer for a new point, 321 to 478 ms by its own figures. We use the warning, so normal traffic is not held back. Lifeboat restores from off-site backups. vx-pack moves machines to share memory.

**Risks, and the test that settles each**

| Risk | Test | If it fails |
|---|---|---|
| Plain drain is already fast enough | Drain a full worker with idle, busy and too-big-to-fit machines | Aim at 30 s notices, or go to idea 2 |
| Points ahead of time slow machines down | Latency with a point every 10, 30 and 60 s | Only for machines that need it |
| Merged memory layers must be saved again | Watch bytes sent to the pool per point | Fewer points, or keep the base point |
| Triple nesting hides the gain | Same test on real cloud servers | Report ratios, not seconds |

**Smallest version worth handing in:** items 1, 2 and 5. Items 3 and 4 make it a contender.

## 2. One processor baseline for mixed servers

A machine is shown the processor it started on and can only continue on one with the same features. Virtax finds a mismatch when it restores, not when it picks the server. Lifeboat reports that 30 of 48 restores on new servers could not keep their memory for this reason. VMware and Proxmox let you set a common processor model. We would compute the baseline for a cluster, start machines with it, and make placement respect it. This needs a patch to Virtax's core. It also makes idea 1 work on mixed spot servers, so it is the natural second half.

## 3. Power off idle servers

VMware's DPM for Virtax: pack machines onto fewer servers with live moves, hibernate the idle ones, switch empty servers off, and switch them on before they are needed. vx-pack covers part of the packing. It reuses idea 1's planner.

## 4. A shared pool from the workers' own disks

Today several workers need an NVMe/TCP target or a bucket. A replicated target on the workers' own disks would remove the largest barrier for small users. It is the hardest item here, a bug loses data, and boxd says its own is coming soon.

## 5. What forks leak to each other

Machines from one point share physical memory pages. That is the known setting for cache-timing attacks between tenants. Nobody has measured it here. Findings would have to go to boxd privately first, so we might not be able to show them by the deadline. Nested, shared CPUs also make the timing noisy.

## 6 and 7. Installers and importers

The hackathon page asks for a cloud installer and we found none among the entries. Useful, but mostly plumbing, and the judges score difficulty. A small version of 6 could serve as idea 1's demo setup. Importing overlaps with Touchdown, which moves live Linux servers in.

## Stay away from

Postgres branches (14 entries on databases), agent sandboxes and fork-and-race (26), chaos and time-travel debugging (23), rewind in place (3 already patch the VMM), metering (6), SDKs and Terraform (5), Kubernetes on forks (several, some very complete).

## Where the ideas came from

The hackathon and roadmap pages, Virtax's docs, source and issues, the entries, competitors' release notes, Hacker News, Lobsters and systems papers. On Hacker News this year: [Firecracker inside EC2](https://news.ycombinator.com/item?id=48556561) (322 points), [leaving VMware](https://news.ycombinator.com/item?id=48576838) (409) and [deterministic Firecracker](https://news.ycombinator.com/item?id=50924597) (100). Going by their titles, the spot tools there predict or tolerate interruptions. We saw none that moves running VMs.
