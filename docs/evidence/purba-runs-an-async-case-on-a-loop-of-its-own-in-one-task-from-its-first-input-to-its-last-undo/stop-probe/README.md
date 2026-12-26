# Prototype: workers, an async test and a time limit together

Throwaway. Built on `4f21b41d` (cases of a module side by side, fixed places k mod N).
Each probe ran on the wheel of the named head, CPython 3.13.13, Linux, 22 cores.
`raw/final.txt` holds the last run of every first-hour probe at `f33d7e71`; `raw/final-t2.txt` holds the same at `078d703f`.
The second hour's probes are `raw/places.txt`, `raw/soft.txt`, `raw/walk.txt` and `raw/linger.txt`, at `078d703f` except `linger.txt` (`30120cd8`).

| commit | what it adds |
|---|---|
| `5cbe888c` | zygote: a time limit per case (SIGUSR1, then SIGKILL to the case's group after a grace), the first interrupt to each case's group, a group per case, `PR_SET_PDEATHSIG`; an `async def` test runs in `asyncio.run` in its case |
| `5dfee9d9` | selection lets an `async def` test through (`PURBA_PROTO_ASYNC`) |
| `b250db15` | the assert rewrite marks the expectations of an `async def` test |
| `0fead672` | the zygote names the tests that take a stock; purba runs each alone |
| `3c26d893` | with N > 1, a case's stdout and stderr go to files that purba writes before its line |
| `f33d7e71` | purba removes the file of stock tests at any N |
| `21c6097e` | each ask takes the first free place; the zygote writes the place to a pipe of places; purba asks up to 64 ahead |
| `71c86358` | each replay runs in a pipe of its own, outside the N places |
| `30120cd8` | the zygote reads no ask after an interrupt, and removes the output files of cases that purba did not read |
| `07397bcc` | a cancel variant of the stop of an async test |
| `43fcf24c` | a crude walk of the run's folder charges a changed file; cancel is the default stop of an async test |
| `078d703f` | the zygote installs the stop once, before it forks |

Knobs: `PURBA_PROTO_CASES` (N), `PURBA_PROTO_LIMIT_MS`, `PURBA_PROTO_GRACE_MS` (default 1000), `PURBA_PROTO_ASYNC`, `PURBA_PROTO_HOLD_ASYNCIO`, `PURBA_PROTO_AHEAD` (default 64 when N > 1), `PURBA_PROTO_SOFT=raise`, `PURBA_PROTO_WALK`.

Run: `scripts/final.sh` after building the wheel into `/tmp/claude-1812/venv`; it needs the wheels of `c1792f58` and `4f21b41d` under `/tmp/claude-p-1802/`, and `scripts/places.sh` the first-hour wheel under `/tmp/claude-1812/venv-t1/`.
`research.md` is the survey of other runners that chose these directions.

## Linux only, unbuilt for macOS

No macOS host ran this prototype. Two calls exist only on Linux: `pidfd_open`, by which the zygote waits for each case, and `PR_SET_PDEATHSIG`, by which a case dies with the zygote.
Each has a portable form, unbuilt and unmeasured (a judgement):

- The wait: a `SIGCHLD` handler that writes to a pipe the zygote polls, then `waitpid(-1, WNOHANG)` until it gives nothing; or `kqueue` with `EVFILT_PROC` and `NOTE_EXIT` on macOS.
- The death of the zygote: a pipe whose write end only the zygote holds; a thread in each case reads it and, at its end, kills the case's group. Or `kqueue` with `NOTE_EXIT` on the zygote's pid.
