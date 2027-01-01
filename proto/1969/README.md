# Prototype of the reach of an interrupt (#1969), throwaway

- `run.sh <purba> <out>` runs each scenario below. `raw/<purba>-<python>/` holds what it gave.
  - `signals.txt`: a second interrupt in a call, in a load and with no reader; a SIGHUP; the two bugs; an interrupt to one process alone (`probe.py`).
  - `own-handler.txt`: a wrong test with a signal handler of its own (`extra.py`).
  - `time-limit.txt`: two interrupts after the time limit (`more.py`).
  - `inside-a-test.txt`: a purba that runs inside a test (`inner.py`).
  - `second-after-a-delay.txt`: whether the count prints, by the delay of the second interrupt (`late.py`).
  - `roles.txt`: one interrupt to purba, to the zygote, to the test and to the guard alone (`roles.py`).
  - `third.txt`: whether purba dies with nobody at its stdout, also where the parent masks SIGALRM (`third.py`).
  - `storm-*.txt`: one or two interrupts at random moments of 150 runs each (`storm.py`).
- `suite.sh <tests> <venv> <fault venv>` runs the bats tests. `raw/suite.txt` holds what it gave.
- `raw/macos-arm/` and `raw/macos-intel/`: the same on macOS 26.7.3 with CPython 3.13.17, at `838db580`. `suite.txt` there holds `tests/interrupt.bats` and `tests/held_output.bats` alone. A storm that holds a traceback stopped early: `killpg` gives EPERM there for a group that ended.
- `raw/first-version/`: two faults of the version before `8824a18a`, a wrong test that passed and a process that purba ended.
- `wheel.sh <tree> <name> [fault]` builds the wheel and its three venvs.

## Two options, measured after the post pass

Each runs on Linux with CPython 3.14.4, on a wheel of `08e65eb7`, and on one of `08e65eb7` with a patch.

- `options/repair.patch`: a case is `interrupted` when a process that reads an expectation alone raises after a first interrupt. `options/last-reader/last.sh <folder> <name=venv>...` runs its seven cases on `main` at `76ce1344`, on `08e65eb7` and on the patch. `raw/options/last-reader.txt` holds what they gave. The patch marked a process that sent a project error too, until the second test critique found that. The cases gave the same text with both orders of the patch.
- `options/look-first.patch`: purba looks for changed files after a second interrupt too.
  - `options/look-first/look.py <files> <repeats> <venv>...` times two Ctrl-C in a tree of that many files. `raw/options/look-first.txt` holds five runs for each size. The files were in the cache of the system.
  - `options/look-first/tidy.py <venv> <1 or 2>` sends one or two Ctrl-C to a test that removes its own file in a `finally`. `raw/options/tidy.txt` holds what it gave.
  - In both files, "pull request" and "look first" stand for the names of the two wheels.

## Two tests that failed on macOS alone

`mac-red/` holds the probes, and `raw/mac-red/` what they gave on macOS 26.7.3 with CPython 3.13. "main" is `d3cae9bd`, and "feat" is `7a832c90`. Each other build is "feat" with the patch of its name.

- `first.txt`: `waitid` with `WEXITED` and `WNOWAIT` gives a child that only stopped. "feat" then takes a live test off the page, so the guard never signals it. The patch `plain-wait` undoes that wait, and the undo starts again. `no-relay` changes nothing.
- `second.txt`: a wait that takes the status of the stop is quiet again, and the patch `takes-the-stop` repairs the run. One SIGTERM at the prompt of `pdb` ends "main" too.
- `third.txt`: one Ctrl-C at the prompt of `pdb`. A plain Python shows its prompt again in 3 of 3 runs. "main" ends in 3 of 3 runs, and "takes-the-stop" in 2 of 3.
- `prompt-test.txt`: `a second interrupt at the prompt of a debugger prints the line and the count`, as `prompt-test.patch` leaves it. It fails on "main" in 10 of 10 runs, and passes on "takes-the-stop" in 10 of 10.

`raw/prompt-test-linux.txt` holds the same test on Linux, on "main" at `76ce1344` and on the branch at `564b2b30`, with CPython 3.12, 3.13 and 3.14.

## When the guard ends

`guard-end/ends.py <name=purba>...` sends two or three SIGTERM to purba, and says when purba, its guard, the zygote and the test end. `raw/guard-end.txt` holds what it gave on Linux with CPython 3.14.4. "main" is a wheel of `76ce1344`, and "pull-request" is one of `564b2b30`.

## A guard test that loses its signal

`guard-flake/loop.sh <runs> <side by side> <venv>...` runs one test of `tests/guard.bats` on two builds in turns. `states.patch` prints the state of each process when a run hangs, and `short-sleeps.patch` cuts the long sleep of the test. `raw/guard-flake.txt` holds the result: "main" is a wheel of `76ce1344`, and "pull-request" one of `96fa779b`.
