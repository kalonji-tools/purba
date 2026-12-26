# The blind rating of an async fixture, and of the lines where sync code meets async code. Never merge.

Three raters, each in a fresh context, scored three versions of cashews' `test_add_prefix.py` at 7.6.0 on the seven criteria, and on criterion 8, "what the line tells", for each of six seeds.
"candidate" runs on a wheel of this branch at `bb0ca348`: the prototype of `proto/1828-async-details` at `033f656c`, with the words of the candidate and with the async test, the hold of the task and the one-path rule on, with no switch ([`ratings/build-wheel.sh`](ratings/build-wheel.sh)).
pytest is the original, with pytest-asyncio 1.5.0 in auto mode, and oxitest 4.0.0 is a port.

**A round compares only with itself.**

## The scores

5 is best; on criteria 4 and 5, 5 is the simplest. Each cell is the mean of the three raters, then each rater's score, rater 1 · rater 2 · rater 3 ([`ratings/means.sh`](ratings/means.sh), [`ratings/means.txt`](ratings/means.txt)).

| criterion | pytest | oxitest | candidate |
|---|--:|--:|--:|
| **3. ease of use (first)** | **4.33** (4 · 4 · 5) | 3.33 (3 · 4 · 3) | 2.00 (2 · 2 · 2) |
| 1. readability | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) |
| 2. clarity | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 1.33 (2 · 1 · 1) |
| 5. complexity of the implementation | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) |
| 7. fidelity | reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

| criterion 8, by seed | pytest | oxitest | candidate |
|---|--:|--:|--:|
| 1. `asyncio.run` in `cache` | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |
| 2. `run_until_complete` in a test | 3.67 (4 · 3 · 4) | 3.67 (4 · 3 · 4) | 5.00 (5 · 5 · 5) |
| 3. a test loses `async` | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.67 (5 · 4 · 5) |
| 4. a sync `cache` returns a coroutine | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |
| 5. the backend as an async generator | no fault (3 of 3) | no fault (3 of 3) | 4.00 (4 · 4 · 4) |
| 6. a sync test takes only `target` | no fault (3 of 3) | 4.33 (4 · 5 · 4) | 4.67 (5 · 4 · 5) |

## Strong and weak points

- **pytest.** Strong: both new tests of criterion 3 passed on the first run, and both type checkers report nothing in the cashews files (3 of 3); the smallest test is 2 lines, on both backends (3 of 3). Weak: seeds 3 and 4 report the symptom, `Called 0 times` and `'coroutine' object has no attribute 'add_middleware'`, and not the cause (3 of 3); seed 1 prints about 1,300 lines (3 of 3); a "never awaited" warning lands under another test (3 of 3). pytest-asyncio runs an async fixture for a sync test, so seed 6 passes (3 of 3).
- **oxitest.** Strong: each test body and check is the original's, `ANY` included (3 of 3); both type checkers are clean, through an alias that only the checkers see (3 of 3). Weak: each test carries `@_backends`, `@oxi.arrange("_add_prefix")` and an unused `backend: str` (3 of 3); the line of a fixture error names no line of the file, and prints its hint twice (3 of 3); seed 4 meets another rule, because the port made `target` async (raters 2 and 3).
- **candidate.** Strong: the line of each seed names the file and line, the fixture or test, and what to change (3 of 3). Weak: a test with two or more checks fails at the end of a replay, `purba cannot await RawBackend.discard at the end of a replay`, so each rater folded its checks into one tuple (3 of 3); a transactional case that did not set the stock in each fixture that takes it ran on the memory backend, with no line about it (3 of 3); the type stub knows no async code, so pyright reports 35 errors and ty 19 on the port that passes (3 of 3); 16 `case(…)` blocks fill the file, 145 non-blank lines (3 of 3). Seed 5's line names the path as `the fixture of cache through cache → target` (rater 3), and a fixture error counts as `blocked` (raters 1 and 2).

## Found, about the prototype or about `main`, and not about a form of this rating

- **An async undo in a replay** fails, and the case prints `passed` and a project error (3 of 3). [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) removes the cause. It also forced the port's one change of a check: `value=ANY` became `"value"`, since `ANY` needs a second check ([`ports/candidate/NOTES.md`](ports/candidate/NOTES.md)).
- **The error of that replay names the helper's frame, `task.py:109`** (3 of 3).
- **The type stub `purba.pyi` holds no async test, fixture or stock** (3 of 3).
- **A stock set by a case in one fixture, and left to its default in another, gives two backends** (3 of 3). That is the form of a stock and of `use(…)` on `main`, sync or async (a judgement; no probe ran on `main`).
- **Each case names each input,** by a check that `FORM.md` does not name, `[default-with-cases]` ([`ports/candidate/NOTES.md`](ports/candidate/NOTES.md)).
- **cashews' `add_prefix` lowercases a key that it gets by position, and does not prefix it** (rater 1, read, not run).

## How it ran

| what | where |
|---|---|
| the runner | purba: a wheel of `bb0ca348`, built in a fresh clone ([`ratings/build-wheel.sh`](ratings/build-wheel.sh)); oxitest: a wheel of `731c2b3f`, built in a fresh clone by purba's maturin ([`ratings/build-oxitest.sh`](ratings/build-oxitest.sh)) |
| the rules | [`rules/FORM_candidate.md`](rules/FORM_candidate.md): `FORM_async.md` of [the rating of an `async def` test at `d2536997`](https://github.com/kalonji-tools/purba/blob/d2536997/proto/1817/rules/FORM_async.md), with a section "Async code" |
| the ports | [`ports/`](ports): the format file's ports of [the rating of the nearest name](https://github.com/kalonji-tools/purba/tree/c8f7d91e862f9989987e87ece684ba481c34a3b7/proto/1732/ports), and a port of the cashews file by a fresh context for each of "candidate" and oxitest ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-asyncio 1.5.0, loguru 0.8.0 and cashews 7.6.0, with the purba wheel in a venv of its own; the original and oxitest share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | [`ratings/seed.py`](ratings/seed.py); [`ratings/probe.sh`](ratings/probe.sh) runs each on each version, and [`ratings/probe.txt`](ratings/probe.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh), [`ratings/leakcheck.txt`](ratings/leakcheck.txt); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

Where the rating departs from the spec, or from what a porter wrote:

- **The helper of the task compiles as `task.py`, no longer `proto_1781.py`** (`bb0ca348`). The porter of "candidate" saw the old name in an error. Line 29 of its `NOTES.md` now says `task.py:109`, the name that the raters' wheel prints.
- **The original's `pytest.ini` keeps only `asyncio_mode = auto`.** It drops cashews' `addopts = --disable-pytest-warnings -vv --showlocals`, `testpaths` and `markers`. pytest-asyncio's warning that `asyncio_default_fixture_loop_scope` is unset prints with either file.
- **The port of "candidate" gets cashews' `LICENSE.cashews`,** as the ports of pytest and oxitest hold.
- **The oxitest wheel in the archived checkout's `target/wheels/` is an editable build,** whose `oxitest.pth` names the checkout. The raters' wheel holds its own files.
- **`FORM.md` names a runner `run.py` and a module `cases.py`.** The prompt of each porter and the `RUN.md` of "candidate" name `purba` in their place.
