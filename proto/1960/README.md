# PROTOTYPE (#1960), throwaway: the time limit on today's execution

It answers how [purba stops a case, a load or an end that runs past its time limit](https://github.com/kalonji-tools/purba/issues/1960), and stands on `main` at `041fe17c`.

- The guard turns one clock for a load, one for an end, one for a test or a replay, and one for a reader. It counts its own turns of 100 ms, so a Ctrl-Z stops each clock.
- At the limit the guard sends SIGUSR1. `faulthandler` writes the stack to a pipe of the run, and then Python raises `KeyboardInterrupt`. Ten seconds later the guard sends SIGKILL.
- purba reads the clock and the pipe once the process ended.

`crates/execution/src/process/clock.rs` holds the clock, `crates/execution/src/limit.rs` the ask, and `crates/execution/src/timeout.rs` the dial.

`python probe.py <purba>` runs each scenario on a terminal of its own, with a limit of 1 s.
`PROBE_SCALE=3` makes each limit three times as long, for a slow machine.
`python measure.py near|long|loops|stuck|dial <purba>` and `python measure.py cost <purba of main> <purba>` measure the rest.

`raw/` holds the output on the wheel of this branch. The macOS files come from `.github/workflows/proto-1960.yml`, with a limit of 3 s in the scenarios.
