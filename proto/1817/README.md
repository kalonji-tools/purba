# The blind rating of an `async def` test, beside a sync test that runs its own loop. Never merge.

Three raters, each in a fresh context, scored four versions of loguru's `test_coroutine_sink.py`, L1-L134, on the seven criteria.
"sync" runs on a wheel of `ec981eba`, as `main` runs it, and refuses an `async def` test.
"async" runs on a wheel of the prototype at `396b7605`, which runs an `async def` test on a loop of its own for each case ([`ratings/build-wheels.sh`](ratings/build-wheels.sh)).
pytest is the original, and oxitest 4.0.0 is a port.
Each rater seeded each fault alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

In "async" and in oxitest, four tests are `async def`: `test_coroutine_function`, `test_async_callable_sink`, `test_concurrent_execution` and `test_recursive_coroutine`.
The other three stay sync, because each runs a loop of its own, or two loops in turn.
In "sync" and in pytest, all seven are sync, and each runs its coroutine with `asyncio.run` or a loop of its own.

The lines are those of [`ratings/probe.txt`](ratings/probe.txt).

| version | seed 1, `async_writer` prints twice | seed 2, no `await` before `logger.complete()` | seed 3, the shape of the other form |
|---|---|---|---|
| pytest | `assert 'A message\nA message\n' == 'A message\n'`, 6 failed, exit 1 | `assert '' == 'A message\n'`, exit 1 | `async def functions are not natively supported`, exit 1 |
| oxitest | the assert, its message and a left/right diff, 6 failed, exit 1 | `left: ''`, and `async session leaked 1 task(s) (cancelled)`, exit 1 | `ERROR`, `RuntimeError: asyncio.run() cannot be called from a running event loop`, at line 39, exit 1 |
| sync | `expected 'A message\n'`, `reading 'A message\nA message\n'`, 6 failed, exit 1 | `reading ''`, exit 1 | `project error: purba cannot run an async test yet`, exit 4 |
| async | as sync | as sync | `raised: RuntimeError: asyncio.run() cannot be called from a running event loop`, exit 4 |

## The scores

