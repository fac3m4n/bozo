# Who else does this

Checked 29 December 2026 from public pages. We ran none of them.

| Who | What it does | Where it stops |
|---|---|---|
| [Exostellar](https://aws.amazon.com/blogs/industries/reduce-semiconductor-design-costs-using-amazon-ec2-spot-and-exostellar-infrastructure-optimizer/) (commercial) | The closest. Runs jobs in nested VMs on EC2 and moves them live off spot servers | Depends on predicting the interruption early. The job fails if that comes too late or no new server is free |
| [Architect](https://architect.io/) by Loophole Labs (early access) | Checkpoints and moves pods off spot nodes, connections kept | Kubernetes on EKS only. Its open VM engine, [Drafter](https://github.com/loopholelabs/drafter), is archived |
| [MemVerge SpotSurfer](https://docs.memverge.com/MMCloud/latest/User%20Guide/Exploring%20MMCloud%20Features/SpotSurfer/) (commercial) | Snapshots a job at the notice and resumes it on a new server | One batch job a server. Over about 64 GB it needs periodic snapshots |
| [Cast AI](https://docs.cast.ai/docs/clm-requirements-and-limitations) (commercial) | Moves Kubernetes containers live | Says it cannot guarantee finishing before a spot server goes |
| [kubevirt-drain-deadline-controller](https://github.com/lyarwood/kubevirt-drain-deadline-controller) (experiment) | Drains KubeVirt VMs with a deadline | Deletes the VMs that did not make it |
| [paguro](https://github.com/DPicillo/paguro) (open source) | Moves pods at a spot warning, three at a time | Kubernetes pods only |
| [SpotCheck](https://doi.org/10.1145/2741948.2741953) (paper, 2015) | Bounded-time migration of nested VMs | Research on Xen |

## What is ours

Not the idea of leaving a spot server. What we found nobody offering together:

1. **A whole server of machines against one deadline**, with the order and pace chosen from measurements.
2. **A safety net that needs no free server.** What cannot move in time is hibernated into shared storage and wakes later. Exostellar's and Cast AI's pages name exactly this as the case they cannot promise.
3. **For Virtax**, which has neither a deadline nor a notice today. Self-hosted, no Kubernetes, nothing installed in the machines.
4. **Proof anyone can run**: the server is really cut off, and the survivors are counted.

"First for Virtax" means among the public entries we found.
