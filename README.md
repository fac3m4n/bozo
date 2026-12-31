# bozo

A cloud can take a spot server back with as little as 30 seconds of notice. bozo gets every running [Virtax](https://github.com/boxd-sh/virtax) machine off it before then, with what it had in memory and with its connections open.

Made for the virtax holiday hackathon, December 2026.

**See it in 35 seconds, without a server:** `./replay` plays two recorded runs side by side, one with virtax's own drain and one with bozo. It needs Python 3 and nothing else.

## Does it work?

22 machines run on one server. It gets 30 seconds of notice, and is then killed without a goodbye. A machine counts as saved when it runs on another server, still knows a secret that was only ever in its memory, and its disk is right.

| Four EC2 servers | Saved of 22 | Never stopped | Server empty after |
|---|---|---|---|
| `bozo rescue`, 3 runs | 22, 22, 22 | 22, 22, 22 | 7.3, 7.3, 7.3 s |
| `vx node drain`, 4 runs | 12, 12, 12, 12 | 12, 12, 12, 12 | never |

`m7i-flex.large`, nested virtualization, virtax 0.1.25, 64 MiB of random memory in each machine. The first version of bozo saved 22 as well, but had to put 21 of them to sleep.

**With a real spot notice.** On Google Cloud nothing was ours: a spot server with 22 machines, Google's own notice, and Google taking the server away.

| Google Cloud, virtax 0.1.26 | Saved of 22 | Connections kept of 22 | bozo was done after |
|---|---|---|---|
| Notice of 120 s, 3 runs | **22, 22, 22** | **22, 22, 22** | 10, 9, 11 s |
| Google's default of 30 s at most, 1 run | **22** | **22** | 12 s |

The default needs [one setting](deploy/logind-spot.conf) on the server, or Ubuntu shuts down before bozo has begun ([how we found out](results/google/README.md)).

**Connections stay open.** With a client connected to each of the 22 machines, on virtax 0.1.26:

| The same servers | Saved of 22 | Connections kept of 22 | Pause, median |
|---|---|---|---|
| bozo's agent, 3 runs | 22, 22, 22 | **22, 22, 22** | 0.2 s |
| bozo's agent, and **AWS terminates the server** at the deadline, 2 runs | 22, 22 | **22, 22** | 0.2 s |
| `vx node drain`, 2 runs | 12, 12 | 12, 12 | 0.2 s |

45 machines on one server kept all 45 connections too, with a notice of 60 s ([details](results/connections/README.md)).

**100 machines on one server**, with a notice of 2 minutes: bozo saved all 100 and kept all 100 connections, twice. `vx node drain` saved 1. They leave their server no processor time, so bozo has to put them all to sleep: a connection is silent for about 40 s in the median, and for up to 2.6 minutes ([details](results/hundred/README.md)).

**And again and again:** in 110 random rounds with the final version, each with other machines, notices and neighbours, 1,556 of 1,561 machines survived the death of their server. The other 5 were lost in one round, in which our whole lab stood still for half a minute. Earlier versions lost more. [What went wrong, and what was changed](results/rounds/README.md), is written down.

This is no fault of drain. It is made for upkeep, where nobody is in a hurry: it begins at most 2 moves every 5 seconds.

[All results](results/), with the raw lines, the runs that went wrong, and what was not tested.

### A server with too much memory for its notice

5 machines with 900 MiB of real data each, on a server that can send only 400 Mbit/s. In 30 s that is not even two of them.

| The nested lab, virtax 0.1.26 | Unsaved at the notice | Saved of 5 |
|---|---|---|
| bozo's agent with its guard, 3 runs | 172, 171, 168 MiB | **5, 5, 5** |
| without the guard, told the real speed, 2 runs | 5.2 GB | 1, 1 |
| without the guard, not told, 2 runs | 5.2 GB | 0, 0 |
| `vx node drain`, 1 run | 5.2 GB | 0 |

## What it is for

Spot servers cost much less, but whatever has something in memory could not run there. With bozo it can: when the cloud takes a server back, its machines go on elsewhere.

| Runs well on spot with bozo | Why it could not before |
|---|---|
| Sandboxes for AI agents, development machines | Hours of work and open sessions are in memory |
| Long builds, tests, simulations, batch jobs | An interruption means starting over |
| Web servers, chat and game servers | Every user is thrown out |
| Caches and in-memory data, such as Valkey | An empty cache after each interruption |
| Test and staging databases | A crash and a recovery each time |

**Keep on regular servers:** Virtax's control node and the shared pool. All disks, and the memory of machines that sleep, are in the pool, so it must not go away. The same goes for a production database that has no replica, as a notice may fail to come, and for anything that cannot bear a pause of some seconds.

These are uses it is made for. What we tested are machines of our own making: idle ones, one that writes to memory all the time, disks, and open connections.

### What it saves

| EC2 in eu-north-1 | Regular | Spot, mean of 30 days | Less |
|---|---|---|---|
| `r7i.large`, 16 GiB | $0.141 an hour | $0.020 | 86% |
| `m7i.2xlarge`, 32 GiB | $0.428 | $0.091 | 79% |
| `m7i.metal-24xl`, 384 GiB, bare metal | $5.14 | $0.52 | 90% |

**An example:** four regular workers `r7i.large` cost $411 a month. One regular worker and four on spot cost about $162, **about 60% less**, and have one worker more, so that there is room when one is taken back. The control node, the pool and the network come on top in both cases.

Virtax itself is free for individuals, research and small companies. Larger ones pay [from $25 a month for each vCPU of a worker](https://virtax.dev/pricing/), and one worker more costs that too: the same example is then $611 against $412, 33% less. The larger the servers' memory, the more is saved.

**Which clouds:** AWS and Google Cloud notices are built in. Google's was tested with real ones. For any other, a script of a few lines writes the seconds that are left into a file (`--cloud file`). Where servers are never taken back, bozo saves nothing.

Prices from `scripts/spot-prices`, 30 December 2026 ([all](results/spot-prices-2026-12-30.txt)), with 730 hours a month. They change all the time, and differ by region. If a cloud takes back several servers at once, there may be no room for all: then machines sleep in the pool until there is.

## How it works

```mermaid
flowchart LR
    cloud["The cloud<br/>AWS, Google or a file"]
    control["Virtax's control node"]
    subgraph dying["Spot server that is taken back"]
        agent["bozo agent"]
        module["Virtax's kernel module"]
        machines["Running machines"]
    end
    subgraph others["Other servers, bozo agent on each"]
        safe["The same machines,<br/>memory and connections kept"]
    end
    pool[("Shared pool")]
    cloud -- "notice" --> agent
    module -- "what is not saved yet" --> agent
    agent -- "move, hibernate, wake" --> control
    machines == "live move" ==> safe
    machines -- "hibernate" --> pool
    pool -- "wake where there is room" --> safe
```

What happens to each machine:

```mermaid
flowchart TD
    notice(["Notice"]) --> fence["Fence the server, ask every machine how it is"]
    fence --> time{"Can it be moved, with time left<br/>to hibernate all if that fails?"}
    time -- "yes" --> move["Move it live"]
    time -- "no, or the server is overloaded" --> sleep["Hibernate it into the pool"]
    move -- "called off" --> sleep
    move -- "done" --> runs(["Runs on another server"])
    sleep --> room{"Has a server room?"}
    room -- "yes" --> wake["Wake it there"] --> runs
    room -- "not yet" --> asleep["Sleeps in the pool, safe"] --> room
```

A machine can leave a server in two ways, and each has a catch:

| | The machine | The catch |
|---|---|---|
| **Live move** | Keeps running | Cannot be taken back. A move that does not end in time takes the machine down with the server |
| **Hibernation** | Stops for some seconds, or until there is room | Needs only the shared pool, so it works when every other server is full |

bozo uses the first for as long as it can still fall back on the second:

**Before any notice**, the agent's guard keeps the server such that a notice can be met. Virtax's kernel module counts, to the page, what each machine has written since it was last saved. Where all of that would no longer fit in a notice, bozo saves some ahead, as a Virtax point. It takes the machine that frees the most and feels it least, and learns the real speed on the way. If that cannot help, it says `NOT SAFE` now, and not when it is too late.

**At the notice:**

1. **Fence.** No new machine lands on the server.
2. **Ask.** Every machine says how much memory it uses and how busy it is, all at once, in at most 2 s. Nothing is installed in them.
3. **Move**, calm and small ones first. A move begins only if it would end in time though it took 2 times as long as reckoned, or 4 times for a busy machine. The first moves are timed, and the pace follows what the network really does.
4. **Hibernate the rest**, at the last moment that still leaves time to save all of them. If saving turns out slower than expected, that moment comes sooner. It reads from the server's network devices how fast it really goes. If there is no time for all, it saves as many machines as fit, the small ones first.
5. **Wake** them on servers with room. If the server dies first, the bozo on another server does it: each sleeping machine carries a label that says it is to be woken.
6. **Clear.** Virtax itself confirms that the server holds nothing any more, unwritten disk data included.

## What it uses of Virtax

bozo is a service on every worker, beside a released Virtax. There is no fork and no patch.

| Of Virtax | What for |
|---|---|
| Live move | Machines that go on running, and keep their connections |
| Hibernate and wake | The safety net: memory goes to the shared pool, and needs no free server |
| Points | Memory saved ahead of a notice. What a point has kept is not saved again |
| The kernel module, by its own interface | How much each machine has not saved, to the page. The API does not say it |
| Labels | What a dying server leaves behind for the others: "wake this machine" |
| The file API into a machine | How much memory it uses and how busy it is, with nothing installed there |
| `exclude`, and what each worker says of its memory | Nothing new lands on the dying server, and nothing wakes where there is no room |
| `drain` | Only at the very end, on the empty server: Virtax then says itself that no write to a disk is left there |

The order, the pace, the deadline and the choice between moving and hibernating are bozo's own ([src/rescue.rs](src/rescue.rs), [src/guard.rs](src/guard.rs)).

## Run it

You need a Virtax cluster with a shared pool and at least two workers. bozo was built and tested with 0.1.26, and [works with 0.1.27](results/newer/README.md).

```sh
cargo build --release
export VIRTAX_API=... VIRTAX_API_KEY=...

# Empty one server now
target/release/bozo rescue w0 --notice 30s
```

To have it wait for the cloud's notice, run the agent on every worker. [deploy/bozo-agent.service](deploy/bozo-agent.service) is the systemd unit.

```sh
bozo agent --cloud aws      # or google, or file: any program can write the notice
# On Google, make the VM with --preemption-notice-duration=120s and say --leaves 120s
```

Label a machine `bozo=sleep` and it is never moved live, only hibernated.

The agent runs as root, because only root may ask Virtax's kernel module. `--ready-for` says which notice it is always ready for (2 minutes on AWS, else 30 s), and `--ready-for 0s` turns the guard off. A guarded machine can take up to its memory in the pool once more, for its last point.

**On workers with little memory, give Virtax's `put_away` a `keep`** that leaves the system 3 to 4 GiB. By default that is 2 GiB, and on our workers of 8 GiB Linux ended a large busy machine some minutes after it had been saved ([why](results/rounds/README.md)).

If your pool is slow, say so with `--save-rate` (MiB/s, 250 unless given). bozo notices a slower one by itself, but only once it has saved something.

## Try to break it

```sh
lab/gate bozo 30             # 22 machines, 30 s, then the server is killed
lab/gate drain 30            # the same with virtax's own drain
FULL=1 lab/gate bozo 30      # no other server has room
BUSY=1 lab/gate bozo 60 14   # one machine of 2.5 GiB never stops writing to memory
CUT=empty lab/gate bozo 30   # killed the moment bozo says "empty"
CALLS=1 lab/gate bozo 30     # with a connection held open to every machine
```

`lab/host` makes the servers as VMs on one large machine, and `lab/aws` makes them on EC2 (about $0.41 an hour). The tests in `tests/` run 2,000 random rescues against a made-up cluster in about 13 seconds: `cargo test`.

## What it does not do

- **Save a server that dies without notice.** That needs copies made all the time. AWS itself calls its notices [best effort](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/spot-instance-termination-notices.html), so now and then one may not come.
- **Rescue a server that is overloaded already.** One that was nearly out of memory lost all 24 machines in a test. That round is safe now with the guard, and still loses some without it ([the story](results/rounds/README.md)).
- **Beat physics.** What cannot be saved within the notice is lost, and bozo says which machines those are.
- **Keep a server safe whose machines never rest.** It says `NOT SAFE`, and tries again ever more rarely, as each try slows such a machine for a minute or two ([details](results/guard/README.md)).
- **Know for certain which machine is busy** when it decides about a live move. It goes by processor time, which says little about writing to memory.
- **Prove itself on AWS spot, so far.** On Google the notice and the end were real. On AWS the notice has EC2's form and is ours, as AWS does not let us make spot servers yet.
- **Fix EC2.** With nested virtualization on Intel, Virtax machines there can stop by themselves, with or without bozo ([issue 3000](https://github.com/boxd-sh/virtax/issues/3000)). [lab/pin](lab/pin) stopped that in our tests ([numbers](results/ec2-stops/README.md)).

## What is new

Everything in this repository was written during the hackathon, except what [Licence](#licence) names.

Leaving a spot server is not a new idea: Exostellar, MemVerge and Cast AI sell it for other platforms ([who does what](docs/research/prior-art.md)). We found nobody who offers these together, and nothing like it for Virtax:

- a whole server of machines against one deadline, in an order and at a pace that come from measuring
- a safety net that needs no free server
- a guard that knows, to the page, whether the next notice can be met, and acts before it comes
- a test anyone can run that really kills the server and counts who is left

## Licence

bozo is under [Apache-2.0](LICENSE). It talks to Virtax through its SDK, which is Apache-2.0 too. `src/unsaved.rs` follows the layout of one header of Virtax's kernel module, which is GPL-2.0 or MIT, and is used [under MIT](LICENSE-virtax-abi). There is no code of Virtax's core in it, which has [its own licences](https://github.com/boxd-sh/virtax/blob/main/LICENSE).

`.cursor/` is not part of the program. It holds instructions for the AI assistant this was built with. Those marked `.ecc` are from [ECC](https://github.com/affaan-m/ecc) ([MIT](.cursor/skills/LICENSE-ecc)), and those named `virtax` and `boxd-cli` are their makers' own.
