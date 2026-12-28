## Findings

The five candidates hold inside purba, on Linux. A process of its own starts the stock as the first case takes it, holds it for the run, and stops it at the end. Two of the candidates promise more than they give. When a case changes the stock late, purba's line names the next case, which did nothing. And a new start is clean only if the stock keeps nothing on disk and can take its port again.

Each run took place on 2026-12-28 on CPython 3.12.15, on a wheel of [`50b6ad59`](https://github.com/kalonji-tools/purba/commit/50b6ad599476d231ad226cd5d61ffb6211763817), a prototype on `b71073e7`. [`proto/1925/`](https://github.com/kalonji-tools/purba/tree/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925) holds the scenarios, the driver and the whole output.

### 1. Which process holds the stock

**A process that runs no test.** purba forks it as the first case takes the stock, and it ends its stock when purba ends for any reason. It needs two things:

- **It imports the class again.** The other way is a fork of the first module that takes the stock. The scenarios then print the same lines, but for what a stock itself wrote, and the exit code of its process where that dies. But a stock that reads `os.environ` then got the value that the first module had set as it loaded, and so did the second module's case ([output](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/names-zygote.txt)). The import costs 34 to 114 ms for each stock.
- **It has a process group of its own.** Ctrl-C in a terminal signals a whole group. In purba's group, the server died first, and [the undo of a case's own stock on it failed](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/signals-undo-and-own-session.txt). After a SIGKILL to purba in a slow stop, the server also lived on in [6 of 6 runs, and in 0 of 6 with a group of its own](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/signals-stop-repeated.txt).

### 2. What a case gets

A copy of what `start` returns, which crosses as a pickle ([output](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/values.txt)).

| `start` returns | in the case |
|---|---|
| a text, a path, a dataclass, the number of a process | works |
| the address of a server in another process, or in a thread of the process that holds the stock | works |
| a `Popen`, a socket, a Redis client, a SQLite connection, an open file, a `ThreadingHTTPServer`, a generator, a lambda | purba refuses it, and the test does not run |
| an `HTTPConnection` that has not connected | crosses, then raises in the case: `TypeError: 'object' object cannot be interpreted as an integer` |
| the number of a file descriptor | crosses, and names nothing in the case. purba cannot see that |

The line of a refusal is `Process.start gave a Popen, which cannot reach the process of a case: TypeError: cannot pickle '_thread.lock' object; give an address, and let each case connect`.

A fork would copy each of them, and be wrong in silence. In a fork, `poll()` of a server that still runs [gives 0, as if it had ended, and a thread does not run](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/copies.txt).

### 3. How purba knows that two modules name one stock

By the file of the class and its name in that file ([output](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/names.txt)).

| | stocks |
|---|---|
| two modules import the class from one file | 1 |
| two modules import one file under two names | 1 |
| two files each hold a class of the same name | 2 |
| a module changes the class as it loads | 1, without the change |
| a function makes the class | refused, since two such classes can share a name |

