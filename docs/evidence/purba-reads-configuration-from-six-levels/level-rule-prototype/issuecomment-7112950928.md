## Resolved

The prototype is on [`proto/1213-configuration-levels` at `3d6e12f4`](https://github.com/kalonji-tools/purba/tree/3d6e12f45b79e2a8952c4c6eaab72e4dc456331e/proto/1213), which is never merged. It was built from `main` at `27e8f559`. The code is [`fedc6c12`](https://github.com/kalonji-tools/purba/commit/fedc6c127d5890d4a1168faf869f2cf880bcccc8), mostly [`crates/command/src/config.rs`](https://github.com/kalonji-tools/purba/blob/fedc6c127d5890d4a1168faf869f2cf880bcccc8/crates/command/src/config.rs). [`RESULTS.md`](https://github.com/kalonji-tools/purba/blob/3d6e12f45b79e2a8952c4c6eaab72e4dc456331e/proto/1213/RESULTS.md) holds the grid, and [`runs/`](https://github.com/kalonji-tools/purba/tree/3d6e12f45b79e2a8952c4c6eaab72e4dc456331e/proto/1213/runs) holds the command, the files, the output and the exit of each run. Each cell comes from a run of an installed wheel: `27e8f559` for the baseline, and `fedc6c12` for the prototype.

**The levels.** The command line (`--timeout 1`), the environment (`PURBA_TIMEOUT`), code (`# purba: set[timeout] 6` above a `def`), the project (`[tool.purba]` in the first `pyproject.toml` that holds it, walking up), the user (`$XDG_CONFIG_HOME/purba/purba.toml`), and the system (`/etc/purba/purba.toml`).

**The dials.** `timeout` and `suppression-cap` tighten a check, `workers` touches no check, and `retries` loosens one. Only `timeout` and `suppression-cap` reach the run. The other two are resolved and printed.

**The switches.** `PURBA_PROTO_RULE` picks the rule:

- `higher-overwrites`: command line, then environment, then code, then project, then user, then system.
- `code-wins`: code, then command line, then the rest in the same order.
- `stricter-wins`: the smallest `timeout` and `suppression-cap` at any level; each other dial as `higher-overwrites`.

`PURBA_PROTO_FENCE=fenced` closes the files of the user and the system to each dial that can change an outcome. `PURBA_PROTO_USER=drop` ignores the user's file when a project file holds `[tool.purba]`.

**The grid.** `test_slow` sleeps 2 s. "ended" means that the timeout ended it, and purba printed `raised: its process died by SIGALRM`, exit 4.

| scenario | baseline | `higher-overwrites` | `code-wins` | `stricter-wins` |
|---|---|---|---|---|
| S0 no configuration | passed, 0 | passed, 0 | passed, 0 | passed, 0 |
| S1 the project's cap is 0, one suppression, `--suppression-cap 50` | usage error, 3 | 50 from the command line; passed, 0 | the same | 0 from the project; the module stops, 4 |
| S2 a user's file sets 1 s, no project value: a developer's machine | passed, 0 | 1 from the user; ended, 4 | the same | the same |
| S2 the same, with no user's file: CI | passed, 0 | passed, 0 | passed, 0 | passed, 0 |
| S2 a user's file sets 1 s, and the project 10 s | passed, 0 | 10 from the project; passed, 0 | the same | 1 from the user; ended, 4 |
| S3 the project 4 s, code 6 s, `--timeout 1` | usage error, 3 | 1 from the command line; ended, 4 | 6 from code; passed, 0 | 1 from the command line; ended, 4 |
| S3 the same, with no flag | the test refused, 4 | 6 from code; passed, 0 | 6 from code; passed, 0 | 4 from the project; passed, 0 |
| S4 the user's file 5 s, the system's file 1 s, `open` | passed, 0 | 5 from the user; passed, 0 | the same | 1 from the system; ended, 4 |
| S4 the same, `fenced` | – | invocation error naming the user's file, 3 | the same | the same |
| S5 the key `tmeout = 5` | ignored; passed, 0 | `unknown key tmeout, did you mean timeout?`, 3 | the same | the same |
| S6 `PURBA_TIMEOUT=1`, the project 10 s | passed, 0 | 1 from the environment; ended, 4 | the same | the same |
| S7 the project sets `retries = 2` | ignored; passed, 0 | printed only; passed, 0 | the same | the same |
| S8 a user's file sets `workers = 4`, `fenced` | passed, 0 | printed only; passed, 0 | the same | the same |
| S9 a user's file sets 0, and the project 1 s | passed, 0 | 1 from the project; ended, 4 | the same | 0 from the user; passed with no timer, 0 |
| S10 code sets `set[suppression-cap] 5` | the test refused, 4 | `code may set only timeout`, 3 | the same | the same |

**What the grid shows.**

- **`stricter-wins` can turn a check off.** In S9, a user's file sets a timeout of 0, the smallest value. It wins, and 0 arms no timer.
- **`stricter-wins` gives the files outside the project the last word.** In S2 and S4, the user's file or the system's file decides the outcome. `fenced` stops that, and the rule alone does not.
- **Under `stricter-wins`, a test cannot ask for more time.** In S3 with no flag, code's 6 s loses to the project's 4 s.
- **`stricter-wins` keeps the project's cap.** In S1, it is the only rule under which `--suppression-cap 50` cannot undo the project's cap of 0.
- **`code-wins` and `higher-overwrites` differ only in S3**, where a flag meets a value in code.
- **`drop` has a gap.** It drops the user's file only when the project holds `[tool.purba]`. In S2, the project never configured purba, so the developer's machine and CI give different outcomes under every rule.
- **On `main`, purba ignores each key in silence**, a misspelled one too. It refuses `# purba: set[...]` as a project error, so a level in code needs a change to selection's reader.

**The choices of the prototype, which no one decided.** The form `# purba: set[timeout] 6`, which nobody rated blind. Each error of configuration is an invocation error, exit 3, and the first one stops the read. A timeout of 0 arms no timer. The walk to the project file does not stop at the repository's root. `drop` applies only when a project file holds `[tool.purba]`. The cap counts the suppressions with no fault, and stops the module through the path that already exists. The timeout is `libc::alarm` in each test's process.

**Defects of the prototype's own lines.** A timeout reads `raised: its process died by SIGALRM`, and names neither the seconds nor the level. The cap's stop is followed by `blocked: test_mod.py did not load`, though the module loaded, and it reads "1 suppressions".

**Not covered.** `CI` as an environment variable, a list that each level extends, and a test that a replay or a module that loads itself reaches.

### Red team

A wheel built again from `fedc6c12`, in a separate checkout, with new probes:

| claim | probe | result |
|---|---|---|
| S9 under `stricter-wins` | a user's file sets 0, the project 1 s; the control sets 1 in the user's file | passed in 2.0 s; the control ended at 1.0 s |
| S3 under `code-wins` | code 6 s on `test_slow`, which sleeps 7 s; `--timeout 1`; a second test with no value in code sleeps 2 s | `test_slow` ended at about 6 s; the second test ended at 1 s |
| `drop` | a user's file sets 1 s; the project has no `[tool.purba]`, then an empty one | the first ended at 1.0 s; the second printed the dropped line and passed |
| the cap | two suppressions, `--suppression-cap 1`, the project's cap 5 | `2 suppressions, and the cap is 1` under `higher-overwrites` and under `stricter-wins` |
| S4 under `fenced` | a system's file sets 1 s, with no user's file; then neither file | an invocation error that names the system's file, 3; then passed, 0 |

Four further cells match their files in `runs/`: S2 with the project 10 s, S4 `open`, and S3 with no flag, each under `stricter-wins`, and S3 under `code-wins`.

Assisted-by: Claude:claude-opus-5-5
