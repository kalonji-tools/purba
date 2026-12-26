## Resolved

**Three blind raters scored the candidate's async fixture and its lines on cashews' `test_add_prefix.py`, beside pytest and oxitest. On criterion 3, which the spec puts first, the candidate scores 2.00, below oxitest's 3.33 and pytest's 4.33. On criterion 8, "what the line tells", the candidate's line gets the top mean on each of the six seeds. [On which loop and in which task does purba run an async test and an async fixture?](https://github.com/kalonji-tools/purba/issues/1781) decides the forms and the lines.**

"candidate" runs on a wheel of `bb0ca348`: the prototype of `proto/1828-async-details` at `033f656c`, with the lines ① to ⑥ of the spec, and with the async test, the hold of the task and the one-path rule on, with no switch.

The rating is [`proto/1829-async-fixture-rating` at `a9ebee08`](https://github.com/kalonji-tools/purba/tree/a9ebee08/proto/1829): [the README](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/README.md), [the rules](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/rules/FORM_candidate.md), [the ports](https://github.com/kalonji-tools/purba/tree/a9ebee08/proto/1829/ports), [the probe of the seeds](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/probe.txt), [the prompt](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/RATER_PROMPT.md), [the means](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/means.txt), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/rater3_scores.md).

| criterion | pytest | oxitest | candidate |
|---|--:|--:|--:|
| **3, ease of use (first)** | **4.33** (4 · 4 · 5) | 3.33 (3 · 4 · 3) | 2.00 (2 · 2 · 2) |
| 1, readability | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) |
| 2, clarity | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 1.33 (2 · 1 · 1) |
| 5, complexity of the implementation | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

| criterion 8, by seed | pytest | oxitest | candidate |
|---|--:|--:|--:|
| 1, `asyncio.run` in `cache` | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |
| 2, `run_until_complete` in a test | 3.67 (4 · 3 · 4) | 3.67 (4 · 3 · 4) | 5.00 (5 · 5 · 5) |
| 3, a test loses `async` | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.67 (5 · 4 · 5) |
| 4, a sync `cache` gives a coroutine | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |
| 5, the backend as an async generator | no fault | no fault | 4.00 (4 · 4 · 4) |
| 6, a sync test names only `target` | no fault | 4.33 (4 · 5 · 4) | 4.67 (5 · 4 · 5) |

Each cell is the mean of the three raters, then each rater's score. 5 is best; on criteria 4 and 5, 5 is simplest. "no fault" means that the form runs the seed, so no line shows (3 of 3).

**A round compares only with itself.**

**What the score of criterion 3 holds.** The case of criterion 3 has three checks. In "candidate", a case with two or more checks runs a replay, and a replay ends inside the test, so it cannot await the async undo of a stock. So the case printed `passed` and a project error, and each rater folded the checks into one tuple (3 of 3). [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) removes that cause. The other weak points of "candidate" below come from the forms of a case and of `use(…)`, from the type stub, and from the frame of the helper (a judgement). [The record of a blind rating, L79-L80](https://github.com/kalonji-tools/purba/blob/ed8820ae/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L79-L80) asks the answer that picks a form below the top mean of criterion 3 to say why.

**Strong and weak points.**

- **candidate.** Strong: the line of each seed names the file and line, the fixture or test, and what to change (3 of 3). Weak:
  - a test with two or more checks fails at the end of a replay, as above (3 of 3);
  - a transactional case that did not set the stock in each fixture that names it ran on the memory backend, and no line named the wiring (3 of 3);
  - the type stub holds no async code, so pyright reports 35 errors in the cashews file of the port that passes (3 of 3), and ty 19 (raters 1 and 3);
  - 16 `case(…)` blocks fill the file: 145 non-blank lines, against 36 + 47 in the original's test file and conftest (3 of 3);
  - the error of the replay names the frame of the helper, `task.py:109` (3 of 3).
- **oxitest.** Strong: each test body and check is the original's, `ANY` included, and both type checkers are clean, through an alias that only the checkers see (3 of 3). Weak: each test carries two decorators and an unused `backend: str` (3 of 3); the line of a fixture error names no line of the file, and prints its hint twice (3 of 3); seed 4 meets another rule, because the port made `target` async (raters 2 and 3).
- **pytest.** Strong: both new tests of criterion 3 passed on the first run, and the smallest test is 2 lines on both backends (3 of 3). Weak: seeds 3 and 4 report the symptom, `Called 0 times` and `'coroutine' object has no attribute 'add_middleware'`, and not the cause (3 of 3); seed 1 prints about 1,300 lines (3 of 3); a "never awaited" warning lands under another test (3 of 3).

**Departures from the spec.**

- The helper of the task compiles as `task.py`, no longer `proto_1781.py` ([`bb0ca348`](https://github.com/kalonji-tools/purba/commit/bb0ca348)). The porter of "candidate" saw the old name in an error. Line 29 of its `NOTES.md` now names `task.py:109`, which the raters' wheel prints. Its port also gets cashews' `LICENSE.cashews`, as the port of oxitest holds.
- The original's `pytest.ini` keeps only `asyncio_mode = auto`. It drops cashews' `addopts = --disable-pytest-warnings -vv --showlocals`, `testpaths` and `markers` ([`pytest.ini` L2-L7](https://github.com/Krukov/cashews/blob/82fde6510b366bc283c31e48b5e85cf9a4d905d8/pytest.ini#L2-L7)).
- The oxitest wheel in the archived checkout is an editable build, which names its folder. The raters' wheel is built from `731c2b3f` in a fresh clone ([`build-oxitest.sh`](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/build-oxitest.sh)).
- `FORM.md` names a runner `run.py` and a module `cases.py`. The prompt of each porter and the `RUN.md` of "candidate" name `purba` in their place.
