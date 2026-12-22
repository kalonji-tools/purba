## Resolved

**Each refusal of a stock names the line of the stock's `class`, of the method's `def` or of its first `yield`, and says what to change. A method that is an `async` generator function is `async and yields`. The line of `stock-left-changed` puts its two fingerprints on two lines under it, labelled `expected` and `reading`. The line of each case that the changed stock blocks keeps `main`'s words. The person picked these words, the version "both", on 2026-12-15.** On criterion 8, the only criterion, "both" holds the top mean on each of the eight seeds, from 4.00 to 5.00. "Where" ties it on seed 1, since the way out changes no line of a changed stock.

The lines of the pick, as the version "both" printed them:

```text
project error: [stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:47
                     expected  [(1, 'test')]
                     reading   [(1, 'other')]
test_update  blocked: test_create (tests/flaskr/test_blog.py:171) left UsersDb changed

App at tests/flaskr/test_blog.py:22 subclasses Samples and Checkpoints: drop one of them
App at tests/flaskr/test_blog.py:22 subclasses Fingerprints, and neither Samples nor Checkpoints: add Samples or Checkpoints
[stock-without-fingerprints] App at tests/flaskr/test_blog.py:22 subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)
App at tests/flaskr/test_blog.py:22 lacks discard of Samples: add def discard(self, value, /)
App.sample at tests/flaskr/test_blog.py:25 is async: make sample a plain def
App.sample yields at tests/flaskr/test_blog.py:38: return the value, and undo it in discard
App.sample at tests/flaskr/test_blog.py:26 is async and yields: make sample a plain def that returns the value
```

The runner of the prototype prints each line in its own layout, and names a case by its name and line, where `main` names it by its id.

5 is best. Each cell is the mean of the three raters, then each rater's score. "Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a case leaves a stock changed | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, `App` also subclasses `Checkpoints` | not scored | not scored | 2.67 (3 · 2 · 3) | 3.00 (3 · 2 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 3 · 5) |
| 3, `App` subclasses `Fingerprints` alone | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 4, `App` subclasses `Samples` alone | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 4.33 (4 · 5 · 4) |
| 5, `App` spells `discard` as `dicard` | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 4.33 (4 · 4 · 5) |
| 6, `App.sample` is `async` | 2.67 (3 · 3 · 2) | 3.00 (3 · 3 · 3) | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 7, `App.sample` yields | not scored | not scored | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 8, `App.sample` is `async` and yields | 2.67 (3 · 3 · 2) | 3.00 (3 · 3 · 3) | 2.33 (3 · 2 · 2) | 2.67 (3 · 2 · 3) | 4.00 (5 · 3 · 4) | 4.67 (5 · 4 · 5) |

A round compares only with itself.

- **The sketch, strong:** each line names the stock, and the method or the base at fault. On seed 1, the line names the case, the line of `restore` and the two fingerprints (3 of 3).
- **The sketch, weak:** no refusal gives a location or says what to change, the two values of seed 1 carry no labels, and seed 8 hides the `yield` until a second run (3 of 3).
- **Where, strong:** each refusal gives the line of the `class`, the `def` or the `yield`, and seed 1 labels its values (3 of 3).
- **Way out, strong:** seed 7 says where the code after the `yield` goes, and seed 8 names both faults (3 of 3).
- **Both, strong:** each refusal gives a location and what to change (3 of 3).
- **pytest and oxitest:** each passes seed 1 with exit 0, and leaves the database changed (3 of 3). On seeds 6 and 8, the first error of pytest names the fixture and the cause, and each of its other 11 tests fails on pytest's own `assert not self._finalizers` (3 of 3). oxitest names `client` and `app`, with no location and a hint that points at an exception that is not there (3 of 3).

Each rater found with `diff` that the four versions differ only in the words of the runner, so each knew which change it scored (3 of 3).

**The person kept the rated words where a version leaves a gap:**

- The way out of seed 4 asks for a `def fingerprint` that the class already has (3 of 3, confirmed by a fresh probe).
- The line of seed 5 names `discard`, and not the misspelled `dicard` (3 of 3).
- "drop one of them" does not say which base to drop (raters 1 and 2).
- `main` refuses a stock at its first fault, and checks a lacked method before a method that yields ([`crates/kit/src/lib.rs` L362](https://github.com/kalonji-tools/purba/blob/8139b2b2/crates/kit/src/lib.rs#L362), [L368](https://github.com/kalonji-tools/purba/blob/8139b2b2/crates/kit/src/lib.rs#L368)). So a port of a pytest fixture that yields, with `discard` deleted, prints only the line of the lacked `discard` (raters 2 and 3, confirmed by a fresh probe). The faults of a case join by `; ` ([`crates/fixtures/src/lib.rs` L250](https://github.com/kalonji-tools/purba/blob/8139b2b2/crates/fixtures/src/lib.rs#L250)).

The pull request of this issue puts each gap in the Downside of the record of a stock's undo, and [How do raters who know nothing of the design score a refusal of a stock that names each of its faults, and a way out that asks only for what the stock lacks?](https://github.com/kalonji-tools/purba/issues/1563) rates them.

Found, and about the prototype, not a form:

- The rules sheet of the prototype says that a stock subclasses `Samples`, `Checkpoints` "or both", and the runner refuses both, as `main` does (confirmed by a fresh probe). Raters 1 and 2 scored seed 2 lower for it. Its table gives `stock-without-fingerprints` to a `Checkpoints` stock alone, and the runner gives it to a `Samples` stock too, as `main` does (3 of 3).
- Each refusal of a stock prints once under each case that takes the stock, 12 times in each run of seeds 2 to 8 (3 of 3).
- No line of seed 1 names the line of the case that changed the stock (rater 3).

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/seed.py) and [the probe](https://github.com/kalonji-tools/purba/blob/09f0fca5/prototypes/1015-form/rating-1551/ratings/redteam.txt) are on the branch `proto/1551-stock-lines` at `09f0fca5`. The ports are those of [the rating of a test with cases that keeps no default](https://github.com/kalonji-tools/purba/tree/09f0fca5/prototypes/1015-form/rating-1457/benchmark).

The pull request of this issue makes `main` print the picked words, checks them in `tests/stock.bats`, and writes them and each gap into the record of a stock's undo.

Assisted-by: Claude:claude-opus-5-5
