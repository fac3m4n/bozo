# Public hackathon entries

143 public GitHub repos found on 29 December 2026 by searching repository names, descriptions, READMEs and code. Install probes, unchanged forks of virtax and mirrors are left out. Private entries cannot be seen, and more will appear before the deadline.

Descriptions are the teams' own claims, shortened. We ran none of them. READMEs are in `.local/docs/entries/`.

| Theme | Entries |
|---|---|
| AI agents and sandboxes | 26 |
| Failure testing, time travel, debugging | 23 |
| Security, identity, randomness of forks | 16 |
| Postgres and databases | 14 |
| Rewind in place, faster wake, memory | 13 |
| Kubernetes, containers, Lambda, scale to zero | 12 |
| CI, previews, other | 12 |
| Surviving a dead server or process, backup | 8 |
| Metering and observability | 6 |
| SDKs and Terraform | 5 |
| Networking and shared storage | 4 |
| Placement and scheduling | 2 |
| GPU | 2 |

## Postgres and databases

- [aliiqbal24/pennyglass](https://github.com/aliiqbal24/pennyglass): Fork a live SQLite guest on Virtax to catch migration errors that balance to the cent
- [beyond-vibe/offshoot](https://github.com/beyond-vibe/offshoot): Fork a running Postgres into an isolated, writable branch on virtax (virtax Holiday Hackathon 2026)
- [BhigC/pgvx](https://github.com/BhigC/pgvx): To smoke-test the CLI, proxy, API, and migration lab without a Linux KVM host, pass `--mock` or set `PGVX_MOCK=1`: cargo test cargo run -- --mock ...
- [dc-infosec/receipt-drill](https://github.com/dc-infosec/receipt-drill): Reproduce a lost reservation with live Virtax Points and five cold boots. Verify the evidence offline.
- [gifarz/vxpg](https://github.com/gifarz/vxpg): Branchable, scale-to-zero PostgreSQL 17 co-designed with VirtaX: native C hint-bit/PRNG extension, active eBPF TCX dataplane, /dev/virtax-control ...
- [Icecubesaad/branchdb-merge-lab](https://github.com/Icecubesaad/branchdb-merge-lab): Test the merge order of two database changes before they reach checkout. Open the demo · Watch the walkthrough · Transcript Create two branches in ...
- [itsolaph/warmbranch](https://github.com/itsolaph/warmbranch): Memory-preserving PostgreSQL branching on Virtax
- [ledondev520/ForkProof](https://github.com/ledondev520/ForkProof): Fork a live checkout after commit and shrink a duplicate sale to two events with Virtax.
- [linoxbt/Akuda](https://github.com/linoxbt/Akuda): Akuda is self-hosted managed Postgres on virtax. Destroy the whole server and one command brings the database back on a new one at the second you ...
- [ParanormalRave/dryfork](https://github.com/ParanormalRave/dryfork): virtax is a service that copies whole virtual machines, memory and all, so you can experiment on a copy instead of the real thing. Dryfork uses it ...
- [sajadxdp0/branchdb](https://github.com/sajadxdp0/branchdb): Private copy-on-write PostgreSQL branches on Virtax
- [sameerbandaru/fission](https://github.com/sameerbandaru/fission): FISSION: cooperative distributed execution branching for PostgreSQL on Virtax microVMs
- [Timidan/pgfork](https://github.com/Timidan/pgfork): Instant branches of a running Postgres, memory included, on Virtax microVMs
- [YangMakes/Locklane](https://github.com/YangMakes/Locklane): Replay a live PostgreSQL lock queue on Virtax and measure the smallest interventions that restore service.

## Failure testing, time travel, debugging

- [17291856/noreturn](https://github.com/17291856/noreturn): Finds a failure in a distributed system, then the moment after which it could not be prevented.
- [abstradeapi/Stackfork](https://github.com/abstradeapi/Stackfork): Fork a whole multi-machine application stack on Virtax at one instant. Virtax forks one machine at a time: a `point` is a snapshot with memory, ...
- [alexandrubala/RewindLens](https://github.com/alexandrubala/RewindLens): Causal incident debugging through live-state snapshots and isolated Virtax microVM forks.
- [antoine-olivier/twicedead](https://github.com/antoine-olivier/twicedead): Recursive crash-during-recovery fuzzer for SQLite/ext4 on real Linux kernels using all 4 Virtax primitives
- [connex123/Tomograph](https://github.com/connex123/Tomograph): Tomograph records what changes when you fork a running Virtax machine. Follow a retry bug from memory through two independent disk inspections to ...
- [duongnq2798/later](https://github.com/duongnq2798/later): Runs copies of a live virtax machine weeks into the future, in minutes, and finds when its service begins to fail.
- [Eren-dotcom/forkdiff-virtax](https://github.com/Eren-dotcom/forkdiff-virtax): ForkDiff same-Point HTTP regression diffing on virtax microVMs
- [itssaharsh/whodunit](https://github.com/itssaharsh/whodunit): Ask a running server who changed a value a minute ago, and get the line of code that did it. Built on virtax.
- [JahanzaibMohsin9/ramify](https://github.com/JahanzaibMohsin9/ramify): Fork a whole running cluster on Virtax, break each copy differently, and find the moment it was doomed.
- [Mahrez-cmd/rhod](https://github.com/Mahrez-cmd/rhod): A time-travel debugger for Virtax machines: finds the request that broke your app, and tests its answer
- [Makabeez/aftershock](https://github.com/Makabeez/aftershock): Crashes a system at every step, then crashes its recovery at every step. Runs on virtax microVM forks.
- [maziazi-labs/virtax-restore-drill](https://github.com/maziazi-labs/virtax-restore-drill): Shows that a ready virtax point may not start, on real virtax in CI. First step of a restore drill.
- [r0ebn/counterpoint](https://github.com/r0ebn/counterpoint): Safe counterfactual forks on Virtax. Paired fork estimator with a WhoIs secrets layer.
- [rhedwan/multiverse](https://github.com/rhedwan/multiverse): Live branching, TCP-preserving eBPF socket virtualization, and kernel chaos debugging for multi-VM clusters on Virtax
- [satanrayshe/splitbrain](https://github.com/satanrayshe/splitbrain): Fork a whole running cluster on virtax microVMs and give every copy a different failure. First target: Redis Sentinel.
- [senzybiggy/forklab-virtax](https://github.com/senzybiggy/forklab-virtax): ForkLab — incident rehearsals on Virtax: fork a running machine, break the copies, prove invariants, promote only what passes.
- [Shenhan01-sys/uchron](https://github.com/Shenhan01-sys/uchron): Patch today, effective before the break-in
- [softalpha0/Forklore](https://github.com/softalpha0/Forklore): One true log history for virtax machines, even when they are copied. Status: everything below works on real copied, rolled-back and killed ...
- [swiftbotlabs/blackout](https://github.com/swiftbotlabs/blackout): Freeze a running database cluster at one instant, then cut the power to every combination of its servers
- [tejas0111/virtax-python](https://github.com/tejas0111/virtax-python): Independent checkpoints restored web, db and cache at 5 / 25 / 45. The restarted stack rejected order 6. Fleet Cut restored all three at 4,663 and ...
- [Thirumurugan-12/stack-point](https://github.com/Thirumurugan-12/stack-point): One command takes a consistent point of a whole stack (app, Postgres, Redis on three machines) and forks it into an isolated copy in seconds.
- [vayungodara/mutfork](https://github.com/vayungodara/mutfork): Mutation testing on live Virtax VM forks — sub-200ms parallel forks from pre-seeded stateful VMs
- [zalana28/shortest-failure](https://github.com/zalana28/shortest-failure): One ticket, two charges. Find the shortest failing checkout across 64 scenarios with Virtax Points on Boxd.

## Surviving a dead server or process, backup

- [LSUDOKO/nine-lives](https://github.com/LSUDOKO/nine-lives): A running virtax machine that survives kill -9 of its own monitor
- [Milliebanned/lifeboat](https://github.com/Milliebanned/lifeboat): Off-site backup for virtax: lose the whole server, get every machine back on a new one, still running
- [mryavascann/aftersync](https://github.com/mryavascann/aftersync): Holds back what a virtax machine sends until the pool has what it wrote, so no acknowledged write dies with the server
- [nightloom-dev/virtex-agent](https://github.com/nightloom-dev/virtex-agent): Lazarus: virtax Holiday Hackathon
- [OoJae/virtax](https://github.com/OoJae/virtax): Outlive: a machine goes on elsewhere with its synced writes, memory and connections (fork of virtax)
- [rainman456/aegis-vx](https://github.com/rainman456/aegis-vx): Aegis-VX: self-healing checkpoint failover and eBPF flight recorder for virtax microVMs
- [StephenSook/as-you-were](https://github.com/StephenSook/as-you-were): When a virtax server's Linux crashes, the machines on it carry on where they were: same memory, same open connections.
- [VladimirRadev/understudy](https://github.com/VladimirRadev/understudy): A virtax machine that outlives its server. Cut the power of the server: the machine carries on from another one, with the same memory, the same ...

## Rewind in place, faster wake, memory

- [0Smallcat0/virtax-rewind](https://github.com/0Smallcat0/virtax-rewind): A running Linux guest goes back to one point of its past, in the machine it runs in: the same VMM process, KVM machine, vCPU thread and devices. ...
- [akhilgurrala1-hub/virtax-fold](https://github.com/akhilgurrala1-hub/virtax-fold): Fold: running Virtax machines that hold the same memory share one copy of it again
- [Alvinagustus/awayctl](https://github.com/Alvinagustus/awayctl): Live /dev/virtax-control ABI v2 control plane for Virtax put_away: zero-drain keep tuning, deduplicated CoW attribution, drain auditing, and PSI ...
- [BashaarJavaid/rewind](https://github.com/BashaarJavaid/rewind): Rewind puts a running Virtax machine back to an instant it was marked at, in place: the same VMM process and the same KVM virtual machine go on, ...
- [Dad872/virtax-merge-feasibility](https://github.com/Dad872/virtax-merge-feasibility): Two branches start different services. One new machine gets both services, their live state and the compatible project edits. The source machines ...
- [edycutjong/earlyriser](https://github.com/edycutjong/earlyriser): 🌅 Lets a sleeping virtax machine answer before its memory has arrived: 17 patches to virtax's host module, storage server and worker
- [fexx301/tributary](https://github.com/fexx301/tributary): Fork a running program across every server. Get one program back.
- [iamrobertmoore/virtax-rewind](https://github.com/iamrobertmoore/virtax-rewind): Rewind for virtax: put a running microVM back to its latest point in place, in milliseconds. Built on virtax v0.1.25.
- [kartikangiras/virtax-two-servers](https://github.com/kartikangiras/virtax-two-servers): One machine using the memory of two servers (fork of virtax)
- [nwabu001/headroom](https://github.com/nwabu001/headroom): Live vertical autoscaling for virtax: running machines get memory and processors when they need them, and give them back
- [rmonsur/straddle](https://github.com/rmonsur/straddle): Two things virtax could not do with a running machine and two servers: 1. Move a machine that is too busy to move. virtax calls the move off when ...
- [VuBui6667/cleave](https://github.com/VuBui6667/cleave): Hand an open connection, and the work behind it, from a running machine to its copy
- [zalana28/mitosis](https://github.com/zalana28/mitosis): MITOSIS — git and speculative futures for running machines. Virtax Holiday Hackathon entry: 21 versions, 64 tests, 4,671 verifier assertions, RFC ...

## Placement and scheduling

- [koredeve/vx-pack](https://github.com/koredeve/vx-pack): CoW-Memory Affinity Placement, Selective Point Pinning & Live Defragmenter for Virtax
- [yablokolabs/majorframe](https://github.com/yablokolabs/majorframe): A processor scheduler for virtax: fair shares for tenants, and guarantees for machines that need them

## AI agents and sandboxes

- [80058-JASON/runner-kvm-probe](https://github.com/80058-JASON/runner-kvm-probe): Boot one template machine, warm it up (deps, repo, model), capture a point, then fork N machines from that point. Each fork continues from the ...
- [agungvg/forkrace-virtax](https://github.com/agungvg/forkrace-virtax): ForkRace: fork a running Virtax machine, race N agent strategies, keep the winner. + vx doctor preflight.
- [akanjiolayinka/Nodus](https://github.com/akanjiolayinka/Nodus): A distributed execution engine built on Virtax. NODUS runs isolated workloads in microVMs, manages execution across available compute resources, ...
- [boothlord/forkline](https://github.com/boothlord/forkline): Branching runtime for AI agents on Virtax: fork a live machine, try strategies in parallel, promote the winner
- [CryptoZephyr/viltrum](https://github.com/CryptoZephyr/viltrum): Put your agent on an allowance: a hard token cap for coding agents, enforced at the only network route out, with a bill that outlives the machine.
- [Cubiczan/cubiczan-virtax-sandbox](https://github.com/Cubiczan/cubiczan-virtax-sandbox): Governed AI-agent sandbox orchestrator built on Virtax (Virtax Holiday Hackathon)
- [dhruvawani17/vitax](https://github.com/dhruvawani17/vitax): Build. Execute. Secure. Recover. NexusForge is an autonomous execution infrastructure platform for disposable microVM workloads, built on the ...
- [Ghost-Quantum/checkpoint-agent](https://github.com/Ghost-Quantum/checkpoint-agent): Safe execution for AI agents on virtax points: checkpoint, verify, rollback, fork-and-race. Virtax holiday hackathon entry by GHOST CORP QUANTUM.
- [gyubinh001/branchbox](https://github.com/gyubinh001/branchbox): Branchable, transactional sandboxes for AI agents on Virtax — hackathon entry
- [herdin72/vxpool](https://github.com/herdin72/vxpool): Virtax starts machines from a template fast. But for AI agents and CI jobs that arrive in bursts, even a fast boot is latency the caller feels, ...
- [jin0502/virtax-canonical-boundary](https://github.com/jin0502/virtax-canonical-boundary): A genuine virtax microVM integration built on the audited canonical boundary (`boundary.py`, verbatim from the Gemini-ready redesign-A structural ...
- [justrach/hackerman](https://github.com/justrach/hackerman): Several coding agents tackle the same bug at once. Each one works in its own Virtax fork of the running project, with the same memory, database ...
- [khsbory/rewind-virtax](https://github.com/khsbory/rewind-virtax): Rewind: capture a running workload on Virtax, try competing repairs from the same memory point, and keep the one that passes.
- [Lambersonistaken/snapreacher](https://github.com/Lambersonistaken/snapreacher): Restart an AI agent from any step: time-travel debugging on Virtax
- [MatrixTechTeam/Rehearsal](https://github.com/MatrixTechTeam/Rehearsal): Rehearsal tests an AI agent's risky actions on a forked virtax microVM and shows what would change, so a human can approve before anything real is ...
- [Modemola/Virtax](https://github.com/Modemola/Virtax): An undo button you press before the command runs. Already runs it in a copy of your live virtax machine first, and shows you what it did there. ...
- [nikolas-sapa/virtax-hackathon](https://github.com/nikolas-sapa/virtax-hackathon): Undo for AI agents: when a guess was wrong, every running virtax machine that could have heard of it goes back, memory included. The others keep ...
- [SCDO-MEL/virtax-pool](https://github.com/SCDO-MEL/virtax-pool): A warm pool of virtax microVMs: forked from one point, handed out in ~0.3 s, replaced clean
- [stellarlumens29/branchbox](https://github.com/stellarlumens29/branchbox): Forkable AI sandboxes on virtax points: Python SDK, egress containment, transactional attestation, Postgres branches, eBPF egress compiler
- [Timioni001/NIVRA](https://github.com/Timioni001/NIVRA): FORKABLE EXECUTION INFRASTRUCTURE
- [tinotendamaisiri/parly](https://github.com/tinotendamaisiri/parly): A search that forks a live machine for every action, and merges the branches that reach the same state.
- [usmanbalouch2762/cockroach-virtax-sandbox](https://github.com/usmanbalouch2762/cockroach-virtax-sandbox): Cockroach MiniBot — lightweight WhatsApp bot
- [victorjayeoba/unrun](https://github.com/victorjayeoba/unrun): Undo for Jupyter notebooks, on virtax snapshots
- [windgksh/AutomataWorkersPublic](https://github.com/windgksh/AutomataWorkersPublic): An execution platform for AI agents on Virtax. We start each test batch in a fresh VM, recover a lost batch on another host and let a teammate ...
- [zfamsz/forkbox](https://github.com/zfamsz/forkbox): Disposable dev sandboxes on Virtax: fork, hibernate, wake, roll back
- [zuhalsicim/virtax-pointtree](https://github.com/zuhalsicim/virtax-pointtree): Speculative Memory-CoW Parallel Agent Sandbox & Sub-Second O(log N) Live-Memory Regression Bisector built on Virtax 0.1.21

## Kubernetes, containers, Lambda, scale to zero

- [Alafedoyinsola/virtax-csi](https://github.com/Alafedoyinsola/virtax-csi): Kubernetes volumes on virtax disks: a CSI driver (work in progress)
- [AryanMashalkar/vx-karpenter](https://github.com/AryanMashalkar/vx-karpenter): Kubernetes nodes restored from virtax points
- [bejenaru1/warmfork](https://github.com/bejenaru1/warmfork): Kubernetes nodes that are forked, not booted, on virtax. Virtax holiday hackathon 2026.
- [cs23b1055-eng/vscale](https://github.com/cs23b1055-eng/vscale): Scale-to-zero and burst scale-out for Virtax microVMs: a small Rust (`tokio`) reverse proxy that keeps a service hibernated while nobody calls it, ...
- [Emmo00/vessi](https://github.com/Emmo00/vessi): Kubernetes pods built on virtax
- [foggysteam/virtax-entry](https://github.com/foggysteam/virtax-entry): transplant: moves a running Docker container into a virtax microVM without stopping it, with its memory and open connections. Then fork it, put it ...
- [GGGODLIN/holdfast](https://github.com/GGGODLIN/holdfast): Idle virtax machines go to sleep. Their TCP connections do not notice.
- [janitestkr-collab/sluice](https://github.com/janitestkr-collab/sluice): Zero-drop L7/HTTP2/gRPC/WebSocket ingress, warm-Point CoW autoscaler & eBPF proof suite for stock Virtax v0.1.20 (Apache-2.0)
- [lucab85/labfork](https://github.com/lucab85/labfork): Fork and reset multi-node Kubernetes labs on Virtax points
- [lutimize/vxdock](https://github.com/lutimize/vxdock): The Docker Engine API on virtax: every container is a microVM, and docker commit keeps its memory
- [Manuel-dev01/vxlet](https://github.com/Manuel-dev01/vxlet): Kubernetes where every pod is a virtax machine, and scaling out is a fork
- [Sauer-gao/mayfly](https://github.com/Sauer-gao/mayfly): A Lambda-compatible endpoint on virtax in which every request gets a machine of its own

## Security, identity, randomness of forks

- [agadape/virtax-hackathon](https://github.com/agadape/virtax-hackathon): Gives copies of a running virtax machine their own random state
- [amdonatusprince/retcon](https://github.com/amdonatusprince/retcon): Snapshots remember leaked keys. Retcon makes them forget.
- [bO-05/virtax-keygate](https://github.com/bO-05/virtax-keygate): Secrets gateway host service for virtax: dummy tokens bound to machine identity, fork-safe credential renewal
- [breakneo/vxsandbox](https://github.com/breakneo/vxsandbox): Five-layer Linux VMM process jailer for virtax (boxd-sh/virtax) — Apache-2.0
- [caelum0x/underglass](https://github.com/caelum0x/underglass): Reads running virtax machines from outside
- [Gokuljawahar/twin-check](https://github.com/Gokuljawahar/twin-check): Finds values that repeat across clones of a virtax point, and the memory behind them
- [Imperiabughunter/phantom](https://github.com/Imperiabughunter/phantom): ADAPTIVE CYBER DECEPTION & THREAT INTELLIGENCE PLATFORM
- [mevlanayalcin/vx-branch](https://github.com/mevlanayalcin/vx-branch): Fork-safe machine-bound capability broker, single-publication release fencing, and Point shard recovery for Virtax
- [mohammad-modares/virtax-miniapp-scan](https://github.com/mohammad-modares/virtax-miniapp-scan): Isolated Telegram Mini App trust scan in a disposable virtax microVM
- [Oluwatimothy/hotfix](https://github.com/Oluwatimothy/hotfix): Fixes the Linux kernel of every machine in a virtax cluster while they run. No restarts, no dropped connections.
- [Paulos-ui/selfsame](https://github.com/Paulos-ui/selfsame): Finds the random values a cloned virtual machine repeats from its source. Built on virtax.
- [PeytonLi/virtax](https://github.com/PeytonLi/virtax): Keyring: scoped API keys and projects (fork of virtax)
- [Robotmac01/twin](https://github.com/Robotmac01/twin): Twin tells you whether an app leaks your API key, by running it in copies of one virtax machine that differ only in the key. As a step in a GitHub ...
- [shiran-yu/virtax-sentry](https://github.com/shiran-yu/virtax-sentry): Egress by name and one byte budget for a virtax machine and all its forks, enforced in eBPF
- [silizabusiness/vise](https://github.com/silizabusiness/vise): VISE — Zero-patch VMM jailer (seccomp-bpf + Landlock), fork-safe SPIFFE identity and capability RBAC for unmodified stock Virtax
- [whp-wessel/shade](https://github.com/whp-wessel/shade): Zero-Inspection Abuse Classifier & Sub-Second Live-Memory Shadow-Fork Quarantine for Virtax MicroVMs

## Metering and observability

- [Ankith-m1006/tally](https://github.com/Ankith-m1006/tally): Per-machine metering and scale-to-zero for virtax: eBPF network meter, CPU meter, lifecycle ledger, invoice
- [AshunFeiyu/virtax-pulse](https://github.com/AshunFeiyu/virtax-pulse): Zero-intrusion CO-RE BTF eBPF metering, CoW Point lineage attribution, and Machine/Hibernate + Host --wakes circuit-breaker for Virtax 0.1.19
- [Dewforest/virtax-fieldkit](https://github.com/Dewforest/virtax-fieldkit): Read-only Virtax allocation metering with verifiable event history and explicit gaps.
- [kittenlabsxrm-web/virtax-pulse](https://github.com/kittenlabsxrm-web/virtax-pulse): Host IMDSv2 service, Guest lifecycle-hook agent, Prometheus exporter, metering ledger, and fork orchestrator for Virtax
- [mdsraihaniqbal1999/virtax-hostmeter](https://github.com/mdsraihaniqbal1999/virtax-hostmeter): Host-side, per-machine usage metering for virtax. It runs only on the host. Nothing is installed inside the machine, so the machine being billed ...
- [SCDO-MEL/virtax-meter](https://github.com/SCDO-MEL/virtax-meter): Per-microVM eBPF metering, lineage-accurate billing, and zero-decryption egress audit for Virtax

## SDKs and Terraform

- [backburner036-prog/virtax-go](https://github.com/backburner036-prog/virtax-go): Go SDK for virtax — fast microVMs under one API (virtax Holiday Hackathon entry)
- [efimov-agent/virtax-dotnet](https://github.com/efimov-agent/virtax-dotnet): .NET client for the Virtax control API (gRPC): machines, exec, logs, files, points, fork, hibernate
- [munirlv1/terraform-provider-virtax](https://github.com/munirlv1/terraform-provider-virtax): Terraform provider for virtax resources: machines, networks, disks, points, hosts, public ports, secrets, SSH keys
- [rafaelqas/virtax-declarative](https://github.com/rafaelqas/virtax-declarative): OpenTofu and Terraform provider for Virtax machines, Points and live forks
- [revan997/virtax-python-sdk](https://github.com/revan997/virtax-python-sdk): Python SDK for Virtax microVM platform — virtax holiday hackathon entry

## Networking and shared storage

- [hibi89/virtax-holiday-hackathon-2026-2027](https://github.com/hibi89/virtax-holiday-hackathon-2026-2027): LOWTIDE / Review preview network leases by ID, block stale cleanup plans and verify the surviving networks on virtax.
- [Sacura1/samewire](https://github.com/Sacura1/samewire): Samewire makes virtax private networks behave like one wire, and keeps a machine's connections open when that machine dies. A virtax network ...
- [toufiqfarhan0/virtax-h](https://github.com/toufiqfarhan0/virtax-h): Every Virtax microVM gets a real IPv6 address — with no L2 bridge, Geneve-safe MTU `1450`, inline Neighbor Discovery (RFC 4861), SLAAC Router ...
- [ZonaHu/forkmount](https://github.com/ZonaHu/forkmount): A shared folder for virtax machines that forks when a machine is forked

## GPU

- [iulio/vxgpu](https://github.com/iulio/vxgpu): Zero-copy CoW GPU virtualization, static PTX taint weight deduplication & 0 B Zstd hibernation for air-gapped Virtax microVMs
- [wezn/virtax-gpu](https://github.com/wezn/virtax-gpu): Virtax GPU virtualization and forkable GPU state on ARM64

## CI, previews, other

- [0x65dead/forkyard](https://github.com/0x65dead/forkyard): Fork a running app with its database copied. Preview environments on virtax.
- [anderson20262/lid](https://github.com/anderson20262/lid): A whole Virtax cluster on a Mac. Shut it down, start it again, and every program in every machine goes on from the line it was at.
- [aniketgrimdall-cell/arcboot](https://github.com/aniketgrimdall-cell/arcboot): Run a single-node Virtax lab on Windows Hyper-V and verify process continuity and disk isolation across a live microVM fork.
- [Bsh54/savepoint](https://github.com/Bsh54/savepoint): Game servers on virtax that can be moved, forked and put to sleep without kicking a player.
- [ChetanThapliyal/dirty-pages](https://github.com/ChetanThapliyal/dirty-pages): Self-hosted GitHub Actions runner on virtax: set up a CI job once, then fork the running VM to share its tests
- [ibnweb3/pickup](https://github.com/ibnweb3/pickup): Retake one scene of a software demo from a saved point of the whole running app. Built on virtax.
- [iftikar0016/ferry](https://github.com/iftikar0016/ferry): A running virtax machine becomes a link
- [kabirrajsingh/kiln](https://github.com/kabirrajsingh/kiln): Fork-tree build & test engine for Virtax microVMs: build once, fork live RAM across N shards, zero-secret host-service proxy, frozen failure Points
- [Pavilion-devs/touchdown](https://github.com/Pavilion-devs/touchdown): Moves a live Linux server into Virtax while it keeps working
- [shellhaki/classfork](https://github.com/shellhaki/classfork): One server, a whole classroom of real computers
- [Sohamkhrt/parallax](https://github.com/Sohamkhrt/parallax): A livestream where any viewer can grab the controller. Built on virtax.
- [TheWeirdDee/midstep](https://github.com/TheWeirdDee/midstep): Open the machine of a failed GitHub Actions job as it was when the step failed, memory included, and run that step again. Built on virtax microVMs.
