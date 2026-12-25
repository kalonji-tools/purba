# Prototype: workers, an async test and a time limit together

Throwaway. Built on `4f21b41d` (cases of a module side by side, fixed places k mod N).
Each probe ran on the wheel of the named head, CPython 3.13.13, Linux, 22 cores.
`raw/final.txt` holds the last run of every probe, at `f33d7e71`.

| commit | what it adds |
|---|---|
| `5cbe888c` | zygote: a time limit per case (SIGUSR1, then SIGKILL to the case's group after a grace), the first interrupt to each case's group, a group per case, `PR_SET_PDEATHSIG`; an `async def` test runs in `asyncio.run` in its case |
| `5dfee9d9` | selection lets an `async def` test through (`PURBA_PROTO_ASYNC`) |
| `b250db15` | the assert rewrite marks the expectations of an `async def` test |
| `0fead672` | the zygote names the tests that take a stock; purba runs each alone |
| `3c26d893` | with N > 1, a case's stdout and stderr go to files that purba writes before its line |
| `f33d7e71` | purba removes the file of stock tests at any N |

Knobs: `PURBA_PROTO_CASES` (N), `PURBA_PROTO_LIMIT_MS`, `PURBA_PROTO_GRACE_MS` (default 1000), `PURBA_PROTO_ASYNC`, `PURBA_PROTO_HOLD_ASYNCIO`.

Run: `scripts/final.sh` after building the wheel into `/tmp/claude-1812/venv`; it needs the wheels of `c1792f58` and `4f21b41d` under `/tmp/claude-p-1802/`.
`research.md` is the survey of other runners that chose these directions.
