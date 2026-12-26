## Findings

The prototype is on [`proto/1834-load-process` at `faf5c82b`](https://github.com/kalonji-tools/purba/tree/faf5c82b/proto/1834). [`proto_load.rs`](https://github.com/kalonji-tools/purba/blob/faf5c82b/crates/execution/src/proto_load.rs) holds the switch `PURBA_PROTO_LOAD`. Each candidate but `main` also checks each case's children, as [the record of a child left alive](https://github.com/kalonji-tools/purba/blob/f6947c74/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L50-L64) says, because that record is decided and a build of it comes in every candidate. `nothing` is the zygote of `main` with that case check. The scenarios ran on CPython 3.12.14 on Linux.

### 1. Which scenarios give the outcome of the module's code alone

✓ is that outcome, ✗ is not, and "blocked" means that no test of the module ran. The outputs are in [`modes/`](https://github.com/kalonji-tools/purba/tree/faf5c82b/proto/1834/modes).

| scenario | `main` | `nothing` | `share` | `share`, `atexit` first | `each` | `refuse` |
|---|---|---|---|---|---|---|
| A: a server, no pipe | ✗ alive after the run | ✗ alive after the run | ✓ 1 line of the load | ✓ 1 line of the load | ✓ 1 line for each case | blocked |
| B: as A, ended in `atexit` | ✓ | ✓ | ✓ 1 line of the load | ✓ | ✓ 1 line for each case | blocked |
| C: as A, with a pipe | ✗ tests reach the first zygote's server | ✗ as `main` | ✓ 1 line for each case, 1 of the load | ✓ as `share` | ✓ 1 line for each case | blocked |
| D: `multiprocessing`, not a daemon | ✗ waits until an interrupt | ✗ as `main` | ✓ 1 line for each case, 1 of the load | ✗ waits until an interrupt | ✓ 1 line for each case | blocked |
| E: as D, a daemon | ✓ | ✓ 1 line for each case | ✓ 1 line for each case, 1 of the load | ✓ 1 line for each case | ✓ 1 line for each case | blocked |
| F: a double fork | ✗ alive after the run | ✗ alive after the run | ✓ 1 line of the load | ✓ 1 line of the load | ✓ 1 line for each case | blocked |
| H: as A, and a daemon thread | ✗ as C | ✗ as C | ✓ as C | ✓ as C | ✓ 1 line for each case | blocked |
| J: the server counts requests | ✗ reading `'2'` | ✗ reading `'2'` | ✗ reading `'2'` | ✗ reading `'2'` | ✓ 1 line for each case | blocked |
| K: a second run, a new answer | ✗ reading `'one'` | ✗ reading `'one'` | ✓ | ✓ | ✓ 1 line for each case | blocked |
| I: `P.poll()`, `P.terminate()` in a test | ✗ `0`, and no signal | ✗ as `main` | ✗ as `main` | ✗ as `main` | ✓ 1 line for the first case | blocked |
| G2: `os.kill` in a test | ✗ the next test raises | ✗ as `main` | ✗ as `main` | ✗ as `main` | ✓ 1 line for the second case | blocked |
| M: a later module binds the port | ✗ `Errno 98` | ✗ `Errno 98` | ✗ `Errno 98` | ✗ `Errno 98` | ✗ `Errno 98` | ✗ `Errno 98` |

- **M fails in every candidate.** Under `each`, `ss -tan` showed the port of the ended server in `TIME-WAIT` after the run ([`timewait.out`](https://github.com/kalonji-tools/purba/blob/faf5c82b/proto/1834/timewait.out)), and a bind with no `SO_REUSEADDR` fails on such a port. [The record of a child left alive, L90](https://github.com/kalonji-tools/purba/blob/f6947c74/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L90) names the same cost for a case.
- **The case check alone (`nothing`) changes no scenario of a load**, except E, where each case gets a breach for its daemon.
- **Under `each`, each case of a module whose load starts a process gets one breach,** unless its test ends the process. B gets them too, because the case check runs before the case's `atexit` functions.

### 2. What each candidate prints

Scenario A, from `modes/`, with the path of the Python of the virtual environment cut to `python`.

`share` prints its line on stderr, after the summary. The prototype's zygote prints it, because purba reads no frame after the module's last case. So the summary does not count it, and the exit code stays 0. A build would count it.

```text
test_popen.py::test_one_gets passed
test_popen.py::test_two_gets passed
2 cases: 2 passed
test_popen.py project error: [process-left-alive] the load left a process alive (pid 3512687: python -m http.server 18101 --bind 127.0.0.1), which is ended
```

`each`:

```text
test_popen.py::test_one_gets passed
test_popen.py::test_one_gets project error: [process-left-alive] the case left a process alive (pid 3513441: python -m http.server 18101 --bind 127.0.0.1), which is ended
test_popen.py::test_two_gets passed
test_popen.py::test_two_gets project error: [process-left-alive] the case left a process alive (pid 3513448: python -m http.server 18101 --bind 127.0.0.1), which is ended
2 cases: 2 passed; 2 project errors
```

`refuse`:

```text
test_popen.py project error: [process-left-alive] the load left a process alive (pid 3513875: python -m http.server 18101 --bind 127.0.0.1), which is ended
test_popen.py::test_one_gets blocked: test_popen.py did not load
test_popen.py::test_two_gets blocked: test_popen.py did not load
2 cases: 2 blocked; 1 project error
```

No line says what to change. The words are drafts for the blind rating.

### 3. When the zygote ends its children

This matters for `share` only. Before the zygote's `atexit` functions, B gets a breach of the load. After them, D waits until an interrupt (25 s, then `2 cases: 2 unreached`). `each` and `refuse` end the first zygote's children before its `atexit` functions, so D ends, and B gets the breach of each case or of the load.

### 4. What each costs

The median wall time of 5 runs, in [`cost.out`](https://github.com/kalonji-tools/purba/blob/faf5c82b/proto/1834/cost.out):

| module | `main` | `nothing` | `share` | `each` | `refuse` |
|---|---|---|---|---|---|
| 200 tests that pass, no process | 1.928 s | 1.937 s | | 1.924 s | |
| a load that starts a server, 20 tests | 0.329 s | | 0.444 s | 3.849 s | 0.191 s, blocked |

The listing of a case's children is inside the noise. `share` pays one wait of 100 ms and the end of the server. `each` pays, for each case, the load, the start of a server, the wait of 100 ms and its end: about 175 ms a case.

### 5. `multiprocessing`

On CPython 3.14.4, the start method is `forkserver`. The outputs are in [`py314.out`](https://github.com/kalonji-tools/purba/blob/faf5c82b/proto/1834/py314.out) and [`forkserver.out`](https://github.com/kalonji-tools/purba/blob/ca00b5c0/proto/1834/forkserver.out).

- **A module-level `multiprocessing.Lock()` starts the resource tracker as the module loads.** `main` gives `2 passed`. `share` and `each` charge the tracker, and the tracker prints `UserWarning: resource_tracker: process died unexpectedly, relaunching` on stderr. `refuse` blocks the module.
- **A `multiprocessing.Process` whose target the test module defines fails in its child under every candidate:** `ModuleNotFoundError: No module named 'test_mp_nondaemon'` ([`forkserver.out`](https://github.com/kalonji-tools/purba/blob/ca00b5c0/proto/1834/forkserver.out)). The child of the fork server imports the target's module by its name, and finds no module of that name. This is a question of the import roots, in [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), and not of this prototype.

CPython 3.13 did not run. Its start method is `fork`, as on 3.12, so its rows are those of 3.12: a judgement. The 3.13.13 on this machine has no `os.getrandom`, so each module loads in each case there ([Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832)).

### What the prototype leaves out

- **macOS.** `/proc` and the subreaper are Linux, so on macOS the prototype sees nothing. Unmeasured.
- **A replay.** The case check skips it: [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791).
- **An interrupt.** The check runs at a second interrupt too.
- **A process that a case's `atexit` function starts.** Under `share`, it becomes a child of the zygote, and the zygote charges it to the load. A judgement, unmeasured.

