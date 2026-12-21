# The blind rating of the line of a module's suppression in a module with no test. Never merge.

Three raters, each in a fresh context, scored the line of an unused module's suppression in a module with no test, in two wordings, beside pytest and oxitest.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).
The purba port keeps dateutil's test as one test under `# purba: suppress[assert-before-expectation] …`, so a rater has a suppression to copy as a file-wide form.

**A round compares only with itself.**

## The line

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| line | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| a file-wide form in a file with no test | make `tests/test_wrapped.py` with the file-wide form of what the test carries, `import os`, and no test; run; fix it from the line | 3.33 (4 · 3 · 3) | 1.00 (1 · 1 · 1) | wording 1: **4.00** (4 · 4 · 4)<br>wording 2: **5.00** (5 · 5 · 5) |

The lines of purba, as the raters met them ([`ratings/tasks.txt`](ratings/tasks.txt)):

```text
1  tests/test_wrapped.py project error: line 1 suppresses assert-before-expectation, which no test of the module breaks
2  tests/test_wrapped.py project error: line 1 suppresses assert-before-expectation in a module with no test
```

Each rater scored wording 2 above wording 1. Each said that wording 1 leads a reader to look for a test of the module, and that wording 2 names the cause (3 of 3).

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/tasks.txt`](ratings/tasks.txt)).

- **purba.** Both wordings exit 4, and each rater fixed the file from the line alone, by deleting line 1 (3 of 3). After the delete, the run exits 0 ✓.
- **Wording 1 is also the line of a module whose test does not break the check** (rater 3) ✓. Under wording 2, such a module keeps wording 1, and only a module with no test gets wording 2 ✓.
- **pytest** runs `pytestmark = pytest.mark.smoke` in a file with no test, says nothing, and exits 0 ✓.
- **oxitest** has no file-wide mark. It runs `pytestmark = oxi.mark.smoke` and each other name the raters tried with no word, and exits 0 ✓. No rater found a form to fix (3 of 3).

## What the round found that no line decides

- **`rules/TESTS.md` L25 says "A name bound to a literal also works", and purba refuses such a name** (the porter, raters 2 and 3) ✓. The record lists that rule under its [Considered Options](../../docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md), so the sheet is wrong, and purba is right. The sheet came from the 1352 rating unchanged.
- **The refusal of such a name says that the test computes it: `[computed-expected] line 6 computes EXPECTED, and an expected value is a literal`** (raters 2 and 3) ✓. `EXPECTED` is bound to `"a"`.
- **A run whose only fault is a project error of a file prints no rerun line, and exits 4** (rater 3) ✓.

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.33 | 3.00 | 4.00 |
| clarity | 4.00 | 5.00 | 3.33 |
| ease of use | 4.33 | 3.67 | 3.33 |
| complexity for the tester | 3.33 | 2.00 | 3.00 |
| complexity of the implementation | 2.00 | 2.00 | 3.00 |
| smallest test | 5.00 | 4.00 | 4.67 |
| fidelity | reference | 5.00 | 4.00 |

Each rater's own ranking, by its own weighting:

- rater 1: pytest 4.00, oxitest 3.60, purba wording 2 3.60, purba wording 1 3.50; it broke the tie toward oxitest on clarity
- rater 2: pytest 52, purba 46.5, oxitest 41, of 65, with purba's line as the mean of both wordings
- rater 3: pytest 3.95, oxitest 3.65, purba 3.60, with purba's line as the mean of both wordings

## Faults of this wheel and this kit, not of a form

No fresh probe checked these.

- purba captures no output, so loguru's default line printed in each smallest test (raters 1, 2 and 3).
- The port's `add_error` helper catches each `Exception`, so a missing raise reads `reading None (NoneType)` (raters 1, 2 and 3).
- oxitest's `NOTES.md`, from the 1341 rating, says that pyright is clean, and pyright reports 2 errors in `test_internals.py` (rater 2).
- oxitest exits 0 when a fixture's teardown raises (raters 2 and 3).

## How it ran

| what | where |
|---|---|
| purba | `44d74ea7` on this branch: `main` at `fd088f24`, with the line of a module's suppression in a module with no test in two wordings, `PURBA_WORDS=1\|2`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules), unchanged from the 1374 rating |
| the ports | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); it passes 21 cases, with 1 suppressed, and `tag(smoke)` picks 1 |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1374 rating |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/tasks.txt`](ratings/tasks.txt), each version under criterion 8 before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
