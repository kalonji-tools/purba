## The answers of the grilling

The person answered on 2026-12-28 with "agree, one at a time".
The agent then found that one fact of that round was wrong, and showed the correction.
The person answered "agree" again, and D5 holds that answer.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | The cases of a module whose load leaves a Python thread, a file descriptor or a shared mapping run one at a time, at each count of cases at once. Each case loads the module, so what the load does happens once for each case. "In turn with each other" is then the same answer. | side by side: in 8 of 15 scenarios, no run at N=4 gave the outcomes of N=1 · by what the load left, so that a module with an event loop runs side by side and one with a bound port does not: a load can leave only an event loop and still write a file again, and what a thread writes does not show in the lists | the record of this issue |
| D2 | A thread, a file and a mapping get one answer, and it is the answer of [May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843). | | the record |
| D3 | No line says so, as for a process. | | the record |
| D4 | A probe came first, before the round. | | below |
| D5 | D1 holds on a CPython without `os.getrandom` too. There, `import random` leaves a descriptor of `/dev/urandom`, so a raised count saves nothing for most modules. [Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832) decides whether that descriptor counts, and it comes before the build. | side by side for such a module: it still loads once for each test | that issue |
| D6 | This issue closes through a pull request of its record. | | this issue |

### What the probe gave

On the wheel of `cc8dd613`, Linux, CPython 3.12.15 and 3.14.4 ([`README.md` at `19267c5a`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/README.md)). Each run has 8 tests, and each scenario has 6 runs on each version. A run is right when it gives the outcomes of N=1.

| the load leaves | N=4, one at a time | N=4, side by side |
|---|--:|--:|
| a thread that keeps a list in memory | 12 of 12 right | 12 of 12 |
| a server on a fixed port, in a thread | 12 of 12 | 0 of 12 |
| a thread that writes a fixed file | 12 of 12 | 0 of 12 |
| a file open to read | 12 of 12 | 12 of 12 |
| a `TemporaryFile` | 12 of 12 | 12 of 12 |
| an event loop of asyncio | 12 of 12 | 12 of 12 |
| a fixed file open to write | 12 of 12 | 0 of 12 |
| a connection to a fixed sqlite file | 12 of 12 | 0 of 12 |
| a fixed file with a lock that does not wait | 12 of 12 | 0 of 12 |
| a socket on a fixed port | 12 of 12 | 0 of 12 |
| the same, and each case gets a replay | 12 of 12 | 0 of 12 |
| an anonymous shared `mmap` | 12 of 12 | 12 of 12 |
| `multiprocessing.Lock()`; on 3.14.4 it leaves a process too | 12 of 12 | 12 of 12 |
| a shared `mmap` of a fixed file | 12 of 12 | 0 of 12 |
| an event loop, after the load wrote a csv and closed it, 40 runs on each version | 80 of 80 | 71 of 80 |

Sources: [`scenarios-3.12.15.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/scenarios-3.14.4.txt), [`csv-3.12.15.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/csv-3.12.15.txt), [`csv-3.14.4.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/csv-3.14.4.txt). The person saw an earlier set of these runs, where the csv row had 12 runs and 10 were right.

### The fact that was wrong

The round said that 610 test modules of six suites loaded and none left a thread, a file or a mapping. That held only because the script had loaded pytest first. Without that, on uv's CPython 3.13.13, 578 of the 610 leave `/dev/urandom`, and none leaves anything else ([`left-summary.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/left-summary.txt)).

20 tests of 50 ms in a module that imports `random`, the median of 5 runs ([`urandom.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/urandom.txt)):

| CPython, from uv | `os.getrandom` | loads | N=1 | N=4, one at a time | N=4, side by side |
|---|---|--:|--:|--:|--:|
| 3.12.15 | yes | 1 | 1,170 ms | 342 ms | 341 ms |
| 3.13.13 | no | 21 | 1,704 ms | 1,701 ms | 459 ms |
| 3.14.4 | no | 21 | 1,665 ms | 1,690 ms | 460 ms |

Assisted-by: Claude:claude-opus-5-6
