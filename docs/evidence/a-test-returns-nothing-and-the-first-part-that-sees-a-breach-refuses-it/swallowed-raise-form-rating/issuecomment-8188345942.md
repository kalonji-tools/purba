## Resolved

`fail the case` scored highest on each test, level with `give the raise back` on orders and on the raters' own tests. The kit, the screens and the scores are on [`proto/1979-swallowed-lines` at `685519ad`](https://github.com/kalonji-tools/purba/tree/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979). A round compares only with itself.

### Criterion 8, "what the line tells"

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/means.txt)).

| test, and what is wrong | `fail the case` | `refuse the with` | `give the raise back` | pytest | oxitest |
|---|---|---|---|---|---|
| orders, the code raises | 4.00 (4 4 4) | 2.00 (2 2 2) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| menu, a wrong key in the test | 5.00 (5 5 5) | 2.67 (3 2 3) | 3.00 (3 3 3) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| shelf, the shop's own `__exit__` swallows | 4.00 (4 4 4) | 2.33 (2 2 3) | 3.33 (3 4 3) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| guests, one more expectation fails | 4.67 (4 5 5) | 2.00 (2 2 2) | 3.00 (3 3 3) | 2.67 (2 3 3) | 2.67 (2 3 3) |
| the rater's own | 4.00 (4 4 4) | 2.00 (2 2 2) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |

### Strong and weak points

- **`fail the case`:** one line holds the assert, the exception and the `with`. On guests it is the only form that shows both faults. It names no place of the raise, and all three raters had to search `shop/` for it. Raters 1 and 3 say that the long line breaks inside a word at 120 columns.
- **`refuse the with`:** it says that the check did not happen, and gives both lines of the test. It names no exception, so each rater says that the tester must edit the test and run again. All three say that `project error` does not say whether the test or the code is at fault.
- **`give the raise back`:** `raised in waiting() at shop/orders.py:19` is the shortest way to the code. It never names the `with`, and each rater saw the same screen with the `with` taken out. On menu it gives no place and no assert.
- **pytest and oxitest:** each prints `1 passed` on every test but guests. On guests, neither says that the first assert raised.

### Limits

- The agent wrote the forms and the four shared tests.
- The raters are one model with one prompt. The screens name their runners.

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/ratings/rater3.md).
- [The prompt](https://github.com/kalonji-tools/purba/blob/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/RATER_PROMPT.md), [the tests](https://github.com/kalonji-tools/purba/tree/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/seeds) and [the screens](https://github.com/kalonji-tools/purba/tree/685519ad2570cb7b0877729be565d224f0b2373a/proto/1979/screens).

On 2026-12-29 the person dropped `refuse the with` and `give the raise back`, and agreed to rate two layouts of `fail the case` that also name the place.

Assisted-by: Claude:claude-opus-5-6
