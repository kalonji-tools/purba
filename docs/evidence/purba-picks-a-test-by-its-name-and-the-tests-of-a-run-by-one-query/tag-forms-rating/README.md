# The blind rating of a tag in a comment beside a tag on the decorator. Never merge.

Three raters, each in a fresh context, scored four versions: pytest's original, oxitest, purba with `@purba.tag("smoke")`, and purba with `# purba: tag[smoke]`.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The tag

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | the task | pytest | oxitest | decorator | comment |
|---|---|--:|--:|--:|--:|
| 8. put a tag on a test | `slow` on a test, registered, run by it | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | **4.00** (4 · 4 · 4) |
| 9. two tags on one test | `slow` beside `smoke`, run by both, by one and not the other | 5.00 (5 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 10. a misspelled tag | `smkoe` on the test, run all, fix from the line | 2.67 (3 · 3 · 2) | 2.67 (3 · 2 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 11. a misspelled form | `tga` for `tag`, `mrak` for `mark`, run all, fix from the line | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (5 · 4 · 3) |
| 12. what a type checker sees | ty and pyright on the tag, then on the word as a number | 2.67 (3 · 3 · 2) | 2.67 (3 · 3 · 2) | **4.00** (4 · 4 · 4) | 1.00 (1 · 1 · 1) |

The sum of criteria 8 to 12, per rater: the decorator 20 · 20 · 20, the comment 19 · 18 · 17. Each rater scored the decorator higher on the tag.

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt)).

- **Put a tag on a test.** The decorator needs `import purba` beside the tag and the table's line; the comment needs only the comment and the line (3 of 3). Without the import, each test of the file is blocked, since the module does not load: `24 cases: 4 passed, 20 blocked` (3 of 3) ✓.
- **Two tags on one test.** Each form stacks one line for each tag (3 of 3). It took 4 lines in each, since each port split the dateutil test into 4 tests (3 of 3).
- **A misspelled tag.** Both forms print `[tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?`, and block only that test (3 of 3) ✓. pytest runs the test with a warning, and oxitest stops the run with a hint to register `smkoe` (3 of 3).
- **A misspelled form.** The comment's line names the right form, `a tag reads # purba: tag[<word>]`, and blocks only that test (3 of 3) ✓. A misspelled prefix, such as `# pruba: tag[smoke]`, drops the tag in silence: each test passes, and `tag(smoke)` picks 3 of 4 (3 of 3) ✓. Rater 3 scored the comment 3 for that. The decorator prints `[foreign-decorator] the decorator purba.tga is not purba's`, and its file does not load, so each test of the file is blocked (3 of 3) ✓. ty and pyright flag `purba.tga` before the run (raters 2 and 3).
- **What a type checker sees.** ty and pyright flag `@purba.tag(1)` against the stub (3 of 3) ✓. Neither sees a comment, and `# purba: tag[1]` gives `All checks passed!` (3 of 3) ✓.

## What the round found that no criterion decides

- **A blank line between a tag comment and its `def` blocks each test of the file** (raters 1 and 2) ✓.
- **A malformed `# purba:` comment blocks its test in a run of all, and not in a run by the tag.** `purba 'tag(smoke)'` then runs 3 of 4, exit 0 (rater 3) ✓.
- **A new tag before the table holds it gets `did you mean "smoke"?`, and no word on the table** (3 of 3) ✓.
- **The line of a malformed comment names `# purba: suppress[<check>] <reason>`, which no rules sheet of the round holds** (raters 1 and 3).

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | decorator | comment |
|---|--:|--:|--:|--:|
| readability | 4.00 | 3.00 | 3.00 | 4.00 |
| clarity | 3.67 | 4.67 | 3.67 | 4.67 |
| ease of use | 5.00 | 3.67 | 2.67 | 2.67 |
| complexity for the tester | 3.33 | 2.00 | 3.00 | 3.00 |
| complexity of the implementation | 2.00 | 1.00 | 3.00 | 3.33 |
| smallest test | 5.00 | 4.00 | 4.67 | 4.67 |
| fidelity | reference | 5.00 | 4.00 | 4.00 |

The two ports of purba come from two porters: the decorator's is the port of the 1341 rating, and the comment's is new. Readability and clarity differ by the port, not by the form: the decorator's port names its cases `test_format_a` to `_f` and checks `re.search(…) is not None`, and the comment's port names each case and checks `str(error) == "…"` (3 of 3).

Each rater's own ranking, by its own weighting: rater 1 pytest 81.8, comment 72.8, oxitest 71.2, decorator 70.0; rater 2 pytest 4.06, comment 3.80, decorator 3.65, oxitest 3.50; rater 3 pytest 77, comment 73, decorator 70, oxitest 69.
Each ranked the comment above the decorator, and readability and clarity carry that lead.

## Faults of this wheel and this kit, not of a form

- The wheel reads both forms, so each port's rules sheet alone set its form (rater 2) ✓.
- The two ports come from two porters, as above.
- The `NOTES.md` of each port of purba names a file of its run that the folder does not hold (raters 2 and 3).
- pyright reports one error for each call of the ports' `make_writer`, 30 at the start, so a new error hides in the list (3 of 3).
- purba does not capture output, so loguru's default line printed in each smallest test (3 of 3).

## How it ran

| what | where |
|---|---|
| purba | `68d1a47d` on this branch: the pull request of the tag at `6e220ffb`, and the comment `# purba: tag[<word>]`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules): `TESTS.md` and `QUERY.md`, not rated; [`rules-decorator/TAGS.md`](rules-decorator/TAGS.md) and [`rules-comment/TAGS.md`](rules-comment/TAGS.md) |
| the ports | [`benchmark/purba-decorator/`](benchmark/purba-decorator), the port of the 1341 rating; [`benchmark/purba-comment/`](benchmark/purba-comment), by a fresh context that read only `rules/`, `rules-comment/TAGS.md` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); each passes 24 cases, and `tag(smoke)` picks 4 |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1341 rating |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt), each version under criteria 10 to 12 before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
