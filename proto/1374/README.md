# The blind rating of the line of a suppression that reaches no test. Never merge.

Three raters, each in a fresh context, scored the line of an unused suppression that reaches no test, in two wordings, beside pytest and oxitest.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).
The purba port keeps dateutil's test as one test under `# purba: suppress[assert-before-expectation] …`, so it holds a real test that suppresses a check.

**A round compares only with itself.**

## The two lines

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| line | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| a test defined twice | paste a copy of the test, with what stands above its `def`, under the same name; run; fix it from the line | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | wording 1: **3.33** (4 · 3 · 3)<br>wording 2: **4.67** (5 · 5 · 4) |
| a file-wide form of what one test carries | add the file's form of the test's suppression, or of its mark, and keep the test's own; run; fix it from the line | 4.67 (5 · 5 · 4) | 1.00 (1 · 1 · 1) | wording 1: **2.33** (2 · 3 · 2)<br>wording 2: **4.33** (5 · 4 · 4) |

The lines of purba, as the raters met them ([`ratings/probes/tasks.txt`](ratings/probes/tasks.txt)):

```text
1  tests/test_internals.py project error: line 33 suppresses assert-before-expectation for no test
2  tests/test_internals.py project error: line 33 suppresses assert-before-expectation, which line 5 already suppresses for test_YMD_could_be_day
1  tests/test_internals.py project error: line 1 suppresses assert-before-expectation for no test
2  tests/test_internals.py project error: line 1 suppresses assert-before-expectation, which each test of the module suppresses itself
```

Each rater scored wording 2 above wording 1 on both lines. Each rater called "for no test" false, since line 33 stands above a `def` and the module holds a test (3 of 3).

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt)).

- **A test defined twice.** purba refuses the test with `[name-bound-again] line 34 binds test_YMD_could_be_day again`, runs neither copy, and exits 4 (3 of 3) ✓. A rename of the copy alone gives `22 cases: 22 passed; 2 suppressed`, exit 0 ✓. Under wording 1, raters 2 and 3 also deleted line 33, as the line reads, and met a new error: `[assert-before-expectation] line 37`, exit 4 ✓. pytest and oxitest say nothing and exit 0 ✓, and run only the second copy (3 of 3).
- **A file-wide form.** purba prints the line and exits 4, though each test passed (3 of 3) ✓. Under wording 2, deleting the test's own suppression gives `21 cases: 21 passed; 1 suppressed`, exit 0 (rater 1) ✓. Under wording 1, each rater deleted line 1, which undoes the file-wide form. pytest takes `pytestmark = pytest.mark.smoke` (3 of 3). oxitest runs `pytestmark = oxi.mark.smoke` with no word, exit 0 ✓, and no rater found a file-wide mark in it (3 of 3).

## What the round found that no line decides

- **A test defined twice with one tag above each `def` prints `the tag "smoke" stands twice on the test`** (3 of 3) ✓. Each `def` carries the tag once. The suppressions of the same two `def`s give no such fault: the second reaches no test.
- **A raise that the port expects and that does not happen prints `raised: UnboundLocalError`, exit 4, and not `failed`** (3 of 3). The rules give no form to expect a raise (the porter).
- **`name-bound-again` has no words in `rules/`, and `SUPPRESSIONS.md` lists it as one that a tester can suppress** (rater 1, and the porter).

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.00 | 4.00 | 3.00 |
| clarity | 3.67 | 5.00 | 3.00 |
| ease of use | 4.33 | 4.00 | 3.00 |
| complexity for the tester | 3.33 | 2.00 | 3.00 |
| complexity of the implementation | 2.33 | 1.67 | 3.00 |
| smallest test | 5.00 | 4.00 | 5.00 |
| fidelity | reference | 4.33 | 3.33 |

Each rater's own ranking, by its own weighting:

- rater 1: purba wording 2 3.75, pytest 3.53, purba wording 1 3.25, oxitest 3.20
- rater 2: pytest 3.80, purba wording 2 3.48, oxitest 3.10, purba wording 1 3.10
- rater 3: pytest 3.59, purba wording 2 3.30, oxitest 3.25, purba wording 1 3.00

Each rater ranked purba with wording 2 above oxitest. Raters 2 and 3 ranked purba with wording 1 at or below oxitest, and rater 1 above it.

## Faults of this wheel and this kit, not of a form

No fresh probe checked these.

- purba captures no output, so loguru's default line printed in each smallest test (raters 2 and 3).
- A failed check of a regex prints `expected is not None / reading None`, and not the text it searched (rater 1).
- The port resets the logger before each test only, since the rules give no teardown (raters 1 and 2).
- oxitest's `NOTES.md`, from the 1341 rating, says that pyright is clean, and pyright reports 2 errors in `test_internals.py` (raters 1 and 3).
- oxitest exits 0 when `-E` picks no test (3 of 3).

## How it ran

| what | where |
|---|---|
| purba | `82b18441` on this branch: `main` at `7c4b019d`, with the line of a suppression that reaches no test in two wordings, `PURBA_WORDS=1\|2`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules): `TESTS.md`, `QUERY.md` and `TAGS.md` of the 1352 rating, and `SUPPRESSIONS.md`, new in this round, from [the record of suppressions](../../docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) |
| the ports | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); it passes 21 cases, with 1 suppressed, and `tag(smoke)` picks 1 |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1352 rating |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt), each version under criteria 8 and 9 before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
