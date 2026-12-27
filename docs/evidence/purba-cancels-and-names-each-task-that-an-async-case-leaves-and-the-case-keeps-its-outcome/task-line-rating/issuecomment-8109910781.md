## Findings

The rating is on [`proto/1845-task-line-rating` at `260da738`](https://github.com/kalonji-tools/purba/tree/260da738/proto/1845), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/README.md) holds the whole report. Three raters, each in a fresh context, scored four versions of cashews' `test_add_prefix.py` at 7.6.0 on criterion 8, "what the line tells", for three seeds. The two purba versions run one port, and differ only in the words of the line of a task that a case left:

- **A**: `the case left a task pending (warm at tests/cashews/test_add_prefix.py:15), which is cancelled`, a wheel of `cee90bd0`.
- **B**: `tests/cashews/test_add_prefix.py:90 started a task of warm, which was pending at the end of the case and is cancelled`, a wheel of `b8d80349`.

**A round compares only with itself.**

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/ratings/means.txt)).

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 3.67 (4 · 3 · 4) | 4.67 (5 · 4 · 5) |
| 2. a test starts a task that raises, and never awaits it | 1.00 (1 · 1 · 1) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 3. a fixture inits a cashews `Memory` and never closes it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |

Each rater scored B one point above A on each seed. oxitest refuses seeds 1 and 2 as written, so each rater scored it on the nearest form that it accepts.

### Strong and weak points

- **pytest.** Weak: each seed passes and exits 0; the exception of seed 2 goes to the captured log, which a passing test does not show (3 of 3).
- **oxitest.** Strong: seed 2 shows asyncio's traceback, with the line that raised (raters 2 and 3). Weak: a box `leaked 1 task(s) (cancelled)` names no test, task or line, and each run exits 0 (3 of 3).
- **A.** Strong: each seed gets a line under each case it charges, with a tag, and exit 4; seed 2 carries the exception and "nothing awaited it" (3 of 3). Weak: the line it names is the `def` of the coroutine, not the line to change; on seed 3 that line is inside cashews, so nothing points to the fixture (3 of 3).
- **B.** Strong: each line names the line of the tester's file that started the task: the `create_task` of seeds 1 and 2, and `await backend.init()` inside the fixture of seed 3 (3 of 3). Weak: it names neither the fixture nor what to change (3 of 3); a task that raised gets no traceback to its `raise` (raters 1 and 2).

### Found, and not about a form of this rating

- **A task that the test leaves can end during the undo of a stock, after the test's checks, and then no line names it** ([`seedprobe.out` L1-L4](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/ratings/seedprobe.out#L1-L4)). The task of `cache.set` ran while the stock's `discard` awaited `close()`.
- **A case prints `passed`, then `project error` on the next line** (3 of 3).
- **A run whose only faults are project errors writes no `.purba/failed.q`** (raters 2 and 3). Not checked on `main`.
