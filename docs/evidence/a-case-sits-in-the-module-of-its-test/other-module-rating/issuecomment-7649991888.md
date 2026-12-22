## Resolved

**The two forms score the same on criteria 1, 2, 4, 5, 6 and 7. On ease of use, "any" holds 4.00 and "one" 3.00: in "one", each rater had to move the test that starts from a stage into the module of that stage. On the lines, "one" holds 5.00 for a case of a test of another module, 5.00 for a test that takes a stage of another module, and 4.67 for a case of a fixture. "any" holds 2.33 and 3.67 on the first and the third, and runs the second as written.** In "one", each stage that a test takes, and each case of a test, sits in the module of that test. In "any", a test may take a stage of another module, as the 1015 form has it.

The rating is [`proto/1470-pipeline-in-one-module` at `8165f03a`](https://github.com/kalonji-tools/purba/tree/8165f03a/prototypes/1015-form/rating-1470): [the prompt](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/8165f03a/prototypes/1015-form/rating-1470/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/ratings/rater3_scores.md). The second real test is openfisca-survey-manager's `test_add_survey_to_collection.py` at `022e72f765`, whose test reads the file that the test of `test_write_parquet.py` writes.

A round compares only with itself.

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the raters who scored it, then each rater's score. A rater wrote n/a where a version ran a seed as written and reported nothing wrong.

| criterion | pytest | oxitest | one | any |
|---|--:|--:|--:|--:|
| 1. readability | 4.33 (4 · 4 · 5) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 2. clarity | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 2.33 (3 · 2 · 2) | 2.33 (3 · 2 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 3.33 (3 · 3 · 4) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) |
| 7. fidelity | reference | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 8a. the line of a case of a test of another module | 2.00 (2 · n/a · 2) | 1.00 (1 · n/a · 1) | 5.00 (5 · 5 · 5) | 2.33 (3 · 2 · 2) |
| 8b. the line of a test that takes a stage of another module | n/a (3 of 3) | n/a (3 of 3) | 5.00 (5 · 5 · 5) | n/a (3 of 3) |
| 8c. the line of a case of a fixture | 3.00 (3 · 3 · 3) | 1.00 (1 · n/a · 1) | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) |

The lines of the two forms, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/ratings/redteam.txt):

| the seed | one | any |
|---|---|---|
| (a) a case of loguru's `test_format` in a new file | `[case-of-another-module] format_question is a case of test_format, a test of tests/loguru/test_add_option_format.py: a case sits in the module of its test, so move it beside test_format`, exit 1 | ``format_question at line 4 is a case of test_format, which is no test of this file: a test is a function named `test…` ``, exit 1 |
| (b) a test in a new file that starts from the writing stage | `[stage-of-another-module] it takes one_file_per_entity, a stage of tests/openfisca/test_write_parquet.py, as location: a pipeline sits in one module, so move test_household_rows into tests/openfisca/test_write_parquet.py, beside one_file_per_entity`, exit 1 | the test passes, and the stage runs once in its own file and once in each file that takes it: 25 cases for 23 written, exit 0 |
| (c) a case whose first argument is a fixture | ``writer_case is a case of writer, a fixture: a case is of a test, a function named `test…`; to set an input of the fixture writer, …``, exit 1 | ``writer_case at line 157 is a case of writer, which is no test of this file: …; to set an input of the fixture writer, …``, exit 1 |

pytest has no direct way to write (a) or (c). The second file of (b) alone fails with `FileNotFoundError` on a fresh install, and passes on the file that an earlier run left (3 of 3, confirmed). oxitest drops (a) and (c) in silence, with exit 0 (3 of 3).

The strong and the weak points, as the raters wrote them:

- **one**: each refusal line names the check, the place and the change to make (3 of 3). A test that starts from a stage cannot sit in a second file, so the task of criterion 3 could not be done as written, and the port joins the two original openfisca files into one (3 of 3).
- **any**: the port keeps the two original files, and a test in a second file starts from the stage (3 of 3). The stage runs again, and is counted again, in each file that imports it, and ty cannot resolve that import (3 of 3). The line of (a) says that a test is a function named `test…`, of a test that is one, and gives no change to make (3 of 3); its rules sheet does not list that refusal (raters 2 and 3).
- **pytest**: the shortest files and the most familiar names (3 of 3). The two files depend on each other through the string of a node id (3 of 3).
- **oxitest**: both checkers are clean, and each assert states its intent (3 of 3). It drops (a) and (c) in silence, and a shared value arrives as a proxy that pandas rejects (3 of 3).

Faults of the runner, not of a form. The runner charged its own `fork()` warning, after pyarrow started a thread, to a case. [`aa0cad30`](https://github.com/kalonji-tools/purba/commit/aa0cad30) fixed it before the raters began, and "any" still prints what the runner at `7d7d4d03` prints ([the probe](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/runs/probes-1470_same.txt)). The runner's own process still prints that warning into the report (3 of 3). A stage that fails only the watch of the tree does not block a later stage, though the rules say that a failed stage blocks it (rater 3); the runner at `7d7d4d03` does the same (confirmed). [The README](https://github.com/kalonji-tools/purba/blob/8165f03a/prototypes/1015-form/rating-1470/README.md) lists each fault, with the raters who named it.

Unchecked: one porter ported each form, and each rater ran each seed once. Raters 1 and 3 scored a version that dropped a seed in silence, or stopped at collection, where rater 2 wrote n/a. This round ran pytest 8.4.2, because openfisca-core needs a pytest below 9.

## What comes next

[May a case of a test sit in a module other than the module of its test?](https://github.com/kalonji-tools/purba/issues/1466) decides. The two forms score the same on six criteria, so its answer weighs the cost on ease of use against the lines.

Assisted-by: Claude:claude-opus-5-5
