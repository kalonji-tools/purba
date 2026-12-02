# The blind rating of a known failure in a comment beside a known failure on the decorator. Never merge.

Three raters, each in a fresh context, scored four versions: pytest's original with `@pytest.mark.xfail(strict=True)`, oxitest with `@oxi.mark.xfail(reason=…, strict=True)`, purba with `@purba.known_failure("…")`, and purba with `# purba: known_failure[…]`.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_extraneous_numerical_content`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The known failure

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | the task | pytest | oxitest | decorator | comment |
|---|---|--:|--:|--:|--:|
| 8. mark a known failure | break `test_progressive_format`, mark it, run all | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.33 (5 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 9. the bug is fixed | make the dateutil assert hold, leave the mark, run all | 3.33 (3 · 3 · 4) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 10. a misspelled form | swap two letters of the mark's name, run all, fix from the line | 3.67 (4 · 3 · 4) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 11. a known failure and a skip | a skip whose condition holds, beside the mark | 2.67 (2 · 3 · 3) | 1.67 (1 · 2 · 2) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

The sum of criteria 8 to 11, per rater: the decorator 19 · 18 · 18, the comment 20 · 20 · 20. Each rater scored the comment higher.

**Criterion 12, apart from the sum.** A type checker reads a call and no comment, so only a call can score on it.

| criterion | the task | pytest | oxitest | decorator | comment |
|---|---|--:|--:|--:|--:|
| 12. what a type checker sees | ty and pyright on the mark, then on the reason as a number | 3.67 (4 · 3 · 4) | 1.00 (1 · 1 · 1) | **5.00** (5 · 5 · 5) | 1.67 (2 · 1 · 2) |

With criterion 12 in the sum: the decorator 24 · 23 · 23, the comment 22 · 21 · 22.

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/probes/tasks.txt`](ratings/probes/tasks.txt), before the raters; [`ratings/redteam.txt`](ratings/redteam.txt), after).

- **Mark a known failure.** The comment needs one line; the decorator needs the mark and `import purba` (3 of 3). Without the import, each test of the file is blocked: `21 cases: 1 known failure, 20 blocked` (raters 2 and 3) ✓. Each form prints `known failure: progressive format drops a character` and counts `2 known failures`, exit 0 (3 of 3). oxitest prints only `x`, with no name and no reason, and pytest needs `strict=True` from memory (3 of 3).
- **The bug is fixed.** Both forms print `failed: a known failure passed, so remove its mark`, exit 1, and that line was enough (3 of 3) ✓. pytest prints `[XPASS(strict)]` with no next step; oxitest prints `X` and `1 xpassed`, with no name (3 of 3).
- **A misspelled form.** The comment's line names the right form, `a known failure # purba: known_failure[<reason>]`, and blocks only that test (3 of 3) ✓. A misspelled prefix, `# pubra:`, gets `did you mean # purba: known_failure[…]?` (rater 3) ✓. The decorator prints `[foreign-decorator] the decorator purba.known_fialure is not purba's`, which does not name the right spelling (3 of 3) ✓; ty and pyright flag it before the run (3 of 3).
- **A known failure and a skip.** Both forms print `the test carries skip_if and known_failure, and a test takes one switch`, and the test does not run (3 of 3) ✓. pytest and oxitest skip it and judge no pair (3 of 3).
- **What a type checker sees.** ty and pyright flag `@purba.known_failure(1)` against the stub (3 of 3) ✓. Neither sees a comment, and `# purba: known_failure[1]` runs as `known failure: 1` (3 of 3) ✓.

## What the round found that no criterion decides

- **A blank line between a known failure comment and its `def` blocks each test of the file:** `line 13 marks a known failure above no test` (rater 1) ✓.
- **With the comment, a test's two switches take two forms:** a comment for a known failure, and `import purba` with a decorator for a skip (rater 1).
- **Removing the decorator leaves `import purba` unused** (rater 1).
- **The line of a misspelled comment names a tag and a suppression,** which no rules sheet of the round holds (rater 1).

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | decorator | comment |
|---|--:|--:|--:|--:|
| readability | 4.00 | 3.00 | 3.00 | 3.00 |
| clarity | 3.67 | 4.00 | 4.00 | 4.00 |
| ease of use | 5.00 | 3.67 | 3.00 | 3.00 |
| complexity for the tester | 3.00 | 2.00 | 3.33 | 3.00 |
| complexity of the implementation | 2.00 | 2.00 | 3.00 | 3.00 |
| smallest test | 5.00 | 4.00 | 5.00 | 5.00 |
| fidelity | reference | 5.00 | 4.00 | 4.00 |

Both ports of purba share one port of loguru's file, the comment port of [the 1347 rating](https://github.com/kalonji-tools/purba/tree/f3c6769a/proto/1347/benchmark/purba-comment), so criteria 1 to 7 differ by the form alone.

Each rater's own ranking, by its own weighting: rater 1 the decorator and the comment tie on criteria 1 to 11, and criterion 12 breaks the tie for the decorator; rater 2 the comment 4.09, the decorator 3.91, and the decorator 4.00 against 3.83 with criterion 12 at equal weight; rater 3 the comment 41, the decorator 39, with criterion 12 a tiebreaker only.

## Faults of this wheel and this kit, not of a form

- The wheel reads both forms, so each port's rules sheet alone set its form.
- `rules/TESTS.md` says "A name bound to a literal also works", and the wheel refuses it: `[computed-expected] … computes expected` (3 of 3, and both porters).
- pyright reports 26 errors on each port of purba, from `make_writer`, so a new error hides in the list (3 of 3).
- purba does not capture output, so loguru's default line printed in each smallest test (3 of 3).
- The port of the dateutil test to oxitest is not a fresh porter's: the author of this kit wrote it, beside the 1347 port of loguru's file.
- `purba.skip_if` in this wheel replaces the test with a function that raises, and dispatch reads that raise as `skipped`.

## How it ran

| what | where |
|---|---|
| purba | `a23020a1` on this branch: `main` at `1d64c3a7`, with both forms of a known failure and `skip_if`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules): `TESTS.md` and `QUERY.md`, not rated; [`rules-decorator/SWITCHES.md`](rules-decorator/SWITCHES.md) and [`rules-comment/SWITCHES.md`](rules-comment/SWITCHES.md) |
| the ports | [`benchmark/purba-decorator/`](benchmark/purba-decorator) and [`benchmark/purba-comment/`](benchmark/purba-comment): the dateutil test by two fresh porters, one for each form, that read only `rules/`, their `SWITCHES.md` and the original ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/porter_runs/`](ratings/porter_runs)); the two differ only in the mark; each runs `21 cases: 20 passed, 1 known failure` |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
