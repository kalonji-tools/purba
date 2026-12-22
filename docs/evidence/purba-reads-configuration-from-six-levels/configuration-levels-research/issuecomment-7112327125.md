## Resolved

[`research/configuration-levels.md` at `5cdfe06d`](https://github.com/kalonji-tools/purba/blob/5cdfe06d4258fdcc4bd27fa9de8c8e1da481c4b8/research/configuration-levels.md), on the branch `research/configuration-levels`. The branch is never merged. The probes are in [`research/configuration-levels/`](https://github.com/kalonji-tools/purba/tree/5cdfe06d4258fdcc4bd27fa9de8c8e1da481c4b8/research/configuration-levels), one script for each tool.

- **Each of the 11 tools reads the command line and the environment.** 10 read a project file (pip does not), 8 read a file of the user, 7 read code, and 4 read a file of the system: uv, pip, git and Go.
- **For one plain value, every tool follows `higher-overwrites`:** command line, then environment, then project, then user, then system.
- **Code beats the command line wherever a runner has a level in code.** In this issue's scenario, pytest-timeout, Jest and Vitest give the test 60 s. `go test` gives 5 s, because it has no level in code for a timeout. mypy and ruff also let code win.
- **No tool resolves two levels by `stricter-wins`.** This is a bound, not a proof: it holds for each value probed and each order that the documentation states. purba's cap on suppressed verdicts would be the only such rule.
- **Other rules exist.** A list that each level extends: pytest, uv, cargo, git and pip. A level closed to a value: git's `safe.directory`, cargo-nextest's file of the user, and uv's fields of a project. A switch that ignores the files outside the project: every tool that reads a file of the user has one.
- **A file of the user is dropped or merged.** ruff and mypy drop it when a project file exists. uv, cargo, git, pip and Go merge it below the project file.
- **A file of the user or an environment variable made a local run differ from CI** in 18 confirmed reports, in 7 of the 10 trackers searched.
- **ruff 0.17.6 has a fault.** From `proj/sub`, `ruff check m.py ../m.py` checks `sub/m.py` under `proj/ruff.toml`, and not under `sub/ruff.toml`. Nobody has reported it upstream.

The file ends with the levels and rules that [#1213](https://github.com/kalonji-tools/purba/issues/1213) can take, as input and not as a decision.

### Red team

Each probe below is new, and none reuses the file's scripts.

| claim | probe | result |
|---|---|---|
| a mark of pytest-timeout beats `--timeout` | pytest 9.2.0 with pytest-timeout 2.4.0; the file sets `timeout = 10`, the test carries `@pytest.mark.timeout(60)` and sleeps 7 s, and the run passes `--timeout 5` | passed in 7.00 s; with no mark, the control failed in 5.01 s |
| the option of a Vitest test beats `--testTimeout` | Vitest 5.1.1; the test sets `{timeout: 60000}` and waits 3 s, and the run passes `--testTimeout 1000` | passed; with no option, the control gave `Test timed out in 1000ms` |
| a section of mypy for one module beats `--strict` | mypy 2.4.1, a `def` with no types, and `--strict` | with no section: 1 error; with `[mypy-m]` and `disallow_untyped_defs = False`: `Success` |
| the fault in ruff | ruff 0.17.6; `proj/ruff.toml` selects F401, `proj/sub/ruff.toml` selects E501, and both modules hold `import os` | from `sub`, `ruff check m.py` gives `All checks passed!`, and `ruff check m.py ../m.py` gives 2 errors of F401 |

Not run again: the search of the trackers, and the levels of the system against a real `/etc`.

The commit corrects one count. "What was not checked" said 17 confirmed reports, and the rows of the search hold 18.

Assisted-by: Claude:claude-opus-5-5
