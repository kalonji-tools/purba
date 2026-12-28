# PROTOTYPE (#1897), throwaway: a test that runs past its time limit

It answers [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897).
It stands on `proto/1808-prompt-turns` at `77c805e0`.

- The guard holds one clock for each process that loads a module or runs a case or a replay. The clock counts ticks of the guard, so a Ctrl-Z stops it.
- At the limit the guard sends SIGUSR1. The handler writes the stack to a file, and then raises, or cancels the task of an async test. After the grace, the guard sends SIGKILL.
- A process that calls the debugger has no limit from then on.
- purba reads what the guard did once the process ended. It then prints `timed out`, or a project error for a load.

`crates/execution/src/limit.rs` holds the clock, and `proto_soft.py` holds the handler.

| variable | what it sets |
|---|---|
| `PURBA_PROTO_LIMIT_MS` | the limit; without it, nothing has one |
| `PURBA_PROTO_GRACE_MS` | the time from the ask to the kill; 1000 when unset |
| `PURBA_PROTO_CASES` | how many cases run side by side |
| `PURBA_PROTO_UNDO=cut` | the ask raises in an undo too |
| `PURBA_PROTO_SOFT=cancel` | the ask only cancels the task of an async test |

`python probe.py <purba>` runs each scenario on a terminal of its own, with a limit of 1 s and a grace of 1 s.
`PROBE_SCALE=3` makes each time three times as long, for a slow machine.
`python measure.py near <purba>` runs 40 tests that end close to the limit, and `python measure.py cost <purba>` runs 960 tests that do nothing.

`raw/` holds the output of 2026-12-28. Each Linux file comes from CPython 3.14.4 and the wheel of `674631a7`.
`raw/durations/` holds the slowest tests of six real suites, and `raw/limits.tsv` holds the limits that public projects set, both of 2026-12-28.
