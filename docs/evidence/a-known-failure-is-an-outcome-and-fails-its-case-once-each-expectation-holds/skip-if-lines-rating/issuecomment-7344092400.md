## Resolved

The rating is on [`proto/rating-skip-if-refusals` at `84f7fa81`](https://github.com/kalonji-tools/purba/tree/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386), which is never merged. It was built from `main` at `1d64c3a7`. [`ratings/README.md`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/README.md) holds the report.

**A round compares only with itself.**

5 is best. Each cell is the mean of three raters, then each rater's score.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| 8. a reason from a name | **5.00** (5 · 5 · 5) | 4.67 (5 · 5 · 4) | 2.00 (2 · 2 · 2) |
| 9. `skip_if` twice | **5.00** (5 · 5 · 5) | 4.67 (5 · 5 · 4) | 2.67 (2 · 3 · 3) |
| 10. a condition that is no `bool` | 2.00 (2 · 2 · 2) | 4.00 (5 · 4 · 3) | **4.33** (4 · 5 · 4) |

```text
8   the reason of skip_if is no string literal with text, such as "needs a POSIX pipe"
9   skip_if stands twice on the test; join the conditions with or, under one reason
10  TypeError: the condition of skip_if is a NoneType, not a bool
```

- **pytest and oxitest print no line for criteria 8 and 9.** Each accepts the form, and the test runs.
- **Each rater fixed each of purba's three lines from the line alone (9 of 9).** Criteria 8 and 9 scored the refusal: the fix of 8 leaves `REASON` unused, and the fix of 9 merges two reasons into one, which no longer says which condition fired (3 of 3).
- **Criterion 10.** pytest runs a string condition as code: `CI=true` prints `NameError: name 'true' is not defined`. oxitest reads the value as true or false, and prints nothing. purba prints the same line with `CI` and without it ([`ratings/probes/tasks.txt`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/probes/tasks.txt)).
- **Criteria 1 to 7.** Each rater ranked oxitest above purba overall. Rater 3 scored them level, 3.51 · 3.51, and broke the tie on fidelity.

**The person chose the top score of each criterion:**

- **8. A reason from a name runs.** `@purba.skip_if(cond, REASON)` is no project error, as in pytest. Selection no longer reads the reason: execution takes it when the module loads, with the condition. This overturns D2 of [How does a tester switch a test off with its reason, and what does the run show for it?](https://github.com/kalonji-tools/purba/issues/1019#issuecomment-6917084829), and the rule of the map that selection takes only literals, for the reason of `skip_if`.
- **9. `skip_if` twice fits.** The first condition that is true gives its reason, the second option of Q3 of [the spec](https://github.com/kalonji-tools/purba/issues/1385#issuecomment-7339311473).
- **10. The line of a condition that is no `bool` stays:** `TypeError: the condition of skip_if is a NoneType, not a bool`.

**Found, not rated:**
- No line of `skip_if` names its line number (rater 3).
- A condition that is no `bool` blocks each test of its file (raters 1 and 2).

| what | link |
|---|---|
| the exact prompt | [`ratings/RATER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/RATER_PROMPT.md), with each change from the prompt of the 1341 rating |
| each rater's scores | [rater 1](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/rater2_scores.md), [rater 3](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/rater3_scores.md) |
| the letters | [`ratings/KEY.txt`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/KEY.txt) |
| the ported tests | [`benchmark/`](https://github.com/kalonji-tools/purba/tree/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/benchmark): loguru's `test_filesink_watch.py` (a `skipif` on the platform) and `test_template_strings.py` (a `skipif` on Python's version), each cut to one test, by two fresh porters ([`ratings/PORTER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/PORTER_PROMPT.md)); `test_add_option_format.py` is the port of the 1383 rating |
| the rules | [`rules/`](https://github.com/kalonji-tools/purba/tree/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/rules), with `SKIP_IF.md` |
| the wheel | [`5495fceb`](https://github.com/kalonji-tools/purba/commit/5495fcebf5c37cb6714a31f3b3c2f4fc02a2d2f2): `1d64c3a7`, with the prototype of the 1383 rating and the three lines |

**Faults of the kit:**
- Each porter's `NOTES.md` counts only the two tests that it ported, beside an `OUTPUT.txt` of 22 cases (3 of 3 raters).
- The oxitest porter's notes cite a `run-output.txt` that left its folder: it is [`ratings/porter_oxitest_run.txt`](https://github.com/kalonji-tools/purba/blob/84f7fa81f7ceac4691e9cdcd7999d940c99fef61/proto/1386/ratings/porter_oxitest_run.txt).
- The kit's commits skip the repository's hooks: the copied tests and scripts break its line length and shell style.

The person decides, and the rating does not.

Assisted-by: Claude:claude-opus-5-5
