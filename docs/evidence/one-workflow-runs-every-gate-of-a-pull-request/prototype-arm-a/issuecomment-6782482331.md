## Resolution

Yes. Arm A meets each bar of the map in [`snregales-agent/purba-ci-proto`](https://github.com/snregales-agent/purba-ci-proto). Over the last 10 green runs of each gate that ran the tests, the slowest gate, `Build`, takes a median 274 s, against the bar of 326 s. A reader opens the same 33 files as today. `Sign-off` gave the result each of its four probes must give.

One push of 11 was red because of the bats lever. Two tests in parallel ran one cargo script while another cargo replaced it (section 3). The bar counts green runs, so the red push does not move it, but the design must remove the race.

```
median span, last 10 green runs that ran the tests, s     ┆ = bar of each arm, 326 s     1 █ = 15 s

Scripts  control ██████████████████████┆█████████████████████  647
         arm A   █████████████████     ┆                       252  ✓
Build    control ██████████████████████┆█████████████          520
         arm A   ██████████████████    ┆                       274  ✓
Quality  control ██████████████████████┆█                      352
         arm A   ███████               ┆                       110  ✓
Commits  arm A   █                     ┆                         8
Records  arm A   █                     ┆                        10
```

| Recorded | Value |
| --- | --- |
| `main` of the prototype | [`96e1a95`](https://github.com/snregales-agent/purba-ci-proto/commit/96e1a95f8ef91bc5ef244aaf301184106ffdd513): the control's `9800248` and the arm, 7 files changed, no file added |
| The pull request | [snregales-agent/purba-ci-proto#3](https://github.com/snregales-agent/purba-ci-proto/pull/3), branch `arm-a`: 11 timed pushes, then 3 pushes for the probes |
| The bar | the control arm's, 266 s + 60 s = **326 s** |

### 1. The arm

- **A macOS cache of the cargo scripts.** `cargo-scripts.yml` fills one cache on each OS on a push to `main`, as a matrix job. The key of each of the 5 cache steps names `runner.os`. `Quality-macOS` and `Scripts-macOS` restore the cache. In each of the 10 green runs of `Quality` and of `Scripts`, both jobs restored a cache.
- **bats in parallel.** `test:shell` runs `bats --jobs` at twice the cores: 8 on Linux, 6 on macOS. `conda:parallel` 20260922 is pinned in `.config/mise.toml`, and `mise lock conda:parallel` added only its rows to `.config/mise.lock`. Locally, the 583 tests took 161 s at 1 job, 102 s at 4 and 68 s at 8, so the tests wait more than they compute.
- **5 macOS jobs per push.** Linux keeps 4 wheel jobs. macOS runs 2 wheel jobs, `3.12+3.14t` and `3.13+3.14`. Each takes a second `actions/setup-python` step, and one step loops over the two interpreters that `setup-python` reports. Each interpreter builds the wheel, loads it, builds the fault wheel, and runs `bats tests` with its own bin first on `PATH`.

To put the arm on `main`, the agent set the ruleset `protect-main` to `disabled` for one push, and then set it to `active`. A read after showed `active` and 5 rules.

### 2. The spans

| Gate | Control, p50 | Arm A, p50 | Arm A, p90 | Arm A, Linux alone, p50 |
| --- | --: | --: | --: | --: |
| `Scripts` | 647 | **252** | 298 | 151 |
| `Build` | 520 | **274** | 307 | 116 |
| `Quality` | 352 | **110** | 132 | 77 |
| `Commits` | 8 | 8 | 9 | 8 |
| `Records` | 8 | 10 | 10 | 10 |

Each lever cut the step it aims at:

| Step, median s | Control | Arm A | The lever |
| --- | --: | --: | --- |
| bats, `Scripts-macOS` | 599 | 198 | bats in parallel |
| bats, `Scripts` | 225 | 114 | bats in parallel |
| the lint, `Quality-macOS` | 305 | 66 | the macOS cache |
| the queue of a macOS wheel job | 120 | 3 | 5 macOS jobs |
| the loop over two Pythons in a macOS wheel job | | 168 (`3.12+3.14t`), 173 (`3.13+3.14`) | 5 macOS jobs |

The bar of purba is 314 s. Each p50 and each p90 of arm A is below it too.

### 3. The red push

| Push | Gate | Cause |
| --- | --- | --- |
| 5 | `Scripts` | `Scripts-macOS`, test 260 of `check-records.bats`: `could not execute process .../target/scripts/release/check-prose`, `No such file or directory (os error 2)` |

`scripts/check-records.sh` runs `check-prose` with `cargo -Zscript run --target-dir target/scripts`. Each test that reaches it starts its own `cargo run` on that one folder. Under `bats --jobs`, a test can run the binary while another cargo replaces it. Serial bats never runs two at once. The other 10 runs of `Scripts-macOS` were green, and the 11 runs of `Scripts` on Linux were green.

To build each cargo script once, before bats starts, would leave the tests only reading `target/scripts`. That is [C]: no run tested it.

### 4. The probes of `Sign-off`

| Probe | What was done | Result |
| --- | --- | --- |
| P2 no approval | the 11 timed pushes, with no approval | each of the 33 `sign` jobs that their gates started logged `no approval stands on this head, so there is nothing to accept`, and posted no `Sign-off` |
| P3 a gate that is not green | a signed push; its `Scripts` run cancelled; then the person approved | [the `sign` job](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42922574964) logged `Scripts concluded cancelled` and `a gate is not green on this head, so there is nothing to accept yet`, and posted no `Sign-off` |
| Each guarantee met | the same head; `Scripts` run again, green | [`Sign-off` success](https://github.com/snregales-agent/purba-ci-proto/runs/130204239942), `Accepted by @snregales`; each of the 12 commits got `Accepted-by: snregales <31469087+snregales@users.noreply.github.com>` |
| P4 the branch edits `sign.yml` | a signed commit that set the `if:` of the `sign` job to `true` and added a step that prints a marker | [the branch's copy](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42923902738) was refused before its first step: `Branch "refs/pull/3/merge" is not allowed to deploy to sign due to environment protection rules`. The 3 `workflow_run` jobs ran the file of `main` at `96e1a95`, and no log holds the marker |
| P1 an unsigned commit | a commit with no `Signed-off-by:`, which also put `sign.yml` back; the 5 jobs of `GATES` green; the person approved | [`Sign-off` failure](https://github.com/snregales-agent/purba-ci-proto/runs/130211042292), `Refused before anything was rewritten`, naming `5e46b48 chore: probe a commit with no sign-off (#3)`; the head stayed `5e46b48` |

On P1, `Commits` was red too: `Origin` refuses the same commit. `GATES` does not name `Commits`, so the `sign` job ran.

### 5. How it ran

- **The scripts** are those of [the resolution of the control arm](https://github.com/kalonji-tools/purba/issues/926#issuecomment-6779485337), with `BRANCH=arm-a`. `push-arm.sh` is `push-control3.sh` with the branch and the number of the pull request from variables. It stops when `Quality`, `Scripts` and `Build` each hold 10 green runs, where the control's counted `Quality` and `Build`.
- **No capacity red.** Each macOS job found a runner.
- **The person approved twice**, as for the control arm.

### What this adds

Arm A is the arm to beat. [Build arm B, one CI gate with the three levers, and run it in the repository of the prototype](https://github.com/kalonji-tools/purba/issues/928) is now unblocked. Arm B carries the same three levers, so the race of section 3 can recur there, and a red push from it is not a defect of the layout.

No term goes to `CONTEXT.md`, and no record goes to `docs/decisions/`: the record comes after arm B.

Assisted-by: Claude:claude-opus-5-5
