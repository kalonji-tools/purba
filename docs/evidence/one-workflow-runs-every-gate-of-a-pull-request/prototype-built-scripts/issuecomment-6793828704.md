## Resolution

No. When each cargo script is built once before bats starts, parallel bats still fails on macOS. On macOS, each `cargo run` replaces `target/scripts/release/check-prose`, also when it builds nothing, so a test can start the binary while it is gone.

The person picked another fix on 2026-11-11: `test:shell` builds each cargo script once, and `check-records.sh` runs the built binary, so no test starts cargo. With it, the race did not come, and arm B meets each bar. Over 10 green runs of `CI`, 10 of 10 pushes, `CI` takes a median 289 s, against the bar of 326 s.

```
the race on macOS, check-records.bats alone, 8 rounds a shape     ✗ = a round with `os error 2`

today            6 jobs   ✗░░░░░░░   1 of 8
today           24 jobs   ✗✗░░░░░░   2 of 8
build once       6 jobs   ✗░░░░░░░   1 of 8    no compile, and the binary still went missing
build once      24 jobs   ✗░░░░░░░   1 of 8
built binary    24 jobs   ░░░░░░░░   0 of 8    ✓

median span of CI, last 10 green runs that ran the tests     ┆ = bar, 326 s     1 █ = 15 s

arm B                ████████████████████  ┆   303
arm B + the fix      ███████████████████   ┆   289  ✓
```

| Recorded | Value |
| --- | --- |
| `main` of the prototype | [`a34da0b`](https://github.com/snregales-agent/purba-ci-proto/commit/a34da0b4b465646a105ba6fcece0a7405b080419), arm B, unchanged |
| The pull request | [snregales-agent/purba-ci-proto#5](https://github.com/snregales-agent/purba-ci-proto/pull/5), branch `race-fix`: the fix [`20500ef`](https://github.com/snregales-agent/purba-ci-proto/commit/20500ef37ec5ec5fb171c48f59186e5e002f7bd1), then 9 timed pushes |
| The probes | branch [`probe-929`](https://github.com/snregales-agent/purba-ci-proto/tree/probe-929), a workflow that runs only on a push to it: [run 1](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42988969891), [run 2](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42992877663) |

### 1. The control

The race comes on demand on macOS. Each job of [run 1](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42988969891) ran `check-records.bats` alone 8 times, and then 15 bursts of 24 `cargo run` started at once. Before each round, a `touch` made the source newer than the binary, as a checkout does. In the shape `build once`, one `cargo build` ran after the `touch`.

| Shape | bats jobs | bats rounds with the race | bursts with the race | compiles in the bursts |
| --- | --: | --: | --: | --: |
| today | 6 | 1 of 8 | 2 of 15 | 15 |
| today | 24 | 2 of 8 | 1 of 15 | 15 |
| build once | 6 | 1 of 8 | 1 of 15 | 0 |
| build once | 24 | 1 of 8 | 0 of 15 | 0 |

On Linux, the same load never made the race: 0 of 10 bats rounds at 44 jobs, and 0 of 20 bursts of 40, with one compile a burst.

### 2. Why building once does not stop it

A job of [run 2](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42992877663) on macOS ran `cargo run` on a built binary 30 times, one at a time, with a loop that tests if the file exists. Each of the 30 runs left a new inode at `target/scripts/release/check-prose`, and the loop found the file missing 265 times. On Linux, `strace` showed that a `cargo run` with nothing to build removes and links no file there.

### 3. The fixes

| Shape | Race, macOS | `bats` on the whole suite, macOS, s | Cost |
| --- | --- | --- | --- |
| today | see section 1 | 178, 212, 201, 194 | |
| build once | 2 of 16 rounds | | |
| **built binary** | 0 of 8 rounds of `check-records.bats` at 24 jobs; 0 of 4 rounds of the suite | 140, 156, 150, 191 | a variable that `check-records.sh` reads; the test that fakes `cargo` unsets it |
| one test at a time in `check-records.bats` | 0 of 4 rounds of the suite | 361, 296, 270, 284 | the suite takes about 90 s more, and `CI` would pass 326 s |

The person picked **built binary**.

### 4. The arm

`20500ef` changes 3 files of arm B and adds none:

- **`.config/tasks.toml`**, `test:shell`: a loop builds each cargo script with `cargo -Zscript build`, and the task sets `PURBA_CHECK_PROSE` to the built `check-prose`. `bats` runs after.
- **`scripts/check-records.sh`**: when `PURBA_CHECK_PROSE` is set, it runs that binary; else it runs `cargo run`, as before. `lint:records` and `Records` set nothing, so they build as before. Locally, `lint:records` passed.
- **`scripts/test/check-records.bats`**: the test "a tag that check-records.sh does not know exits 2" fakes `cargo`, so it unsets `PURBA_CHECK_PROSE`.

Locally, 583 of 583 tests passed, and each hook passed.

### 5. The spans

| Gate | Arm B, p50 | With the fix, p50 | With the fix, p90 | With the fix, Linux alone, p50 |
| --- | --: | --: | --: | --: |
| `CI` | 303 | **289** | 319 | 147 |
| `Commits` | 8 | 9 | 9 | 9 |
| `Records` | 8 | 9 | 11 | 9 |

The span of `CI` leaves the job `CI` out, as in arm B. The bar of purba is 314 s: the p50 is below it, and the p90 is above it, as in arm B.

| Step, median s | Arm B | With the fix |
| --- | --: | --: |
| `test:shell`, `Scripts-macOS` | 220 | 192 |
| `test:shell`, `Scripts` | 114 | 108 |

The step now holds the build before bats. In 3 logs of `Scripts-macOS`, the cache of `main` was restored, and the build still compiled `check-prose`: 26 s, 37 s and 32 s. `test:cargo-scripts` compiled it again after bats.

### 6. How it ran

- **The loop** is `push-arm-b.sh` of [the resolution of arm B](https://github.com/kalonji-tools/purba/issues/928#issuecomment-6790637782), with `BRANCH=race-fix` and `PR=5`. Each of the 10 pushes was green in `CI`, `Commits` and `Records`. Each macOS job found a runner in 4 s or less.
- **The probes** ran on a branch with no pull request, so no gate and no `Sign-off` read them. In run 2, the bursts were off, but BSD `seq 0` prints `1 0`, so each job ran 2 bursts of 2 runs. The section 3 rows read only the bats rounds.
- **The probes of `Sign-off`** did not run again. The fix changes no workflow.

### What this adds

The record of [Which record picks arm B as purba's pull-request CI, and which records does it amend?](https://github.com/kalonji-tools/purba/issues/930) names this fix for the race: the tests run the built binary. Building once lost on the probe, and one test at a time lost on time.

No term goes to `CONTEXT.md`, and no record goes to `docs/decisions/` from this ticket.

Assisted-by: Claude:claude-opus-5-5
