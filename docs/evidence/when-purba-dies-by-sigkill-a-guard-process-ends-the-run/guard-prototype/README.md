# Prototype: what ends a run once SIGKILL ends purba alone

Throwaway. Built on `70e222b2`. `crates/execution/src/death.rs` holds the candidates, and `PURBA_PROTO_DEATH` picks one:

| mode | what sees that purba died |
|---|---|
| unset (`off`) | nothing, as on `main` |
| `poll` | the zygote polls a pipe whose write end only purba holds, while it waits for a test |
| `kernel` | `poll`, and `PR_SET_PDEATHSIG` sends the zygote SIGTERM; Linux only |
| `thread` | `poll`, and a native thread of the zygote polls the pipe while the module's own code runs in the zygote |
| `guard` | one more process, which purba forks before the first zygote; it reads that pipe, and holds the pids of the run on a shared page |

Each sends SIGTERM, then SIGKILL after `PURBA_PROTO_GRACE_MS` (1000 by default).
The pipe is not the pipe of the tests, because purba closes that one as each module ends.

| evidence | what it holds | wheel |
|---|---|---|
| `raw/main-today.txt` | a run on `main`, before the prototype; its "D SIGINT" ran under a shell that ignores SIGINT | `f6947c74` |
| `raw/scenarios-linux.txt` | 12 scenarios under each mode, and a load that forks | `aabbd61a` |
| `raw/stress-linux.txt` | a SIGKILL at a random moment, 80 times for each mode | `aabbd61a` |
| `raw/suite-linux.txt` | purba's own suite of the wheel under each mode but `kernel` | `aabbd61a`, `615eb9d1` |
| `raw/cost-linux.txt` | the time of a run under each mode, on a machine that other work shared | `aabbd61a` |
| `raw/guard-ends-linux.txt` | how long the guard outlives a run that ends by itself, and its memory | `615eb9d1` |
| `raw/scenarios-macos.txt` | the scenarios and the stress on macOS, 60 times for each mode | `8b07946e` |
| `raw/suite-macos.txt` | purba's own suite on macOS, under `poll` and `guard` | `8b07946e` |

The branch `proto/1874-side-by-side` holds the same candidates on the prototype of cases side by side (`e169c440`), and its `proto/1874/side-by-side-linux.txt`.
Each Linux run used CPython 3.13.13 on 22 cores, except `main-today.txt`, on CPython 3.12.14.
Each macOS run is a job of `.github/workflows/proto-1874.yml`, on CPython 3.13.
