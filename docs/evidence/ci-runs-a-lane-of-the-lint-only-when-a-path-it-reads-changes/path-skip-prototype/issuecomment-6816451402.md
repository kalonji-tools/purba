## The result of the prototype

The arm with three lanes and `always` wins. No arm missed a failure: in both lane arms, each of the 5 probes turned `CI` red, in the lint that the probe plants. On a push that touches only `docs/` or `.github/`, the three-lane arm gives the verdict of `CI` in about half the time of `main`, and it takes no macOS runner. On a push that runs the tests, `Scripts-macOS` sets the time, so no arm is much faster there. The four-lane arm loses because its lane `always` holds `lint:records`, the slowest lint, so every push pays for it. A step for each lane is slower than one step and gains nothing.

The pushes ran on 2026-11-11 and 2026-11-12 in [snregales-agent/purba-lanes-proto](https://github.com/snregales-agent/purba-lanes-proto), against the [plan](https://github.com/kalonji-tools/purba/issues/934#issuecomment-6807980117). Each arm has its own pull request, which shows every run: control [#2](https://github.com/snregales-agent/purba-lanes-proto/pull/2), three lanes [#3](https://github.com/snregales-agent/purba-lanes-proto/pull/3), a step for each lane [#4](https://github.com/snregales-agent/purba-lanes-proto/pull/4) and four lanes [#5](https://github.com/snregales-agent/purba-lanes-proto/pull/5). All 95 timed pushes were green.

### Rule 1: no missed failure

| probe | the change | three lanes | four lanes |
| --- | --- | --- | --- |
| a broken record | an HTML comment in a record | red, `lint:records` | red, `lint:records` |
| a shell defect in `scripts/` | a double space in `scripts/check-gates.sh` | red, `lint:shell` in `Quality` and `Quality-macOS` | red, the same |
| a shell defect in `tests/` | a double space in `tests/kinds.bats` | red, `lint:shell` | red, `lint:shell` |
| a licence change | `BSD-3-Clause` added to `.cargo/deny.toml` | red, `lint:licences` | red, `lint:licences` |
| a path with no mark | a new file `probe-unmarked.txt` | red, `lint:gates` in `Quality` and `Quality-macOS` | red, the same |

Both lane arms stay in.

### Rule 2: the time from the push to the end of `CI`

The median of 5 pushes, in seconds. The range is in brackets.

| column | the changed file | control | three lanes | four lanes |
| --- | --- | --- | --- | --- |
| `docs/` | `docs/agents/post-pass.md` | 124 (117-151) | **63** (55-78) | 79 (77-84) |
| a record's template | `docs/decisions/.template.md` | 145 (116-167) | **73** (62-96) | 86 (82-89) |
| `.github/` | `.github/CODEOWNERS` | 129 (95-138) | **65** (58-70) | 76 (71-80) |
| `scripts/` | `scripts/check-gates.sh` | 269 (154-292) | **250** (154-294) | 282 (254-391) |
| `crates/` | `crates/assertion/src/lib.rs` | 294 (283-394) | **285** (218-299) | 286 (257-311) |
| every lane | `.config/tasks.toml` | 293 (253-397) | 283 (256-339) | **279** (265-319) |

The three-lane arm wins 5 of 6 columns. In the columns `scripts/`, `crates/` and every lane, the ranges overlap, so those differences are noise. In the first three columns, the medians of three lanes are 11-16 s lower than those of four lanes, and each of the 15 runs of four lanes there is slower than the median of three lanes.

Why four lanes is slower: in its map, `lint:records`, `lint:index` and `lint:order` are in `always`. `lint:records` takes 36-47 s on Linux. On a push to `docs/agents/`, the median `Quality` job took 42 s with three lanes and 59 s with four.

### Rule 3: macOS job-seconds

The median of 5 pushes, in seconds, with the number of macOS jobs that took a runner.

| column | control | three lanes | four lanes |
| --- | --- | --- | --- |
| `docs/` | 139, 2 jobs | **0**, 0 jobs | **0**, 0 jobs |
| a record's template | 154, 2 jobs | **0**, 0 jobs | **0**, 0 jobs |
| `.github/` | 142, 2 jobs | **0**, 0 jobs | **0**, 0 jobs |
| `scripts/` | 377, 2 jobs | **291**, 2 jobs | 414, 2 jobs |
| `crates/` | 722, 5 jobs | **537**, 3 jobs | 564, 3 jobs |
| every lane | 900, 5 jobs | 921, 5 jobs | 894, 5 jobs |

On `main`, `Quality-macOS`, `Scripts` and `Scripts-macOS` always start, and the two `Scripts` jobs skip only their test step. In the lane arms, `changed` decides first, so a job that skips takes no runner.

### A step for each lane

This arm ran only in the column every lane. Its median verdict was 293 s, against 283 s for one step. The lint steps took 54 s together (50-67), against 46 s (31-48) for one step. The plan predicted 112 s. That prediction was wrong, but the arm still loses.

### What differs from the plan

- **A sixth column.** The marks of the three lanes start no lane for `docs/agents/**`, because no lint of a lane reads it. So the column `docs/` measures a push that fires no lane. The column "a record's template" was added to measure a push that fires the lane `docs`. The control ran it too.
- **The column every lane** changes `.config/tasks.toml`, the file that defines every lint.

### What this does not show

- A failure that a probe did not plant. The five probes cover one path of each lane and a path with no mark.
- The time under load. The prototype repository had its own runners, and the median macOS queue of a push was 16 s or less in every cell.

Assisted-by: Claude:claude-opus-5-5
