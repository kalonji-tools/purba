## The answers of the grilling

The person answered five rounds on 2026-12-26 and 2026-12-27, with "agree" or "yes" to each. Round 0 set four criteria: no false pass, no lost error, no hung run, and the same outcome in each run. It built the candidates on the branch of [How do raters who know nothing of the design score an async fixture, and the lines where sync code meets async code?](https://github.com/kalonji-tools/purba/issues/1829), whose wheel runs each async case on a loop of its own, in one task. Round 1 decided D1 to D4 on what [the prototype](https://github.com/kalonji-tools/purba/blob/aa8a7f92/proto/693/README.md) found, and asked for a rating of the words. [How do raters who know nothing of the design score a line that names the coroutine of a task that a case left, beside a line that names where the task started?](https://github.com/kalonji-tools/purba/issues/1845) rated them, and round 2 picked the words and asked for a prototype of a second check. Round 3 adopted the second check, and asked for a rating of its words. [How do raters who know nothing of the design score a line that says a task the test left was pending at the end of the case, beside one that says it was pending when the test returned?](https://github.com/kalonji-tools/purba/issues/1848) rated them, and round 4 picked them.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | A task on the loop of an async case that is still pending at a check is cancelled. It is one breach of the case, under `task-left-pending`, a project error. The case keeps its outcome. | wait for each task, as a task group does: the run hung on S4 and S6; cancel it and say nothing, as the base wheel and the seven runners of the research do: S1 passed; give the test `unknown`, and name the task: not built | the record of this issue |
| D2 | A task that raised, and whose exception nothing read, is one breach of the case, under `task-raised`, a project error, as the exception of a thread is. | asyncio's text on stderr alone: it names no test, and showed in 11 of 20 runs of S8; the test gets `raised`, as under anyio | the record |
| D3 | After the cancel, the check waits at most 100 ms for the tasks to end, as the check of a child does. A task still pending then is named as one that did not end when cancelled. The loop stays open, and the exit of the case's process ends the task. | wait until the time limit: the whole case waits, and the limit is not built | the record |
| D4 | Each task on the loop of the case counts, a fixture's task too. | only the test's own tasks: S6, a fixture's task that never ends, passed with no line | the record |
| D5 | The line names the line of the tester's file that started the task, and its coroutine: `tests/cashews/test_add_prefix.py:92 started a task of warm, which was pending … and is cancelled`. | the coroutine and the line of its `def`: `the case left a task pending (warm at tests/cashews/test_add_prefix.py:15), which is cancelled` | the record |
| D6 | Two checks. ① In the step of the loop where the test returns, the case's task cancels each task that the test started and left pending, before any of them runs again. ② After the undo of the stocks, the end cancels each task still pending. | one check, after the undo: a task of the test that ends in the undo of a stock got no line | the record |
| D7 | The line of a task that check ① cancels says "which was pending when the test returned". The line of a task that check ② cancels says "which was pending at the end of the case". | "at the end of the case" for both | the record |
| D8 | This issue closes through a pull request of its record, as [Does purba see a process that a module's load leaves alive?](https://github.com/kalonji-tools/purba/issues/1784) did. | | this issue |

### What each candidate gave

From [the prototype's `README.md` L20-L33](https://github.com/kalonji-tools/purba/blob/aa8a7f92/proto/693/README.md?plain=1#L20-L33), on a release wheel of `92fda7ba`, on CPython 3.12.15 on Linux:

| scenario | cancel and say nothing | wait for each task | cancel and name |
|---|---|---|---|
| S1 pending, would raise later | passed | `[task-raised]` after the wait | `[task-left-pending]`, cancelled |
| S2 raised, and nothing read it | passed; asyncio's traceback on stderr names no test | `[task-raised]` | `[task-raised]` |
| S4 swallows each cancel | the run hangs | the run hangs | `[task-left-pending]`, did not end when cancelled |
| S5 raises when cancelled | passed; asyncio's traceback on stderr | `[task-raised]` after the wait | `[task-left-pending]`, cancelled, and it raised |
| S6 the task of a fixture, which never ends | passed | the run hangs | `[task-left-pending]`, cancelled |
| S8 the task ends near the end of the test, 20 runs | 20 passed; the traceback on stderr in 11 | 20 `[task-raised]` | 20 project errors: 16 `[task-raised]`, 4 `[task-left-pending]` |

A task that ended, one that the test awaits, and one whose raise the test reads got no line in each mode. 200 async cases that start no task took 703 ms when the end cancels and says nothing, and 689 ms when it cancels and names, the mean of 5 runs each.

From [L50-L60](https://github.com/kalonji-tools/purba/blob/aa8a7f92/proto/693/README.md?plain=1#L50-L60), on a release wheel of `c6170835`, with cashews 7.6.0:

| scenario | one check | two checks |
|---|---|---|
| S12 a task of the test that ends in the undo of a stock | passed | `[task-left-pending]` |
| S13 a task of the test that the undo of a stock stops | passed | `[task-left-pending]` |
| cashews' `test_add_prefix.py`, no seed | 16 passed | 16 passed |
| the same, with a test that starts `cache.set` and never awaits it | 16 passed | 2 `[task-left-pending]` |
| 200 async cases that start no task, mean of 5 runs | 690 ms | 708 ms |

### What the raters scored

Criterion 8, "what the line tells", the mean of three raters, on cashews' `test_add_prefix.py`.

[The first rating](https://github.com/kalonji-tools/purba/issues/1845#issuecomment-8109910781):

| seed | pytest | oxitest | the coroutine and its `def` | the line that started it |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 | 2.00 | 3.67 | 4.67 |
| 2. a test starts a task that raises, and never awaits it | 1.00 | 3.00 | 4.00 | 5.00 |
| 3. a fixture inits a cashews `Memory`, and never closes it | 1.00 | 2.00 | 3.00 | 4.00 |

[The second rating](https://github.com/kalonji-tools/purba/issues/1848#issuecomment-8116862341), where a mean leaves out a "no fault":

| seed | pytest | oxitest | "at the end of the case" | "when the test returned" |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 | 2.00 | 4.00 | 5.00 |
| 2. a test starts `cache.set` in a task, and never awaits it | 1.00 | 1.00 | 3.67 | 4.67 |
| 3. a fixture inits a cashews `Memory`, and never closes it, the same line in both | 1.00 | 2.00 | 4.00 | 4.00 |