The key that `main` has today, the name of the module and of the class, gave [one server to two different classes](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/names-key-without-file.txt). That is a defect on `main` too: [Two test files of the same name, each with a stock class of the same name, share its key, so a change to one blocks the cases of the other](https://github.com/kalonji-tools/purba/issues/1927).

### 4. What each scenario gives

[`run.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/run.txt), [`start-and-stop.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/start-and-stop.txt) and [`signals.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/signals.txt) hold the screens.

| scenario | what purba does |
|---|---|
| ① no selected test takes it | starts nothing |
| ② a case changes it | the case passes and gets `[stock-left-changed]`, a new one starts, and the later cases pass |
| ② a case changes it through a stock of its own, which undoes the change | no breach, 1 server |
| ③ a case ends the server, or it dies between two cases | the last case that took it gets the breach, and a new one starts. The line says `Server.fingerprint raised URLError: … Connection refused`, and not that the server ended |
| ④ a start raises or hangs | a project error on the first case, and the later ones are blocked. The start has a clock of its own |
| ④ a start prints | a failure of a case shows it, under `Server wrote:` |
| ④ a stop raises, hangs or leaves a process alive | a project error on the module that took the stock first. purba kills what is left |
| ⑤ a first interrupt | the undo of the case, then the stop of the stock. In a start, the start ends at once |
| ⑤ a second interrupt | purba kills the stock and its server |
| ⑥ a SIGKILL to purba | the stock stops. It does not wait for a case, so the undo of a stock on it fails |
| ⑦ it takes another shared stock | works: a change to the inner one starts both again |
| ⑦ it takes a stock of one case | refused |
| ⑧ a replay, or a fork that reads one expectation alone | each takes the same stock, and purba compares after the last. An expectation whose own reading changes the server reads the same values as with a server for each case |
| ⑨ a fingerprint that differs on each read | a breach on the first case, and the later ones are blocked. Read twice at the start, it is [refused before any case runs](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/twice.txt) |
| ⑩ a test writes into a built file | as in ② |

No server was alive after any of them, with one exception that the scenarios did not name. A server that starts a session of its own, as a daemon does, [outlived a second interrupt during its stop, and a SIGKILL to purba](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/signals-undo-and-own-session.txt).

### 5. N=4

Each scenario gave the screen of N=1. The fixed port, below, ran at N=1 alone.

### 6. What it costs

The time of a whole run: the median of 5, in ms. Each suite has two modules, and each case reads the server once ([output](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/cost.txt)).

| | PostgreSQL, 5 cases | Redis, 10 cases | `http.server`, 10 cases |
|---|---:|---:|---:|
| purba, no stock | 338 | 365 | 187 |
| purba, one for the run | 1,232 | 715 | 522 |
| purba, one for each module | 2,037 | 989 | 626 |
| purba, one for each case | 3,442 | 1,560 | 907 |
| pytest, no fixture | 324 | 323 | 238 |
| pytest, one for the session | 973 | 453 | 317 |
| pytest, one for each module | 1,584 | 585 | 388 |
| pytest, one for each test | 3,405 | 1,506 | 908 |

The gap to pytest grows with the cases. With 40 Redis cases, purba took 1,335 ms and pytest 478 ms ([output](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/cost-40-cases.txt)). A case that takes the shared stock costs about 16 ms more than one with no stock. About half of that is its own first use of the client in a new process.

### What each side of the three open questions gives

[The grilling](https://github.com/kalonji-tools/purba/issues/1841) has not answered these.

**Whom the line names for a late change.** `test_late` changes the stock after it ended, and `test_innocent` runs next.

| purba names | what the line says | |
|---|---|---|
| the case that ran and the one before it | `test_innocent project error: [stock-left-changed] Server after the case; test_late took it before, and can have changed it late` | it says so on each plain change too, where the case before did nothing |
| the case that ran | `test_innocent project error: [stock-left-changed] Server after the case` | [wrong](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/late-ran.txt) |
| the case that it finds by one more run | `test_late project error: [stock-left-changed] Server after the case, late: test_innocent alone leaves it as it was` | [right](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/late-again.txt), for one more run of the case and, on a plain change, one more start. A case that changes the stock only in some runs would mislead it (a judgement) |

Where the change lands before the next case starts, each of the three names `test_late`.

**Whether the new one is clean.** A stock keeps its rows in a folder that `stop` leaves.

| after a change, purba | the later cases |
|---|---|
| starts a new one, and compares its first fingerprint with that of the first start | blocked: `test_changes left Kept changed, and a new start of Kept gives another fingerprint` |
| starts a new one, and trusts it | [`failed`, for what another case did](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/new-trust.txt) |
| starts no new one | [blocked, here and after each plain change](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/new-block.txt) |

A new start can also fail. On a fixed port, a server that does not set `SO_REUSEADDR` [could not start again](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/fixed-port.txt): `Address already in use`.

**A start that fails.** With one try, one project error stands, and the later cases are blocked. With a try for each case, [each case gets the same error](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/failed-each.txt), and each one waits the whole clock of a start that hangs.

### Not checked

- macOS, and a server in a container.
- A real project's suite.
- `breakpoint()` in a `start`, and a warning that a `start` gives.
- The settings that a test gives in `use(…)`, which do not reach the stock.
- A limit on new starts. The prototype has none, so a run whose every case changes the stock starts one for each case.

Assisted-by: Claude:claude-opus-5-6
