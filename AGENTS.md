# bozo

Our entry for the [virtax holiday hackathon](https://virtax.dev/hackathon/). bozo gets every running machine off a virtax server before the cloud takes the server back. The plan is `docs/PLAN.md`. Read it and `docs/research/` before proposing or building anything.

## The hackathon

- **Hand-in closes 2 January 2027, 23:59 CET**, at https://virtax.dev/hackathon/submit/. The last hand-in counts, so hand in early and again.
- Needed: a public repo, a README (what it does, how to run it, what is new), a video of 3 minutes or less, a registered team, every member in #virtax-hackathon on Discord.
- Judged on the technology only: what it does with virtax, how hard the problem is, how well it is built. Not the pitch.
- Virtax takes no outside pull requests. We build beside it, or carry a small patch.
- Virtax core is PolyForm Noncommercial, SDKs/CLI/API are Apache-2.0, kernel modules and eBPF are GPL-2.0. Keep copied code under its own licence and say so.
- Report a security flaw in virtax privately (contact@boxd.sh), never in an issue or this repo.

## Workspace

- `. scripts/env.sh` puts the workspace's `boxd` and `vx` on PATH. Never install either globally.
- `.local/` is git-ignored and holds **credentials** (`.local/home`), docs, and sources. Never print, copy or commit what is in `.local/home`.
- `.local/bin/boxd` is a wrapper with its own HOME. Do not run boxd's `install.sh`: it links into `~/.local/bin` and starts a service.
- Look things up in this order: the `virtax-docs` / `boxd-docs` MCP servers, `.local/docs/*.md`, then the source in `.local/src/virtax`. Virtax releases almost daily, so check behaviour against the pinned release, not memory.
- Other teams' READMEs are in `.local/docs/entries/`. Learn from them, copy nothing without its licence and a credit.

## The server

- boxd machine `flat-dune`: 8 vCPU, 32 GiB, Ubuntu 24.04. Use `boxd machine exec flat-dune -- 'cmd'`.
- Its kernel is `6.18.0-boxd1`, which **cannot build virtax's host module** ([#2049](https://github.com/boxd-sh/virtax/issues/2049)). `6.18.0-boxd6` can. Check `uname -r` first.
- It hibernates after 4 hours without network traffic, CPU work or not.
- Ask before anything that costs money or cannot be undone: new machines, resizes, reboots, removals, cloud resources.

## Google Cloud

- Project `bozo-fac3m4n` only, with the workspace's own login: `.local/bin/gcloud`. The user's other projects are not ours to look at.
- `lab/gcp up`, `interrupt`, `down`. Everything ends itself after 4 hours. Budget alert at $10.
- A spot VM without `--preemption-notice-duration=120s` is shut down in the moment of its notice: see `results/google/`.

## Skills

When two skills answer the same question, the one higher in this list wins:

1. `virtax`, `boxd-cli`: how the platforms behave.
2. This file.
3. ECC skills (marked with a `.ecc` file): general engineering practice.

- Turn ECC skills on when needed: `scripts/ecc search WORD`, `scripts/ecc add NAME`, `scripts/ecc remove NAME`.
- Do not add ECC's hooks, its `.cursor/rules`, or its `security-review`, `git-workflow`, `deep-research`, `documentation-lookup` and `benchmark-methodology` skills. `docs/research/ecc.md` says why.
- `boxd-cli` describes the binary at `~/.local/bin/boxd`. Here it is `.local/bin/boxd`.

## Commits

Commitizen style, checked by `.githooks/commit-msg` (in a new clone: `git config core.hooksPath .githooks`).

- `type(scope): subject`, imperative, 100 characters at most, no full stop.
- Types: feat, fix, docs, style, refactor, perf, test, build, ci, chore, revert, bump.
- No `Co-authored-by` line for an AI or an editor, `cursoragent@cursor.com` above all. The hook takes that one out. Check with `git log -1 --format=%B` before a push.
- One logical change a commit, committed as it is finished. The history shows judges what was made during the hackathon.
- Never commit secrets, `cluster.toml` or `.virtax-state/`. Never skip the hook.

## Evidence

- Every number in the README comes from a script in the repo, with the hardware, the virtax version and the number of runs beside it.
- Compare with plain virtax on the same machine. Nested KVM is slow and boxd's CPUs are shared: note `vmstat` steal.
- Write down what fails and what is not tested.
