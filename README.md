# bozo

A cloud can take a spot server back with as little as 30 seconds of notice. bozo gets every running [Virtax](https://github.com/boxd-sh/virtax) machine off it before then, with what it had in memory.

Made for the virtax holiday hackathon, December 2026.

## Does it work?

22 machines run on one server. It gets 30 seconds of notice, and is then killed without a goodbye. A machine counts as saved when it runs on another server, still knows a secret that was only ever in its memory, and its disk is right.

| Four EC2 servers | Saved of 22 | Never stopped | Server empty after |
|---|---|---|---|
| `bozo rescue`, 3 runs | 22, 22, 22 | 22, 22, 22 | 7.3, 7.3, 7.3 s |
| `vx node drain`, 4 runs | 12, 12, 12, 12 | 12, 12, 12, 12 | never |

`m7i-flex.large`, nested virtualization, virtax 0.1.25, 64 MiB of random memory in each machine. The first version of bozo saved 22 as well, but had to put 21 of them to sleep.

This is no fault of drain. It is made for upkeep, where nobody is in a hurry: it begins at most 2 moves every 5 seconds.

[All results](results/), with the raw lines, the runs that went wrong, and what was not tested.

## How it works

A machine can leave a server in two ways, and each has a catch:

| | The machine | The catch |
|---|---|---|
| **Live move** | Keeps running | Cannot be taken back. A move that does not end in time takes the machine down with the server |
| **Hibernation** | Stops for some seconds, or until there is room | Needs only the shared pool, so it works when every other server is full |

bozo uses the first for as long as it can still fall back on the second:

1. **Fence.** No new machine lands on the server.
2. **Ask.** Every machine says how much memory it uses and how busy it is, all at once, in at most 2 s. Nothing is installed in them.
3. **Move**, calm and small ones first. A move begins only if it would end in time though it took 2 times as long as reckoned, or 4 times for a busy machine. The first moves are timed, and the pace follows what the network really does.
4. **Hibernate the rest**, at the last moment that still leaves time to save all of them. If saving turns out slower than expected, that moment comes sooner.
5. **Wake** them on servers with room. If the server dies first, the bozo on another server does it: each sleeping machine carries a label that says it is to be woken.
6. **Clear.** Virtax itself confirms that the server holds nothing any more, unwritten disk data included.

## Run it

You need a Virtax 0.1.26 cluster with a shared pool and at least two workers.

```sh
cargo build --release
export VIRTAX_API=... VIRTAX_API_KEY=...

# Empty one server now
target/release/bozo rescue w0 --notice 30s
```

To have it wait for the cloud's notice, run the agent on every worker. [deploy/bozo-agent.service](deploy/bozo-agent.service) is the systemd unit.

```sh
bozo agent --cloud aws      # or google, or file: any program can write the notice
```

Label a machine `bozo=sleep` and it is never moved live, only hibernated.

If your pool is slow, say so with `--save-rate` (MiB/s, 250 unless given). bozo notices a slower one by itself, but only once it has saved something.

## Try to break it

```sh
lab/gate bozo 30             # 22 machines, 30 s, then the server is killed
lab/gate drain 30            # the same with virtax's own drain
FULL=1 lab/gate bozo 30      # no other server has room
BUSY=1 lab/gate bozo 60 14   # one machine of 2.5 GiB never stops writing to memory
CUT=empty lab/gate bozo 30   # killed the moment bozo says "empty"
```

`lab/host` makes the servers as VMs on one large machine, and `lab/aws` makes them on EC2 (about $0.41 an hour). The tests in `tests/` run 2,000 random rescues against a made-up cluster in about 13 seconds: `cargo test`.

## What it does not do

- **Save a server that dies without notice.** That needs copies made all the time.
- **Beat physics.** What cannot be saved within the notice is lost, and bozo says which machines those are.
- **Know for certain which machine is busy.** It goes by processor time, which says little about writing to memory.
- **Run on a real spot notice, so far.** The notice in our tests has EC2's form, but we send it ourselves. Our AWS plan does not allow spot servers.
- **Fix EC2.** With nested virtualization on Intel, Virtax machines there can stop by themselves, with or without bozo ([issue 3000](https://github.com/boxd-sh/virtax/issues/3000)). [lab/pin](lab/pin) stopped that in our tests.

## What is new

Leaving a spot server is not a new idea: Exostellar, MemVerge and Cast AI sell it for other platforms ([who does what](docs/research/prior-art.md)). We found nobody who offers these together, and nothing like it for Virtax:

- a whole server of machines against one deadline, in an order and at a pace that come from measuring
- a safety net that needs no free server
- a test anyone can run that really kills the server and counts who is left

## Licence

bozo is under [Apache-2.0](LICENSE). It talks to Virtax through its SDK, which is Apache-2.0 too, and contains no code of Virtax's core, which has [its own licences](https://github.com/boxd-sh/virtax/blob/main/LICENSE).

`.cursor/` is not part of the program. It holds instructions for the AI assistant this was built with. Those marked `.ecc` are from [ECC](https://github.com/affaan-m/ecc) ([MIT](.cursor/skills/LICENSE-ecc)), and those named `virtax` and `boxd-cli` are their makers' own.
