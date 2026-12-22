## Resolved

**On clarity, the criterion that the spec puts first, oxitest holds the top mean, 5.00. "stay", in which a test with cases keeps its defaults, scores 4.33, "none" 4.00, and pytest 3.67.** "stay" scores at or above "none" on each criterion. Only rater 1 scored the two forms apart on clarity. It named the untyped `writer` of the port of "none", which its porter wrote after `writer: Any` failed each case in the runner.

The rating is [`proto/case-and-fixtures` at `1b614296`](https://github.com/kalonji-tools/purba/tree/1b614296/prototypes/1015-form/rating-1457): [the prompt](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/1b614296/prototypes/1015-form/rating-1457/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | stay | none |
|---|--:|--:|--:|--:|
| 1. readability | 4.33 (5 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| **2. clarity** | 3.67 (4 · 3 · 4) | **5.00** (5 · 5 · 5) | 4.33 (5 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 4.00 (4 · 4 · 4) | 2.67 (2 · 3 · 3) | 5.00 (5 · 5 · 5) | 3.67 (4 · 4 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |
| 7. fidelity | reference | 5.00 (5 · 5 · 5) | 4.33 (5 · 4 · 4) | 4.33 (5 · 4 · 4) |

The seeded failures, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/redteam.txt):

| the seed | stay | none |
|---|---|---|
| a case leaves out an input that a fixture fills | the case passes, exit 0, and neither checker says anything | `gives no 'writer', an input of test_format with no default`, exit 1; pyright and ty each flag the line |
| a case leaves out `expected` | `gives no 'expected'`, exit 1; both checkers flag the line | the same |

The strong and the weak points, as the raters wrote them:

- **stay**: a case line shows only what varies, and both checkers report 0 errors (3 of 3). A case that leaves out a fixture input passes in silence, by design (3 of 3). The `inputs` line of a failure leaves out what a default fills (raters 2 and 3).
- **none**: the runner and both checkers each catch a case that leaves out an input, and only that case is refused (3 of 3). `writer=use(writer)` stands 20 times in loguru, and the untyped `writer` leaves 11 pyright errors (3 of 3).
- **pytest**: the shortest files (3 of 3). Neither checker sees a row that leaves out a value, and one collection error stops every file (3 of 3).
- **oxitest**: each assert states its intent, and the port is the most faithful (3 of 3). `Fixture[T]` gives 26 pyright errors, and strict mode aborts the whole run for one assert with no message (3 of 3).

Faults of the runner, not of a form, which no fresh probe checked: the tree watch counts Python's bytecode cache, so both ports import `flaskr.auth` and `flaskr.blog` at the top; an input annotated `Any` fails each case; an annotation of a type imported only under `TYPE_CHECKING` turns off the runner's type check of an input; a check that acts is accepted. [The README](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/README.md) lists each, with the raters who named it.

Unchecked: one porter ported each form, so a porter's choice, such as the untyped `writer`, rides in the scores of its form.

## What comes next

[Does a test with cases keep the defaults of its inputs, or does each case name every input?](https://github.com/kalonji-tools/purba/issues/1451) decides. Both forms sit below the top mean on clarity, so its answer says why it picks either.

Assisted-by: Claude:claude-opus-5-5
