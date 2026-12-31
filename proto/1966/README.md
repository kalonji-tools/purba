# A guard process ends the run when purba dies by SIGKILL

The prototype of [A guard process ends the run when purba dies by SIGKILL](https://github.com/kalonji-tools/purba/issues/1966). It is no build: no test of the suite checks it.

Each run was on Linux on 2026-12-31, on a release wheel. The Python is CPython 3.14.4, or 3.12.14 where the name of the file ends in `-312`.

| wheel | commit | what it is |
|---|---|---|
| `main` | `4f00dbe8` | `main` |
| `guard-only` | `d884cff2` | the guard, and `send` as on `main` |
| `guard4` | the code of this commit | the guard, a `send` that goes on when purba is dead, and a test that goes on when its debugger raises |

| file | what it holds |
|---|---|
| `probe.py` | 18 scenarios: `probe.py <venv> [scenario…]` |
| `out/main.txt`, `out/main-312.txt` | the scenarios on `main` |
| `out/guard-only.txt` | the scenarios on `guard-only`, before two of them existed |
| `out/guard4.txt`, `out/guard4-312.txt` | the scenarios on `guard4` |
| `stress.py` | ends purba at random moments: `stress.py <venv> <kill or twice> <runs> <seed>` |
| `out/stress.txt` | one line for each run of it |
| `cost.py` | the time of a run on two wheels, in turn: `cost.py <venv> <venv> <tests> <runs>` |
| `out/cost.txt` | what it printed |
| `out/suite.txt` | the suite of the wheel, and the Rust tests |
