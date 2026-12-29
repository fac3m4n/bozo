---
name: virtax
description: Use when creating, running, forking, capturing, rolling back,
  moving or removing virtual machines (VMs) on a self-hosted Virtax cluster;
  when exposing machines through public ports, hosts, or SSH gateways; when
  managing disks, points (snapshots with memory), networks, secrets, or API
  keys; when scripting the vx CLI or calling the Virtax TypeScript, Rust, Python
  SDKs or the gRPC control API; or when installing or configuring a cluster with
  virtax-install and cluster.toml.
metadata:
  mintlify-proj: virtax
  version: "1.0"
---

## Product summary

Virtax runs virtual machines on servers you own. A **machine** is built from a boot **disk**, a size, and devices (block disks and net devices on **networks**). A **point** is a snapshot with memory, used to fork, template and roll back machines. Machines are reached through **public ports** (port forwards), **hosts** (domains with TLS), or **SSH gateways**. You control everything through one API, reachable via the `vx` CLI, the TypeScript SDK (`virtax` on npm), the Rust SDK (`virtax` on crates.io), the Python SDK (`virtax` on PyPI), the console, or raw gRPC. Primary docs: https://docs.virtax.dev. Full page index: https://docs.virtax.dev/llms.txt.

Cluster install is driven by `virtax-install` and a `cluster.toml` file, with secrets kept in `.virtax-state/`. Do not edit node configs by hand.

## When to use

- The user asks to create, start, stop, fork, capture, move, hibernate, or remove a machine.
- The user wants a snapshot, clone, template, or rollback of a running VM.
- The user wants to expose a machine on a public port, a domain name with TLS, or SSH.
- The user is scripting `vx` or writing code against the SDKs or control API.
- The user is editing `cluster.toml` or installing or upgrading a cluster.

## Quick reference

| Task | Command |
|---|---|
| Sign in / check identity | `vx login --api https://api.example.com`, `vx whoami` |
| Use an API key | `export VIRTAX_API=...` and `export VIRTAX_API_KEY=...` |
| Make a network | `vx network create --name web --json` |
| Make a boot disk | `vx disk from-image IMAGE --name x --json`, then `vx disk wait ID` |
| Create and start a machine | `vx machine create DISK --net "eth0=$NET" --wait -- CMD ARGS` |
| Run a command inside | `vx machine exec ID -- CMD` (oci machines only) |
| Write a file inside | `vx machine fs write ID /path --input FILE` |
| Capture a point | `vx machine capture ID --name x`, then `vx point wait ID` |
| Copy a disk (instant) | `vx disk copy DISK --name x` |
| Start from a point | `vx machine create COPY --point POINT --net ...` |
| Expose a port | `vx port allocate RANGE tcp --to "${M}:eth0:8080"` |
| Route traffic | `vx port route PORT --to "${M2}:eth0:8080"` or `vx host route HOST --to ...` |
| Stop, then remove | `vx machine stop ID --wait`, then `vx machine remove ID --disks boot` |
| Find the public range | `vx range list`, pick the one with `use == ports` |

- Ids have prefixes: `mch_`, `dsk_`, `pnt_`, `net_`, `prt_`, `hst_`, `gtw_`, `key_`, `crt_`.
- Add `--json` for scripts. Status lines go to stderr.
- The full command reference is `vx <command> --help`, and the API definitions are in `control/api/proto/`.

## Decision guidance

| Situation | Use |
|---|---|
| Container image run as a VM (default) | `--kind oci` |
| Full OS booted via UEFI from a system image | `--kind efi` (no exec, fs, or init inside) |
| Copy a running machine, memory included | Capture a point, copy disks, create from point (fork) |
| Start many identical machines | Prepare one machine, capture, then fork from the point (template) |
| Go back to a known state | Point captured before the change, new machine, route, remove old (rollback) |
| Pause briefly, keep RAM on the worker | `pause` / `resume` |
| Free the worker, keep state on the pool | `hibernate` / `wake` |
| Move without downtime | `move` (live migration). `back` undoes it |
| Plain TCP to a port | `port allocate` |
| Domain name with TLS | `host create` |
| SSH without sshd in the machine | `gateway create` (oci) |
| Data that must survive a machine | Separate data disk, plugged as a block |
| Sharing data with a second machine | Copy the disk. A disk can only be a block of one machine |