The criterion that [the spec](https://github.com/kalonji-tools/purba/issues/1817) puts first is criterion 3, ease of use.
5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score in the order rater 1 · rater 2 · rater 3 ([`ratings/means.txt`](ratings/means.txt), [`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | sync | async |
|---|--:|--:|--:|--:|
| **3, ease of use (first)** | **4.33** (5 · 4 · 4) | 3.67 (4 · 4 · 3) | 3.67 (4 · 3 · 4) | 3.67 (4 · 3 · 4) |
| 1, readability | 4.33 (5 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.33 (4 · 4 · 5) | 4.00 (4 · 3 · 5) |
| 2, clarity | 3.33 (4 · 3 · 3) | 4.67 (5 · 5 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 4, complexity for the tester | 4.33 (5 · 4 · 4) | 2.67 (3 · 3 · 2) | 3.00 (3 · 3 · 3) | 2.33 (2 · 2 · 3) |
| 5, complexity of the implementation | 3.00 (3 · 3 · 3) | 1.67 (2 · 1 · 2) | 3.00 (4 · 2 · 3) | 2.67 (3 · 2 · 3) |
| 6, minimum working test | 4.67 (5 · 4 · 5) | 4.67 (4 · 5 · 5) | 2.67 (3 · 2 · 3) | 3.33 (3 · 3 · 4) |
| 7, fidelity | the reference | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

The smallest test of criterion 6 took 13, 16 and 16 non-blank lines in "sync", and 13, 13 and 13 in "async" (raters 1, 2 and 3).

## Strong and weak points

- **async.** Strong: a new test awaits its coroutine, with no worker and no `asyncio.run` (raters 1 and 2); both shapes run (rater 3); a refusal names the line and the rule (3 of 3). Weak: seed 3 prints a `RuntimeError` with no line (3 of 3). The one-path rule holds a coroutine that the test awaits, and not the same coroutine under `asyncio.run`, and `FORM.md` does not say so (3 of 3). A task left pending passes with no word (raters 1 and 3). Four tests are `async def` and three are sync, and the file does not say why (raters 1 and 2).
- **sync.** Strong: the test bodies are the original's, in one shape (3 of 3), and the refusal of seed 3 is clear (3 of 3). Weak: the refusal of seed 3 does not name the shape that runs, a nested coroutine under `asyncio.run` (3 of 3); each new test needs a nested worker and `asyncio.run` (3 of 3).
- **sync and async.** Weak: `[patched-name]` refuses `sys.stdout = …` in a test, where `FORM.md` says that `sys.stdout` is free (3 of 3). A failure line names no `file:line` (3 of 3). `FORM.md` names `before` and `skip`, and `purba` has neither (3 of 3).
- **pytest.** Strong: the shortest file, 91 non-blank lines, and both new tests passed on the first run (3 of 3). Weak: `capsys` and the reset come from outside the file (3 of 3); seed 3 points to a plugin (raters 1 and 3); the expected values are computed (raters 2 and 3).
- **oxitest.** Strong: each assert says its intent, and a failure names its line (3 of 3); both type checkers are clean (3 of 3), and catch an unpacked `readouterr()` (raters 1 and 2); its leak line is the only hint of seed 2's missing `await` (3 of 3). Weak: strict mode refused the first try of the new tests (3 of 3); `readouterr()` does not unpack as pytest's does (3 of 3); its native module is 146 MB (3 of 3).

Not scored:

- **The case of criterion 3 is weak.** It passes in all four versions with both `logger.remove()` and `await logger.complete()` deleted (rater 3). Under `asyncio.run` the end of the loop cancels the tasks; in an `async def` test the read comes before the sink's sleep ends.
- **No runner and no type checker flags seed 2's missing `await`** (3 of 3). oxitest's leak line hints at it.
- **loguru's default stderr handler printed into purba's output in passing cases** (rater 2).

## How it ran

| what | where |
|---|---|
| the runner | purba: a wheel of `ec981eba` for "sync", and of the prototype at `396b7605` for "async", each built in a fresh clone ([`ratings/build-wheels.sh`](ratings/build-wheels.sh)) |
| the rules | [`rules/FORM_sync.md`](rules/FORM_sync.md) and [`rules/FORM_async.md`](rules/FORM_async.md): `FORM.md` at `ec981eba`, with L198 changed to what each wheel does; [`ratings/probe-shape.txt`](ratings/probe-shape.txt) shows what each wheel does with an `async def` test and a nested worker under `asyncio.run` |
| the ports | [`ports/`](ports): the format file's ports of [the rating of the nearest name](https://github.com/kalonji-tools/purba/tree/c8f7d91e862f9989987e87ece684ba481c34a3b7/proto/1732/ports), and a port of the coroutine file by a fresh context for each of "sync", "async" and oxitest ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)) |
| the venv | CPython 3.12.15, pytest 9.2.0, loguru 0.8.0, with each purba wheel in a venv of its own; the original and oxitest share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | [`ratings/seed.py`](ratings/seed.py); [`ratings/probe.sh`](ratings/probe.sh) runs each on each version, and [`ratings/probe.txt`](ratings/probe.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh), [`ratings/leakcheck.txt`](ratings/leakcheck.txt); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

Where the rating departs from the spec:

- **The ports of "async" and of oxitest are second ports.** Each first porter kept all seven tests sync, as the original has them, so the two purba versions differed only in their annotations. A second message asked the porter of "async" and the porter of oxitest for `async def` tests wherever the form lets them ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)). The first ports are in [`ports/first/`](ports/first).
- **`FORM.md` names a runner `run.py` and a module `cases.py`.** The prompt of each porter and the `RUN.md` of each purba version name `purba` in their place.
- **The line of seed 3 in "sync" says "yet".** It is the line of `main`, and it hints which version is older.
