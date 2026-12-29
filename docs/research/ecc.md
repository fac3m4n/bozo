# How ECC is set up here

[ECC](https://github.com/affaan-m/ecc) 2.2.3 (MIT), pinned at `b5aa19e`. The whole repo is in `.local/src/ecc`. We copy single skills into `.cursor/skills` with `scripts/ecc` and never run its installer.

## On

| Skill | For |
|---|---|
| `search-first` | Look for an existing library before writing one |
| `rust-patterns`, `rust-testing`, `error-handling` | Core code |
| `latency-critical-systems`, `benchmark-optimization-loop` | Measuring and improving p50/p99 |
| `verification-loop` | Checks before a commit |
| `architecture-decision-records` | Short records of design choices, useful for judges |
| `council` | Go/no-go calls |
| `iterative-retrieval` | Giving subagents the right context |
| `conventional-commit-review` | Commit messages |

Useful later: `golang-patterns`, `golang-testing`, `python-testing`, `typescript-patterns`, `terraform-patterns`, `ui-demo`.

## Conflicts, and what we did

| ECC part | Conflict | Decision |
|---|---|---|
| Hooks (`.cursor/hooks.json`) | Run on every shell command, MCP call, file read and prompt; block dev servers and review pushes | Left out |
| Rules (`.cursor/rules/common-*`) | Always on. Require TDD and 80% coverage, and name subagents we do not have | Left out |
| `git-workflow` | Feature-branch and pull-request flow, against our small commits on `main` | Left out |
| `security-review` | Same name as the installed CodeGuard skill, and mostly web and Supabase advice | Left out, use CodeGuard |
| `deep-research`, `documentation-lookup` | Need Firecrawl, Exa or Context7 servers, which are not set up. The second would also compete with the virtax docs server | Left out |
| `benchmark-methodology` | Scores competitors' branding. Would load when we mean performance benchmarks | Left out |
| `tdd-workflow` | Next.js examples and the 80% rule | Left out, `rust-testing` covers it |

No ECC skill contradicts the `virtax` or `boxd-cli` skills. None of the ones we read mentions either product.