## Workflow

1. **Orient.** Run `vx whoami` and `vx node list`. Confirm the API is set, and that the cluster has a range with `use == ports` if you need public access.
2. **Check existing state.** Run `vx machine list`, `vx disk list --unused`, and `vx network list` to avoid duplicates. Reuse ids where it makes sense.
3. **Build in dependency order.** Network, then disk (wait for it), then machine (wait for `running`), then expose it (port or host).
4. **Capture ids in variables** with `jq -r .id` and quote them as `"$M"`.
5. **Verify** with `vx machine get`, `vx machine exec ID -- hostname`, and `curl` against the port address.
6. **Tear down in reverse.** Release the port, stop the machine with `--wait`, remove the machine, then remove the network and disks you no longer need.

## Common gotchas

- **Use braces in zsh.** Write `"${M}:eth0:8080"`. `"$M:eth0:8080"` breaks in zsh.
- **Wait before depending on a resource.** A `from-image` disk is `making` until `vx disk wait`. A `create` returns before the machine runs unless you pass `--wait`. Copies of a point need the point to be ready.
- **Removal needs the right state.** A machine must be `stopped` or `hibernated` to be removed. A resource in use cannot be removed, and the error names the blocker.
- **Disks outlive machines.** `machine remove` keeps disks unless you pass `--disks boot` or `--disks all`.
- **Exec needs oci and a running machine.** `exec`, `logs`, `tunnel`, and `fs` do not work on efi machines.
- **Non-terminal exec drops stdin.** Use `--input` in scripts, for example `vx machine exec "$M" --input -- sh < script.sh`.
- **Forks inherit state.** Captured memory, host keys, and machine-id are copied. Regenerate per-machine identity after forking.
- **Egress before 0.1.22.** Forks and replacements without `--egress` allowed everything out. Set `--egress eth0=none` or the source's rules explicitly.
- **Exit codes matter.** 3 means not found, 4 means wrong state, 5 means no capacity, 6 means not permitted, 7 means retry later. On 7 that says the change may have happened, so look before you repeat a change.
- **Never print secrets.** API key secrets are shown once. Secret values never come back out of the API.
- **Cluster config secrets.** `cluster.toml`, `control.toml`, `worker.toml`, `ingress.toml`, `storage.toml`, and `.virtax-state/` must stay readable only by root or the owner.
- **Single-server limits.** One worker means no move and no second copy of the pool. Stop or hibernate machines before `up` changes the worker or before a server reboot.

## Verification checklist

- `vx machine get ID` shows `Phase: running` (or the phase you intended), and the devices are correct.
- `vx machine exec ID -- hostname` returns the expected name.
- `vx port get PORT` shows the intended `To:` target. Test it with `curl` if traffic matters.
- `vx point get POINT` shows `Ready: yes` before it is used.
- No orphaned disks, points, or ports remain: check `vx disk list --unused` and `vx port list --machine ID`.
- Secrets are referenced through `--env-secret`, `--file`, or `--env-from`, not pasted into commands.
- For cluster changes, `./virtax-install up cluster.toml --dry-run` passes before a real `up`.

## Resources

- Full page index for agents: https://docs.virtax.dev/llms.txt
- `vx` CLI reference: https://docs.virtax.dev/reference/vx
- Quickstart, end to end with CLI, TypeScript, Rust, and Python: https://docs.virtax.dev/quickstart
- Machines and their phases: https://docs.virtax.dev/concepts/machines
- Forking a running machine: https://docs.virtax.dev/build/fork

---

> For additional documentation and navigation, see: https://docs.virtax.dev/llms.txt