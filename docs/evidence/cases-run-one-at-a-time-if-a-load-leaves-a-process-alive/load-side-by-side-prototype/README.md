# Prototype: the cases of a module whose load leaves a process alive, side by side

Throwaway. It answers [May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843).

`b1745b3e` joins two prototypes, and adds one switch:

| from | what it gives |
|---|---|
| `proto/1812-joint` at `e169c440` | a zygote runs up to N cases of its module at once: `PURBA_PROTO_CASES` |
| `proto/1834-load-process` at `ca00b5c0` | a load that leaves a process alive makes each test load the module: `PURBA_PROTO_LOAD=each` |
| `b1745b3e` | `PURBA_PROTO_LOAD_SIDE=1` runs the cases of such a module side by side; unset, each runs alone |

Linux only, on the wheel of `b1745b3e`, 22 cores.

## Run

`scripts/scenarios.sh` runs 8 tests a run, 6 runs a mode: `one` is N=1, `alone` is N=4 with each case alone, `side` is N=4 side by side.
Each run has a network namespace and a folder of its own, so only the cases of one run can meet.

| scenario | what the load starts |
|---|---|
| `fixed-port` | a server on one port |
| `free-port` | a server on a port that the load finds free |
| `replay-port` | as `fixed-port`, with a pipe that the load keeps, so the second expectation of each case gets a replay |
| `fixed-file` | a process that writes one file |
| `mp-lock` | `multiprocessing.Lock()`, whose helper stays alive under `forkserver`, the default of CPython 3.14 |

`scripts/cost.sh` times 20 tests that do no work, one run at a time.
`raw/` holds the output of each. A `project error` in the summaries is `[process-left-alive]`, one for each case whose process was still alive at its end; side by side, `readings-differ` adds to them.
