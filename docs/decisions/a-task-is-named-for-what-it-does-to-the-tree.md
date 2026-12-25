# A task is named for what it does to the tree

## Context and Problem Statement

`mise tasks ls` sorts every task by name, whatever order `.config/tasks.toml` uses.
The name is therefore the only grouping a reader of that listing sees.
A group that lists its members by hand runs a new lint in CI only when its author also adds it to the list.

| measured on mise 2026.8.6 | |
|---|---|
| the order `mise tasks ls` prints | by name, A to Z |
| what `depends = ["lint:*"]` runs | every task whose name starts with `lint:` |
| `lint:cargo-scripts` in CI, cache warm | 0 to 1 s |
| `lint:cargo-scripts` in CI, cache cold | 15 to 23 s |

## Considered Options

- **The subject first, such as `shell:lint`.** A check that reads the whole repository has no subject, so it needs an invented group.
- **The prefix names a topic, such as `fmt:check`.** A reader cannot tell from the prefix whether a task changes their files.
- **One task for each tool, such as `lint:clippy`.** A tool that reads two subjects splits one subject across two names.
- **A group with a list kept by hand, such as `quality`.** A lint left off the list runs nowhere in CI, so it refuses nothing.

## Decision Outcome

**Reach:** `/.config/tasks.toml` `/prek.toml` `.github/workflows/*.yml`

**Area:** tooling

**A task is named `<verb>:<subject>`.**
The verb answers whether a task touches your files.

| verb | what the task does to the tree |
|---|---|
| `fmt` | rewrites files |
| `lint` | reads files and refuses, and never runs the code it reads |
| `list` | reads files and prints, and never refuses |
| `test` | runs code and refuses on a failure |

**A subject keeps one word under every verb.**
`rust`, `shell` and `cargo-scripts` each name the same files under `fmt`, `lint` and `test`.
A check that reads the whole repository takes the name of its rule, such as `lint:links`.

**A bare verb runs every task under it.**
`fmt`, `lint` and `test` each depend on their prefix with a wildcard, and `check` runs `lint` and `test`.
A new `lint:` task runs in CI on the day it is written.
`build` is bare because it is the only task of its verb.

`list` has two tasks.
`list:records` and `list:needs` keep their subjects, because `records` and `needs` name the same files under `lint`.
No bare `list` runs them, because each prints for one step.
`list:records` prints for the post pass, and `list:needs` for a new need or the start of a design.
So `check` runs neither.

**`.config/tasks.toml` lists its tasks A to Z.**
That is the order `mise tasks ls` prints.

**A hidden task stays outside the scheme.**
`sign-off` and `apply-fork` never appear in `mise tasks ls`.

**Downside:**

- **A task that runs three tools stops at the first failure.** A clippy refusal in `lint:rust` hides a broken documentation link until clippy passes.
- **Every lint joins `Quality`, which every merge waits for.** A `lint:` task that takes minutes slows `Quality` on every pull request from the day it is written.
- **A guard that runs code cannot be a lint.** `cargo test --doc` refuses a crate with no `rlib`, so the job `rust` of `ci.yml` holds that guard and `Quality` does not.
- **No command refuses a name off the scheme.** The reviewer reads each new name.

## Confirmation

| what shows it | where |
|---|---|
| each visible task follows the scheme | `mise tasks ls` |
| each group runs every task under its prefix | `mise tasks deps fmt lint test check` |
| a workflow runs the lints by their group or their names | `Quality-macOS` in `daily.yml` runs `mise run lint`, and `Quality` in `ci.yml` runs the lints that `.github/scripts/lanes.sh` names |

[Which naming scheme sorts the command roster?](https://github.com/kalonji-tools/purba/issues/341) made the measurements above, in [issuecomment-6044797557.md L46, L48](../evidence/a-task-is-named-for-what-it-does-to-the-tree/task-naming-decision/issuecomment-6044797557.md).

## Evidence

- **[task-naming-decision](../evidence/a-task-is-named-for-what-it-does-to-the-tree/task-naming-decision/).** The agent's resolution of [Which naming scheme sorts the command roster?](https://github.com/kalonji-tools/purba/issues/341), as it read on 2026-10-07. It names a command `<verb>:<subject>`, and lists the facts that the agent measured for the decision.
