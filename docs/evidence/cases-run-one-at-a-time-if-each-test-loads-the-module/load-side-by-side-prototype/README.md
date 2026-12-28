# Prototype: the cases of a module whose load leaves a thread, a file or a mapping, side by side

Throwaway. It answers [May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857).

It changes no code. It runs the wheel of `proto/1843-load-side-by-side` at `cc8dd613`, whose README names the switches.
Linux only, 22 cores, CPython 3.12.15 and 3.14.4.

## Run

`scripts/scenarios.sh` runs 8 tests a run, 6 runs a mode: `one` is N=1, `alone` is N=4 with each case alone, `side` is N=4 side by side.
Each run has a network namespace and a folder of its own, so only the cases of one run can meet.
`raw/scenarios-<version>.txt` holds its output. `loads 6×9` says that in each of 6 runs the module loaded 9 times: once first, then once for each test.

| scenario | what the load leaves |
|---|---|
| `thread-memory` | a daemon thread that keeps a list in memory |
| `thread-server` | an HTTP server on a fixed port, in a daemon thread |
| `thread-file` | a daemon thread that writes a fixed file, and closes it after each line |
| `file-read` | a file open to read |
| `file-log` | a fixed file open to write |
| `file-sqlite` | a connection to a fixed sqlite file, whose table the load makes |
| `file-flock` | a fixed file with a lock that does not wait |
| `file-temp` | a `TemporaryFile` |
| `file-loop` | an event loop of asyncio |
| `file-port` | a socket bound to a fixed port |
| `port-replay` | as `file-port`, and the second expectation of each case gets a replay |
| `loop-and-rewrite` | an event loop, after the load wrote `rows.csv` and closed it |
| `map-anon` | an anonymous shared `mmap` |
| `map-file` | a shared `mmap` of a fixed file |
| `map-lock` | `multiprocessing.Lock()`: a mapping on 3.12.15; on 3.14.4 a process too, so each case has a breach |

`raw/csv-<version>.txt` holds 40 runs a mode of `loop-and-rewrite`: `TAG=csv- REPS=40 SCENARIOS=loop-and-rewrite`.
`raw/file-log-side.out` and `raw/loop-and-rewrite-side.out` are the output of one run each, side by side, on 3.12.15.

`scripts/cost.sh` times 20 tests that do no work, one run at a time, on 3.12.15. `raw/cost.txt` holds its output.

`scripts/left.py` imports one test module in a fresh process and lists what the import leaves. `scripts/left.sh` runs it on each test module of six suites.
`raw/left-alone.txt` holds a line for each, `raw/left-pytest-first.txt` holds the same with pytest loaded before the first list, and `raw/left-summary.txt` counts both.
The suites ran on uv's CPython 3.13.13, which has no `os.getrandom`, so `import random` keeps `/dev/urandom` open.
A control module that leaves a file, an event loop, an `mmap`, a thread and a process showed all five.

`scripts/urandom.sh` runs 20 tests of 50 ms in a module that imports `random`, on three versions. `raw/urandom.txt` holds the loads and the times.
