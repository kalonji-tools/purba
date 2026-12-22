## Resolved

**Each rater gave the two forms the same score on each of criteria 1 to 7. On criterion 2, which the spec puts first, both hold 4.00, and oxitest holds the top mean, 4.33. The forms differ only on the line of a reset that raises: "before" holds 5.00 on both files, and "top" 2.33.** In "before", `@before(fn)` on a test runs `fn()` at the start of each of its cases, as the 1015 form has it. In "top", a module resets what its import left with one call at its top, and each case starts from a process forked after that import.

The rating is [`proto/1493-reset-at-module-top` at `03fbaaac`](https://github.com/kalonji-tools/purba/tree/03fbaaac/prototypes/1015-form/rating-1493): [the prompt](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/03fbaaac/prototypes/1015-form/rating-1493/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/rater3_scores.md). The second real test is freezegun's `tests/test_configure.py` at `92d61b3f`, whose `setup_function` resets freezegun's config before each test.

A round compares only with itself.

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | before | top |
|---|--:|--:|--:|--:|
| 1. readability | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| **2. clarity** | 3.33 (3 · 3 · 4) | 4.33 (4 · 4 · 5) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 3.33 (4 · 2 · 4) | 2.67 (3 · 2 · 3) | 2.33 (2 · 3 · 2) | 2.33 (2 · 3 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) | 3.33 (3 · 4 · 3) |
| 7. fidelity | reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 8a. the line when loguru's reset raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 2.33 (2 · 2 · 3) |
| 8b. the line when freezegun's reset raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 2.33 (2 · 2 · 3) |

The lines of the two forms when loguru's reset raises, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/redteam.txt):

| before | top |
|---|---|
| `✗ format_message › before … @before(reset_logger) raised RuntimeError: seeded` and `at tests/loguru/test_add_option_format.py:15  raise RuntimeError("seeded")`; each check of the case prints `⊘ blocked: a @before raised`; "5 passed · 20 failed", exit 1 | `! the file is refused: importing it raised RuntimeError: seeded` and `so none of its tests runs`; the file's 20 cases leave the count: "5 cases … 1 file refused", exit 1 |

The seed of freezegun's reset prints the same lines for its file in each form. pytest prints `ERROR at setup of …` with a traceback to the line that raised (3 of 3). oxitest prints `Error in fixture 'reset_logger': seeded`, with no type and no line (3 of 3).

The strong and the weak points, as the raters wrote them:

- **before**: the line of a reset that raises names the hook, the type, the file and line, and the source line (3 of 3). The reset shows on each test (raters 2 and 3). A new test without `@before` runs with no reset, and nothing reports it, and `@before` repeats on each test (raters 1 and 2).
- **top**: a new test needs nothing, as the call at the top covers it (3 of 3). A reset that raises refuses the whole file, with no line and no function, and its cases leave the count (3 of 3). Only a comment, or the fork model of the rules, says that the one call covers each case (raters 1 and 3).
- **both forms**: the runner refuses a computed expected value, so a freezegun case writes the 12 entries of the default list again, in 17 to 19 lines (3 of 3).
- **pytest**: a new case is one line, and the seed's traceback names the line that raised (3 of 3). The reset and `writer` sit in `conftest.py`, out of sight of the test file (3 of 3).
- **oxitest**: the port keeps each original check, and both checkers are clean (3 of 3). A fixture that raises prints no type and no line, and a teardown that raises still exits 0 (3 of 3).

Faults of the runner, not of a form. The runner forks the cases of every module from one process, so a call at the top of one module reaches the cases of a module that loads later (raters 1 and 3). On `main`, [a zygote loads each module once and forks each of its tests](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L34). The runner drops the cases of a refused file from the count. On `main`, a module that fails to load gives one project error, and each of its tests prints as blocked, with no line of the module either ([the probe of `main`, 3](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096)). The runner and `cases.py` still hold `@before` under "top", as the spec said, and each rater saw it (3 of 3). [The README](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/README.md) lists each fault, with the raters who named it.

Unchecked: one porter ported each form, and the two forms' ports differ in more than the reset, in names, layout and annotations. Each rater ran each seed once.

## What comes next

[Does a test keep @before(fn), which runs a function at the start of each of its cases?](https://github.com/kalonji-tools/purba/issues/1484) decides. The two forms score the same on criterion 2, which the spec puts first, and both sit below oxitest's 4.33, so the answer says why it picks either form.

Assisted-by: Claude:claude-opus-5-5
