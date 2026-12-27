# The blind rating of the line of a task that a case left. Never merge.

Three raters, each in a fresh context, scored four versions of cashews' `test_add_prefix.py` at 7.6.0 on criterion 8, "what the line tells", for each of three seeds.
The two purba versions run one port, the port of [the rating of an async fixture](../1829/ports/candidate), and differ only in the words of the line of a task that a case left:

- **A**, words that name the coroutine and the line where it is defined: `the case left a task pending (warm at tests/cashews/test_add_prefix.py:15), which is cancelled`. A wheel of `cee90bd0`.
- **B**, words that name the line that started the task: `tests/cashews/test_add_prefix.py:90 started a task of warm, which was pending at the end of the case and is cancelled`. A wheel of `b8d80349`.

pytest with pytest-asyncio is the original, and oxitest 4.0.0 is a port.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score, rater 1 · rater 2 · rater 3 ([`ratings/means.sh`](ratings/means.sh), [`ratings/means.txt`](ratings/means.txt)).

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 3.67 (4 · 3 · 4) | 4.67 (5 · 4 · 5) |
| 2. a test starts a task that raises, and never awaits it | 1.00 (1 · 1 · 1) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 3. a fixture inits a cashews `Memory` and never closes it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |

Each rater scored B one point above A on each seed.
oxitest refuses seeds 1 and 2 as written, because its strict mode refuses a function at a module's top whose name has no `_`. Each rater scored oxitest on the nearest form it accepts: the helper nested in the test, or named with a leading `_` (3 of 3).

## Strong and weak points

- **pytest.** Strong: none on these seeds (3 of 3). Weak: each seed passes and exits 0; the exception of seed 2 goes to the captured log, which a passing test does not show (3 of 3).
- **oxitest.** Strong: seed 2 shows asyncio's traceback, with the line that raised (raters 2 and 3; rater 1 counts it as mixed, because it names no test). Weak: a box `leaked 1 task(s) (cancelled)` names no test, task or line, and each run exits 0 (3 of 3).
- **A.** Strong: each seed gets a `project error` line under each case it charges, with a tag, and exit 4; seed 2 carries the exception and "nothing awaited it" (3 of 3). Weak: the line it names is the `def` of the coroutine, not the line to change; on seed 3 that line is inside cashews, `cashews/backends/memory.py:58`, so nothing points to the fixture (3 of 3).
- **B.** Strong: each line names the line of the tester's file that started the task, the line to change: the `create_task` of seeds 1 and 2, and `await backend.init()` inside the fixture of seed 3 (3 of 3). Weak: it names neither the fixture nor what to change, such as "close the backend" (3 of 3); a task that raised gets no traceback to its `raise` (raters 1 and 2).

## Found, about the prototype or about `main`, and not about a form of this rating

- **A task that the test leaves can end during the undo of a stock, after the test's checks, and then no line names it** ([`ratings/seedprobe.out`](ratings/seedprobe.out), seed 1a). The task of `cache.set` ran while the stock's `discard` awaited `close()`, so it was done when the end of the case looked for tasks left.
- **A case prints `passed`, then `project error` on the next line** (3 of 3).
- **A run whose only faults are project errors writes no `.purba/failed.q`** (raters 2 and 3), though the port's `NOTES.md` says that the runner writes one. Not checked on `main`.
- **The count of the run does not match `FORM.md`**, which promises `·` between its parts, the seed and the slowest case (rater 1). [The rating of the line of a process that a module's load leaves alive](https://github.com/kalonji-tools/purba/blob/76676845/proto/1838/README.md) found the same.

## How it ran

| what | where |
|---|---|
| the runner | purba: wheels of `cee90bd0` (A) and `b8d80349` (B), each built in a fresh clone ([`ratings/build-wheel.sh`](ratings/build-wheel.sh)), on `proto/693-stray-task`; oxitest: the wheel of `731c2b3f` that [the rating of an async fixture](../1829/ratings/build-oxitest.sh) built |
| the rules | [`rules/FORM_A.md`](rules/FORM_A.md) and [`rules/FORM_B.md`](rules/FORM_B.md): `FORM_candidate.md` of [the rating of an async fixture](../1829/rules/FORM_candidate.md), with a section "Tasks left"; the two differ in one example line |
| the ports | [`../1829/ports/`](../1829/ports): loguru's format file and cashews' file, ported for that rating; A and B run the same purba port |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-asyncio 1.5.0, loguru 0.8.0 and cashews 7.6.0, with each purba wheel in a venv of its own; the original and oxitest share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | in [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md); [`ratings/seedprobe.out`](ratings/seedprobe.out) shows seeds 1 to 3, and 1a, on A and B before the raters ran ([`ratings/seedprobe.sh`](ratings/seedprobe.sh)) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

Where the rating departs from the spec:

- **The seven criteria got no score.** A and B run the same port, as the spec says.
- **oxitest is scored on a form near each of seeds 1 and 2,** because its strict mode refuses the seed as written. Each rater named the form it ran.
