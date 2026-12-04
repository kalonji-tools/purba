# The blind rating of the refused line of an expected value that is a bare name. Never merge.

Three raters, each in a fresh context, scored the refused line of an expected value that is a bare name, in two wordings, beside pytest and oxitest.
Each rater ran each version, the three versions of [the 1426 rating](https://github.com/kalonji-tools/purba/tree/b9ec0805/proto/1426/benchmark) unchanged, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The line

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| line | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| an expected value that is a name | add a test that compares to `EXPECTED`, which the module binds to `"a\n"`, and a test that compares to `expected`, which the test binds to `"".join(["a", "\n"])`; run; fix each from its line | 5.00 (5 · 5 · 5) | 4.67 (5 · 4 · 5) | wording 1: **3.00** (3 · 3 · 3)<br>wording 2: **2.00** (2 · 2 · 2) |

The lines of purba, as the raters met them ([`ratings/tasks.txt`](ratings/tasks.txt)):

```text
1  tests/test_add_option_format.py::test_module_name project error: [computed-expected] line 183 compares to the name EXPECTED, and an expected value is a literal
2  tests/test_add_option_format.py::test_module_name project error: [computed-expected] line 183 hides its expected value in EXPECTED, and an expected value is a literal
```

Each rater scored wording 1 above wording 2 (3 of 3). Each called "hides" a metaphor or a false claim of intent, for a name that is bound to a literal a few lines up (3 of 3).

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/tasks.txt`](ratings/tasks.txt)).

- **purba.** Both wordings exit 4 ✓, and each rater fixed both tests from the line alone, by writing `"a\n"` in place of the name (3 of 3). After the fix, the run passes 23 and exits 0 ✓.
- **Neither wording quotes the name.** "the name expected" reads like an adjective (rater 3), and "hides its expected value in expected" repeats itself (rater 1) ✓.
- **purba scores below pytest and oxitest because it refuses the name at all** (raters 1, 2 and 3). The [record of a test's code](../../docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L39) lists such a name under Considered Options, so the refusal is purba's rule, and no wording changes it.
- **After the fix, purba says nothing of the `EXPECTED` and the `expected` that no assert reads any more** (raters 1, 2 and 3) ✓.
- **pytest** passes both tests, and on a wrong value prints the value of the name: `assert 'a\n' == 'b\n'` (raters 1 and 2).
- **oxitest** passes both tests once each assert carries a message (raters 1, 2 and 3). Its strict mode first stopped rater 2's run with `bare-assert line 195`, exit 3, and stopped the probe's run the same way ✓.

## What the round found beyond the two wordings

- **The check keeps its name `computed-expected` for a name that nobody computed** (rater 3). [The spec of #1431](https://github.com/kalonji-tools/purba/issues/1431#issuecomment-7424952227) keeps the name, and says so.

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.33 | 3.00 | 4.00 |
| clarity | 4.00 | 5.00 | 3.67 |
| ease of use | 5.00 | 3.33 | 3.33 |
| complexity for the tester | 3.33 | 2.00 | 3.00 |
| complexity of the implementation | 2.00 | 1.67 | 3.00 |
| smallest test | 5.00 | 4.00 | 5.00 |
| fidelity | reference | 5.00 | 4.00 |

Each rater's own ranking, by its own weighting:

- rater 1: pytest 4.30, oxitest 3.85, purba wording 1 3.45, purba wording 2 3.35
- rater 2: pytest 4.29, oxitest 3.63, purba 3.56, with purba's line as the mean of both wordings
- rater 3: pytest 4.18, oxitest 3.80, purba 3.75 with purba's line as the mean of both wordings; 3.80 with wording 1, 3.70 with wording 2

## Faults of this kit, and lines that a record decides

- **The port's `NOTES.md` quotes "A name bound to a literal also works" and `computes MARKUP_ERROR`** (raters 1, 2 and 3) ✓. The notes come from the 1426 rating unchanged, and this round fixed only `rules/TESTS.md` L25.
- **A registered tag that no test carries fails the run, exit 4** (raters 1 and 2) ✓. [The record of the query](../../docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L140) decides it.
- **A missing raise in the port's `add_error` gives `[second-path]`, exit 4, not a failure** (rater 1). `rules/TESTS.md` names that check for a helper with a line that did not run. No fresh probe checked it.
- purba captures no output, so loguru's default line printed (raters 1 and 3). No fresh probe checked it.
- oxitest's `NOTES.md` says that pyright is clean, and pyright reports 2 errors in `test_internals.py` (raters 1 and 3). No fresh probe checked it.
- oxitest exits 0 when a fixture's teardown raises (raters 1, 2 and 3). No fresh probe checked it.

## How it ran

| what | where |
|---|---|
| purba | `250b8110` on this branch: `main` at `1b039bf1`, with the refused line of a bare name in two wordings, `PURBA_WORDS=1\|2`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules), the sheets of the 1426 rating with `TESTS.md` L25 fixed |
| the versions | [`benchmark/`](benchmark), the three versions and their `CHECKERS.txt.gz` of the 1426 rating, unchanged |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/tasks.txt`](ratings/tasks.txt), each version under criterion 8 before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
