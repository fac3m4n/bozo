# Virtax, boxd and their competitors

Checked 29 December 2026. Vendor claims are the vendors' own. We benchmarked nothing.

## The company

boxd (Azin Tech Operating Company B.V., Dutch law, Amsterdam courts) sells persistent microVM machines for AI agents and dev teams. Virtax is the platform under it, with a public repo since 24 November 2026, now at 0.1.25 with releases almost daily. boxd is the hosted product, Virtax is the layer you run on your own servers.

**What Virtax is strong at:** points (memory, disks and devices of a running machine at one instant), start from a point in 0.09 s, hibernate 0.16 s, wake 0.09 s, live move with a 31 ms median pause, disks apart from servers, eBPF networks, one API. Figures are [theirs](https://docs.virtax.dev/internals/performance), on two 64-thread EPYC servers.

**Where it is weak today** (from the docs, source and issues):

| Gap | Evidence |
|---|---|
| A dead server's machines wait for that server | ["can't be started on another worker"](https://docs.virtax.dev/setup/worker-failure) |
| A drain moves two machines at a time, has no deadline, and waits when no worker has room | [Drain docs](https://docs.virtax.dev/setup/workers) |
| Nothing rebalances: "machines already running stay where they are" | Same page |
| x86 processor features are checked at restore, not at placement | `worker/vmm/src/vm/arch/x86_64/state.rs`, `cluster/src/apply/place.rs` |
| A cluster of several workers needs an NVMe/TCP target or a bucket | [One-server docs](https://docs.virtax.dev/setup/install/one-server) |
| No scoped keys or roles, no GPU, no IPv6 for machines, no jail around the VMM | [Roadmap](https://virtax.dev/roadmap/) |
| No way to export a disk | [#2391](https://github.com/boxd-sh/virtax/issues/2391) |

## Competitors and what to borrow

### Virtualization platforms

| Competitor | Strong points | Worth bringing to Virtax |
|---|---|---|
| VMware vSphere | [DRS](https://techdocs.broadcom.com/us/en/vmware-cis/vsphere/vsphere/8-0/vsphere-resource-management/creating-a-drs-cluster/edit-cluster-settings.html) balances load by moving VMs, [DPM](https://techdocs.broadcom.com/us/en/vmware-cis/vsphere/vsphere/8-0/vsphere-resource-management/using-drs-clusters-to-manage-resources/managing-power-resources.html) empties and powers off idle hosts | Automatic balancing, host power and capacity management |
| Proxmox VE | [Dynamic load balancer](https://www.proxmox.com/en/about/company-details/press-releases/proxmox-virtual-environment-9-2) since 9.2 (May 2026) with affinity rules and custom CPU models; [Datacenter Manager](https://www.proxmox.com/en/about/company-details/press-releases/proxmox-datacenter-manager-1-2) for many clusters, delegated access | Affinity rules, a common CPU model, multi-cluster view |
| KubeVirt / OpenShift Virtualization | [Load-aware descheduler](https://developers.redhat.com/blog/2025/06/03/dynamic-vm-cpu-workload-rebalancing-load-aware-descheduler) that uses CPU use and pressure (PSI) | Moving on pressure, not only on use |
| Incus, CloudStack, OpenStack, XCP-ng, Harvester | Mature, open source, broad hardware and storage support | Storage choice, importers |

Demand is real: [Tesco is moving 40,000 server workloads off VMware](https://arstechnica.com/information-technology/2026/06/tesco-moving-40000-server-workloads-off-vmware-amid-broadcoms-abusive-conduct/) (409 points on Hacker News).

### Agent sandboxes and microVMs

| Competitor | Strong points | Worth bringing to Virtax |
|---|---|---|
| [E2B Runtime](https://github.com/e2b-dev/runtime) | The closest rival: Apache-2.0, self-hosted, Firecracker with memory snapshots, forks of up to 100 a request, domain egress rules, workload identity, one-machine install with Docker Compose, Terraform for three clouds | Recording which pages a boot touches, domain egress, workload identity, cloud installers |
| [agent-sandbox](https://github.com/kubernetes-sigs/agent-sandbox) | A Kubernetes standard with templates, claims and warm pools | A claim and warm-pool API |
| [Daytona, Modal, Fly Sprites](https://www.fly.io/learn/sprites-vs-e2b-vs-modal-vs-daytona/) | GPUs (Daytona, Modal), billing that stops when idle (Sprites), polished SDKs | GPUs, billing on actual use |
| [microsandbox](https://github.com/superradcompany/microsandbox) | Local, embeddable, runs on macOS and Windows too | A laptop version |
| Firecracker, Cloud Hypervisor | Trusted, widely used VMMs. Cloud Hypervisor runs Windows guests | Windows guests, a jail |

**Virtax's real edge** over the sandbox group is live migration and storage apart from servers. Over the platform group it is fast memory forks. An entry that needs *both* shows what only Virtax does.
