## Resolution

Yes. Arm B meets each bar of the map in [`snregales-agent/purba-ci-proto`](https://github.com/snregales-agent/purba-ci-proto). Over the last 10 green runs of `CI` that ran the tests, `CI` takes a median 303 s, against the bar of 326 s. A reader opens 31 files from a push to `Sign-off`, against 33 for today and for arm A. `Sign-off` gave the result each of its four probes must give.

Both arms meet each bar, so by the rule of [Which two or three designs of the pull-request CI go to the prototype?](https://github.com/kalonji-tools/purba/issues/925#issuecomment-6769373107), fewer files wins: **arm B**.

```
median span, last 10 green runs that ran the tests, s     ┆ = bar of each arm, 326 s     1 █ = 15 s

Scripts  arm A   █████████████████     ┆                       252
Build    arm A   ██████████████████    ┆                       274
Quality  arm A   ███████               ┆                       110
slowest  arm A   ████████████████████  ┆                       298  the slowest gate of each push
CI       arm B   ████████████████████  ┆                       303  ✓

files a reader opens, push → Sign-off

control  █████████████████████████████████  33
arm A    █████████████████████████████████  33
arm B    ███████████████████████████████    31  ✓
```

One push of 11 was red, from the same race as in arm A: parallel bats ran a cargo script while another cargo replaced it (section 3).

| Recorded | Value |
| --- | --- |
| `main` of the prototype | [`a34da0b`](https://github.com/snregales-agent/purba-ci-proto/commit/a34da0b4b465646a105ba6fcece0a7405b080419): arm A's `96e1a95` and the layout, 9 files changed |
| The pull request | [snregales-agent/purba-ci-proto#4](https://github.com/snregales-agent/purba-ci-proto/pull/4), branch `arm-b`: 11 timed pushes, then 3 pushes for the probes |
| The bar | the control arm's, 266 s + 60 s = **326 s** |

### 1. The arm

- **One gate file.** `ci.yml` holds the jobs of `quality.yml`, `scripts.yml` and `build.yml`, unchanged, and the three files are gone. 372 lines replace 435.
- **The job `CI`** needs each other job and runs under `always()`. One step requires `Quality`, `Quality-macOS`, `Scripts` and `Scripts-macOS` to succeed. A second step passes `changed`, `rust` and `wheel` to `require-jobs.sh changed build`, unchanged. Locally, the two steps refused a failed and a cancelled `Quality`, a failed `wheel`, and a skipped `wheel` that `changed` asked for, and passed the other two shapes.
- **`sign.yml`**: `workflows: [CI, Approved]`, `GATES: CI`, `CARRYABLE: CI`. `check-run.sh` reads the job `CI` from `.github/workflows/ci.yml` by its rule today; it needed no change.
- **Other lines**: `.config/gates` marks `ci.yml` for `build` and for `scripts`; the caller line of `changed.sh` and of `require-jobs.sh` names `ci.yml`; a comment of `publish.yml` names `ci.yml`.
- **The levers** are arm A's three, unchanged.

To put the arm on `main`, the ruleset `protect-main` was set to `disabled` for one push, and then to `active`. A read after showed `active` and 5 rules. The auto mode of the agent refused the change, so the person ran the script.

### 2. The spans

| Gate | Arm A, p50 | Arm B, p50 | Arm B, p90 | Arm B, Linux alone, p50 |
| --- | --: | --: | --: | --: |
| `CI` | | **303** | 319 | 145 |
| The slowest gate of each push, arm A | 298 | | 307 | |
| `Commits` | 8 | 8 | 9 | 8 |
| `Records` | 10 | 8 | 9 | 8 |

The span of `CI` leaves the job `CI` out, as the span of `Build` leaves the job `Build` out. The job `CI` adds a median 7 s; with it, the span is 309 s at p50 and 328 s at p90. The slowest gate of arm A is read over the 9 pushes where all three gates are among the last 10 green runs.

The bar of purba is 314 s. The p50 of `CI` is below it, and its p90, 319 s, is above it.

Each lever cut its step as in arm A:

| Step, median s | Control | Arm A | Arm B |
| --- | --: | --: | --: |
| bats, `Scripts-macOS` | 599 | 198 | 220 |
| bats, `Scripts` | 225 | 114 | 114 |
| the lint, `Quality-macOS` | 305 | 66 | 72 |
| the queue of a macOS wheel job | 120 | 3 | 3 |
| the loop over two Pythons in a macOS wheel job | | 168, 173 | 183, 186 |

In each of the 10 green runs, `Quality-macOS` and `Scripts-macOS` restored the macOS cache, and `Quality` and `Scripts` the Linux one.

### 3. The red push

| Push | Job | Cause |
| --- | --- | --- |
| 1 | `Scripts-macOS`, so `CI` | test 279 of `check-records.bats`: `could not execute process .../target/scripts/release/check-prose`, `No such file or directory (os error 2)` |

It is the race of arm A, in another test of the same file. The job `CI` read `scripts-macos: failure` and refused. No other run of `CI` on the branch failed.

### 4. The probes of `Sign-off`

| Probe | What was done | Result |
| --- | --- | --- |
| P2 no approval | the 11 timed pushes, with no approval | each of the 11 `sign` jobs that `CI` started logged `no approval stands on this head, so there is nothing to accept`, and posted no `Sign-off`. Arm A started 33: one for each gate |
| P3 a gate that is not green | a signed push; its `CI` run cancelled; then the person approved | [the `sign` job](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42979335247) logged `CI concluded failure` and `a gate is not green on this head, so there is nothing to accept yet`, and posted no `Sign-off`. `failure`, not `cancelled`: the job `CI` runs under `always()` in a cancelled run too, read 7 jobs `cancelled`, and refused |
| Each guarantee met | the same head; the `CI` run run again, green | [`Sign-off` success](https://github.com/snregales-agent/purba-ci-proto/runs/130388342674), `Accepted by @snregales`; each of the 12 commits got `Accepted-by: snregales <31469087+snregales@users.noreply.github.com>`; the App [carried `CI`](https://github.com/snregales-agent/purba-ci-proto/runs/130388365177) to the new head |
| P4 the branch edits `sign.yml` | a signed commit that set the `if:` of the `sign` job to `true` and added a step that prints a marker | [the branch's copy](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42980217800) was refused before its first step: `Branch "refs/pull/4/merge" is not allowed to deploy to sign due to environment protection rules`. [The `workflow_run` job](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42980825043) ran the file of `main` at `a34da0b`, and its log holds no marker |
| P1 an unsigned commit | a commit with no `Signed-off-by:`, which also put `sign.yml` back; `CI` green; the person approved | [`Sign-off` failure](https://github.com/snregales-agent/purba-ci-proto/runs/130401687989), `Refused before anything was rewritten`, naming `88221d1 chore: probe a commit with no sign-off (#4)`; the head stayed `88221d1` |

On P1, `Commits` was red too: `Origin` refuses the same commit. `GATES` does not name `Commits`, so the `sign` job ran.

### 5. How it ran

- **The scripts** are those of [the resolution of arm A](https://github.com/kalonji-tools/purba/issues/927#issuecomment-6782482331), with `BRANCH=arm-b` and `WFS="ci.yml commits.yml records.yml"` for `steps.sh`. `push-arm-b.sh` waits for `CI`, `Commits` and `Records`, stops when `CI` holds 10 green runs, and skips the job `CI` where its classifier of a capacity red skipped `Build`. `span.sh` and `median.sh` read `ci.yml` as they read `scripts.yml` and `build.yml`, and `span.sh` leaves the job `CI` out as it leaves `Build` out.
- **No capacity red.** Each macOS job found a runner.
- **The person approved twice**, as for arm A.

### What this adds

Arm B is the design the record names. The fog line "The record, and the seven waiting issues" on [the map](https://github.com/kalonji-tools/purba/issues/916) can now be ticketed: the record names arm B, and how it removes the race of section 3.

No term goes to `CONTEXT.md`, and no record goes to `docs/decisions/` from this ticket.

Assisted-by: Claude:claude-opus-5-5
