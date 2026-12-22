## Resolved

**The line of a parameter of a fixture with no default names the line of the fixture's `def` and the default to write. The line of a cycle names the line of each `use(…)` in it, and says to drop one. The line of a fixture or a stock's method that raises as the case builds has the frame that raised under it. The person picked these words, the version "both", on 2026-12-15.** On criterion 8, the only criterion, "both" holds the top mean on seeds 1 to 4: 5.00, 4.67, 4.67 and 4.67. "Where" ties it on seeds 3 and 4, since the way out changes no line of a raise. The lines of a `case(…)` with no name of its own and of two `use(…)` that set one fixture are the same in each version, and keep the words that `main` prints: 4.67 and 5.00.

The lines of the pick, as the version "both" printed them:

```text
the parameter app of client at tests/flaskr/test_blog.py:52 has no default, and the runner cannot see which fixture builds it: give app a default, `app: Flask = use(…)`, or a value

a cycle of fixtures: client → auth (tests/flaskr/test_blog.py:167) → client (tests/flaskr/test_blog.py:70): drop one use(…) of it

project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint'
                     raised in client() at tests/flaskr/test_blog.py:54

project error: App.sample raised KeyError: 'DATABSE'
                     raised in sample() at tests/flaskr/test_blog.py:31
```

The runner of the prototype names itself "the runner" in each of its lines, so `main` says "purba" in its place.

5 is best. Each cell is the mean of the three raters, then each rater's score. "No fault" marks a seed that ran with no fault in that version, or that the spec did not score there.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a parameter of a fixture with no default | 4.00 (4 · 4 · 4) | no fault | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, a cycle of fixtures | 4.00 (4 · 4 · 4) | 2.33 (2 · 3 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 3, a fixture that raises | 5.00 (5 · 5 · 5) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 4, a stock's `sample` that raises | 5.00 (5 · 5 · 5) | 2.67 (2 · 3 · 3) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 5, a `case(…)` with no name of its own | no fault | no fault | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) |
| 6, two `use(…)` that set one fixture | no fault | no fault | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

A round compares only with itself.

- **The sketch, strong:** each line names the fixture or the stock, and its parameter, its method or its exception (3 of 3).
- **The sketch, weak:** no line gives a location on seeds 1 to 4, and no line says what to change on seeds 1 and 2 (3 of 3).
- **Where, strong:** each fixture line gives its location (3 of 3).
- **Way out, strong:** the way out of seed 1 gives the exact shape to write, `app: Flask = use(…)` (3 of 3).
- **Both, strong:** each line of seeds 1 to 4 gives what went wrong and where, and seeds 1 and 2 say what to change (3 of 3).
- **pytest:** a fixture that raises shows its source with `>` at the statement, and Python's "Did you mean" (3 of 3). Each fault prints once for each of 12 tests, about 200 lines (raters 1 and 3).
- **oxitest:** no fixture error gives a file and line, seed 4 prints no exception type, and seed 2 prints the cycle as `auth → client → client` (3 of 3). It finds a fixture by its type, so seed 1 ran with no fault (3 of 3).

Each rater found with `diff` that the four versions differ only in the words of the runner, so each knew which change it scored (3 of 3). pytest and oxitest have no `case(…)`, and the spec scores them on seeds 1 to 4 only, so the table leaves out the stand-ins that some raters scored there on seeds 5 and 6.

**The person kept the rated words where a version leaves a gap:**

- `drop one use(…) of it` does not say which `use(…)` to drop (rater 3). Raters 1 and 2 found that the line of the case's `use(…)` pins it. The pull request of this issue puts it in the Downside of the record of `use`.
- The line of a raise drops the suggestion that Python adds, `Did you mean: 'test_client'?` (raters 1 and 2), which pytest prints. The text of the exception never holds it (confirmed by a fresh probe). `main` prints that text in each line of a raise ([`crates/fixtures/src/lib.rs` L217](https://github.com/kalonji-tools/purba/blob/09765c39/crates/fixtures/src/lib.rs#L217), [L636](https://github.com/kalonji-tools/purba/blob/09765c39/crates/fixtures/src/lib.rs#L636)), also in the line of a test that raised ([`crates/execution/src/lib.rs` L593](https://github.com/kalonji-tools/purba/blob/09765c39/crates/execution/src/lib.rs#L593)). The pull request of this issue puts it in the Downside of the record of a failure's kind, and [How do raters who know nothing of the design score a line that prints an exception with the suggestion that Python adds, such as `Did you mean`?](https://github.com/kalonji-tools/purba/issues/1561) rates it for each line of a raise.

Found, and about the runner of the prototype, not a form:

- Under each raise, the runner prints `random was seeded for this case; …`, 12 times in each run of seeds 3 and 4 (3 of 3, confirmed by a fresh probe).
- A raise counts as refused and as a project error, `12 refused · 12 project errors` (3 of 3, confirmed by a fresh probe).
- Seed 5 prints one line for its four cases, and the count says `4 refused` (raters 1 and 2, confirmed by a fresh probe). Each of those cases also gives a computed `expected`, and the line does not say so (rater 3).

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/seed.py) and [the probe](https://github.com/kalonji-tools/purba/blob/38a980ba/prototypes/1015-form/rating-1548/ratings/redteam.txt) are on the branch `proto/1548-fixture-lines` at `38a980ba`. The ports are those of [the rating of a test with cases that keeps no default](https://github.com/kalonji-tools/purba/tree/38a980ba/prototypes/1015-form/rating-1457/benchmark).

The pull request of this issue makes `main` print the picked words, checks them in `tests/use.bats` and `tests/stock.bats`, and writes them and each gap into the records.

Assisted-by: Claude:claude-opus-5-5
