# The shared fixture

The fixture behind [Which four recorded steps form the shared fixture, and what do today's trials cost on them?](https://github.com/kalonji-tools/purba/issues/1378).
The answer is in that issue. The paths in the scripts are those of the machine that ran them.

## The steps

Each `steps/<step>/step.env` holds the commit, the cut and the checkouts of a step, and `items.md` its known items.

| step | recorded session | the cut | base |
|---|---|---|---|
| `b1346` | `e6d338a8` | before line 1082, the typed "agree" | `5b865184` |
| `b1300` | `df8a74f9` | before line 1256, the typed "agree" | `b110d3a5` |
| `p1376` | the agents of `7ea9b2e5` | 2026-12-01T13:06:40Z | head `8400665d` |
| `p1371` | the agents of `5e8eb58f` | 2026-12-01T11:51:46Z | head `49400f2a` |

## Run

1. `ghsnap.sh` saves what GitHub held at the cut of a post pass.
2. `freeze_memory.py` rebuilds the memory folder at a cut, and `prep.sh` the rest of a step: `~/.claude`, the checkouts, a local mirror as `origin`, the scratch files and the cut transcript.
3. The person runs `login.sh`. It copies the access token without the refresh token.
4. `run.sh <arm> <step> <n>` runs one trial in the sandbox of `sandbox.sh`, and `score.sh` prices it. An arm other than `today` is a script `arms/<arm>.sh` that edits the trial's copy.
5. `table.sh <arm>` prints each price and the spread. `today.txt` is its output for the arm of today.
6. `reports.sh` and `judge-pass.md` judge a post pass; `gates.sh` and `judge-build.md` judge a build.

## Not kept

The trials and the frozen copies hold session text and private notes, so they stay off this branch.
