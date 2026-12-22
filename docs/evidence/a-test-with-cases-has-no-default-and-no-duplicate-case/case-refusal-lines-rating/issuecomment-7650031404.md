## Resolved

**On what the line tells, the criterion that the spec puts first, the form "nested" holds the top mean on both lines, 5.00. The form "flat" scores 4.00 on both. pytest scores 3.00 on the line of a default and 1.00 on the line of a copied case, and oxitest 1.33 and 1.00.** Each rater scored "nested" one above "flat" on both lines. "nested" scores at or above "flat" on each criterion. The person picked "nested".

In "nested", each refusal sits under its test, says the change, and counts each case that it stops as refused:

```
   ! refused: [default-with-cases] test_format has cases, so each case names each input:
       drop the default of writer, `= use(writer)`; give `writer=use(writer)` in format_no_field (line 43)
══ 32 cases: 26 passed · 0 failed · 6 refused · 0 blocked

   ! login_required_create_again refused   tests/flaskr/test_blog.py:94
       [same-inputs] login_required_create_again gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it
```

In "flat", each refusal is one line in the style of `main`, and counts as a project error:

```
tests/loguru/test_add_option_format.py::test_format project error: [default-with-cases] the parameter writer has a default, and each case of a test names each input
══ 26 cases: 26 passed · 0 failed · 0 refused · 0 blocked · 1 project error

tests/flaskr/test_blog.py::test_login_required project error: [same-inputs] the case login_required_create_again at line 94 gives the inputs of the case login_required_create at line 93
```

The rating is [`proto/1467-two-lines` at `2bce92f3`](https://github.com/kalonji-tools/purba/tree/2bce92f3/prototypes/1015-form/rating-1467): [the README](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/README.md), [the prompt](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/2bce92f3/prototypes/1015-form/rating-1457/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score. The seven criteria of the rubric are not scored, because both forms run the same test files.

| criterion | line | pytest | oxitest | nested | flat |
|---|---|--:|--:|--:|--:|
| **8. what the line tells** | a default | 3.00 (3 · 3 · 3) | 1.33 (2 · 1 · 1) | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| **8. what the line tells** | a copied case | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 9. letting a breach pass | a default | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) |
| 9. letting a breach pass | a copied case | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |

The seeded breaches, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/ratings/redteam.txt) before any rater ran:

| the seed | pytest | oxitest | nested and flat |
|---|---|---|---|
| 1. `writer` gets a default, and one case leaves it out | no case can leave out a fixture; each rater's nearest seed failed 5 cases on shared output, and no line named a default | silent, or 5 failures that name no default | refused, exit 1 |
| 2. `path` gets the default `"/create"` | a collection error names the test and `path`, and stops every file, exit 2 | `32 passed`, exit 0 | refused, exit 1 |
| 3. a copy of the case that posts to `/create` | `33 passed`, exit 0 | `33 passed`, exit 0 | refused, exit 1 |

Each rater let a breach of each check pass in both forms with `# purba: suppress[<name>] <reason>`. Each run exited 0 and printed `⚠ suppressed [<name>]` with the reason (3 of 3).

The strong and the weak points, as the raters wrote them:

- **nested**: one run gives the exact edit, the case and its line, and the count says how many cases did not run, `6 refused` (3 of 3). Under a suppression, the warning still says the fix, "drop the default…" or "remove it" (3 of 3).
- **flat**: one line for each breach, with the `file::test` of the test (raters 1 and 3), and the line of a copied case names both cases and both lines (3 of 3). The line of a default names no case, so the fix of seed 1 took a second run (raters 1 and 2). The line leaves the change implicit, and the cases of a refused test leave the count, `26 cases … 1 project error` (3 of 3).
- **both forms**: a suppression covers every case of the test, so a second copy passed under the reason of the first (3 of 3).
- **pytest**: the line of seed 2 names the test and the parameter, but it stops the whole run. Seed 3 passes in silence, and seed 1 shows only its symptoms (3 of 3).
- **oxitest**: no line names a default or a copied case, and seeds 2 and 3 exit 0 (3 of 3).

Faults of the runner, not of a form, which no fresh probe checked: no line of a breach says that its check can be suppressed, or how (3 of 3), which [the rating of the names of the checks of fixtures](https://github.com/kalonji-tools/purba/issues/1461) found too; a suppression with a blank line before the `def` is ignored in silence (rater 3); the line of a suppression that suppresses nothing prints after the last test of the file (rater 2). [The README](https://github.com/kalonji-tools/purba/blob/2bce92f3/prototypes/1015-form/rating-1467/README.md#faults-of-this-runner-and-this-kit-not-of-a-form) lists each.

Unchecked: no rater ran pyright or ty on a seeded copy. The `cases.py` of each form shows its switch, `LINES = "nested"` or `LINES = "flat"`, and each rater saw it.

## What comes next

[Write the records that a test with cases keeps no default, and that selection refuses a case with the inputs of an earlier case](https://github.com/kalonji-tools/purba/issues/1468) writes the words of "nested". On `main`, a test that selection refuses prints one line, `<file>::<test> project error: [<name>] <reasons>` ([the record of a suppression, L30](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L30)). The lines of "nested" sit under the test, and count each case they stop as refused. That issue says where they sit in the report of `main`, and how they count.

Assisted-by: Claude:claude-opus-5-5
