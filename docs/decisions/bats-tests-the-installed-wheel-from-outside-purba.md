# bats tests the installed wheel from outside purba

## Context and Problem Statement

The walking skeleton needs a test that runs purba on a small project of two modules.
[A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#confirmation) and [a run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#confirmation) each name that test as their check.
[purba writes its scripts in bash until purba can test them](purba-writes-its-scripts-in-bash-until-purba-can-test-them.md#decision-outcome) moves the scripts to Python when purba runs purba's own tests.

| fact | source |
|---|---|
| bats ran the installed `purba` on ubuntu and macOS, on 3.12, 3.13, 3.14 and 3.14t | [issuecomment-6152302976.md L1](../evidence/bats-tests-the-installed-wheel-from-outside-purba/wheel-arms-probe/issuecomment-6152302976.md) |
| `.config/mise.lock` locks `bats` for Linux and macOS only | [`.config/mise.lock`](https://github.com/kalonji-tools/purba/blob/f5fbbff9923b78ebf99e04aec732edb5aaaf1040/.config/mise.lock#L42-L68) |
| an import whose error a prototype `_main` swallowed left stdout and the exit code unchanged | [issuecomment-6152849037.md L11, L33, L39](../evidence/bats-tests-the-installed-wheel-from-outside-purba/end-to-end-test-spec/issuecomment-6152849037.md) |
| a test of the sentinel alone passed while `purba` was not installed | [issuecomment-6152849037.md L33, L40](../evidence/bats-tests-the-installed-wheel-from-outside-purba/end-to-end-test-spec/issuecomment-6152849037.md) |

## Considered Options

- **A cargo test that calls `_main` in-process.** It skips the wheel and the console script, which the test must confirm.
- **The test on `main` now, under `skip`.** A skipped test checks nothing, and `CI` reports it as a pass.
- **The test on `main` now, against a stub `_main`.** The stub turns the test green, and the test then proves nothing.

## Decision Outcome

**Reach:** `/.config/tasks.toml` `.github/workflows/ci.yml` `.github/workflows/daily.yml` `tests/**` `crates/**` `/pyproject.toml`

**Area:** tooling

**bats tests the `purba` command that the wheel installs, from outside purba.**
The test crosses the console script and the wheel.

| file | holds |
|---|---|
| `tests/skeleton.bats` | the end-to-end tests |
| `tests/skeleton/test_a.py` | `test_one` passes, `test_two` fails, and `test_three` states no expectation |
| `tests/skeleton/test_b.py` | a module that writes the file `$PURBA_SENTINEL` names, then raises |

- **`tests/skeleton.bats` runs `purba test_a.py` inside `tests/skeleton/`.** Each line then starts `test_a.py::`.
- **One test runs `test_a.py` with stdout open, and holds every check in the table below.** A check of the sentinel in a test of its own passes when `purba` never ran.

| check | what it refuses |
|---|---|
| `diff -u` of stdout against the lines that the tester record shows, with the path `test_a.py` | a wrong line, a missing line, and a run that never started |
| exit code 1 | every other exit code |
| the sentinel file is absent | an import of `test_b.py`, even when purba swallows its error |

- **`mise run test:wheel` builds the wheel, installs it into a venv under `target/`, and runs `bats` over `tests/`.** `test` and `check` run it.
- **The test that causes an internal error runs on a second wheel.** [A test causes an internal error through a switch that only a test build carries](a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md#decision-outcome) says why.
- **The `wheel` job of `ci.yml` runs the end-to-end tests after it loads the wheel.** Every arm runs them.
- **The end-to-end tests stay in bats after purba runs its own tests.** A broken purba could report its own test as passed.
- **The slice of the skeleton that turns the test green adds it.** `main` cannot hold the test red.

**Downside:**

- **Every local `mise run check` builds and installs the wheel.**
- **The sentinel sees an import, and nothing less.** A rewrite that reads `test_b.py` and never imports it passes the test.
- **On the free-threaded Python from python.org on macOS, purba cannot see a closed stdout, and `daily.yml` hides it.** That Python's `Python.app` lists the executable `Python`, and holds `PythonT`. So macOS logs at each start, through a socket on the lowest free fd. When the shell closed stdout, that fd is 1. `daily.yml` links `Python` to `PythonT` before the end-to-end tests. A tester's Python still lacks the executable `Python`.

## Confirmation

`mise run test:wheel` runs `bats` over `tests/`, against the `purba` that the wheel installs.
The `wheel` job of `ci.yml` runs `tests/skeleton.bats` on each Linux arm, and the `wheel` job of `daily.yml` runs it on each macOS arm.

## Evidence

- **[wheel-arms-probe](../evidence/bats-tests-the-installed-wheel-from-outside-purba/wheel-arms-probe/).** The result of the agent's probe on the pull request [test: probe the end-to-end test on every wheel arm](https://github.com/kalonji-tools/purba/pull/544), as it read on 2026-10-13. In CI, the end-to-end test passed on the 8 ubuntu and macOS arms of 12. The four Windows arms failed with `bats: command not found`, because mise installs no bats there.
- **[end-to-end-test-spec](../evidence/bats-tests-the-installed-wheel-from-outside-purba/end-to-end-test-spec/).** The agent's spec on [What runs the walking skeleton's end-to-end test, and on which interpreters?](https://github.com/kalonji-tools/purba/issues/535), as it read on 2026-10-13. In it, bats runs one end-to-end test against the `purba` command that the wheel installs, on each arm but Windows. The test checks stdout, the exit code, and the absence of the file that `test_b.py` leaves.
