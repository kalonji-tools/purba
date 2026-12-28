## The answers of the grilling

The person answered one round on 2026-12-28, with "agree".

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | The cases of a module whose load leaves a process alive run one at a time, at each count of cases at once. Each case loads the module, so each starts the process. "In turn with each other" is then the same answer. | side by side: with a fixed port or a fixed file, no run at N=4 gave the outcomes of N=1 · one at a time, but side by side where the load starts only the helpers of `multiprocessing`: a second rule | the record of this issue |
| D2 | purba knows it before it forks a case. The first zygote lists its children just after the load ([the record of a load's process, L52 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L52)). | | the record |
| D3 | No line says so, as for a case that takes a stock ([L48 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L48)). | | the record |
| D4 | A suppression of `process-left-alive` changes nothing here, because the process is still alive. | | the record |
| D5 | [May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857) keeps its question. | | that issue |
| D6 | This issue closes through a pull request of its record. | | this issue |

### What the probe gave

On the wheel of `b1745b3e`, Linux, CPython 3.12.15 and 3.14.4 ([`README.md` at `cc8dd613`](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/README.md)). Each run has 8 tests. A run is right when it gives the outcomes of N=1.

| the load starts | N=4, one at a time | N=4, side by side |
|---|--:|--:|
| a server on a fixed port | 12 of 12 right | 0 of 12 |
| the same, and each case gets a replay | 12 of 12 | 0 of 12 |
| a process that writes a fixed file | 12 of 12 | 0 of 12 |
| a server on a free port | 12 of 12 | 12 of 12 |
| `multiprocessing.Lock()`, on 3.14.4 | 6 of 6 | 6 of 6 |

Sources: [`scenarios-3.12.15.txt`](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt`](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/scenarios-3.14.4.txt). On 3.12.15 the lock leaves no process alive. The person saw an earlier set of these runs, with the same result and without the row of the replays.
