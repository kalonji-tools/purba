## Resolved

On 2026-12-29 the person picked `one row per fact`, as rated. No layout scored higher on any test. `with place` is level with it on orders, menu, shelf and guests, and on menu all three are level. The kit, the screens and the scores are on [`proto/1981-swallowed-layouts` at `7e560081`](https://github.com/kalonji-tools/purba/tree/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981). A round compares only with itself.

### Criterion 8, "what the line tells"

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/means.txt)).

| test, and what is wrong | `as rated` | `with place` | `one row per fact` | pytest | oxitest |
|---|---|---|---|---|---|
| orders, the code raises | 4.00 (4 4 4) | 5.00 (5 5 5) | 5.00 (5 5 5) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| menu, a wrong key in the test | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| shelf, the shop's own `__exit__` swallows | 3.00 (3 3 3) | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| guests, one more expectation fails | 4.00 (4 4 4) | 5.00 (5 5 5) | 5.00 (5 5 5) | 2.33 (2 2 3) | 2.00 (2 2 2) |
| cart, a wrong attribute in the code | 4.00 (4 4 4) | 4.67 (5 4 5) | 5.00 (5 5 5) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| the rater's own | 3.00 (3 3 3) | 4.00 (4 4 4) | 4.67 (5 5 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |

### Strong and weak points

- **`one row per fact`:** it holds the exception, its place and the `with` in the order in which they happened, and no screen wrapped. Raters 1 and 3 say that `the with at line 9`, right after `at shop/orders.py:19`, can read as line 9 of that file. It means the test's file.
- **`with place`:** it holds the same facts. Its sentence passes 120 columns on shelf, cart and the raters' own tests. On the raters' own tests it breaks inside a word. The place stands after the `with`, away from its exception (raters 2 and 3).
- **`as rated`:** it names no place, so each rater had to search `shop/`. It wraps where `with place` wraps.
- **pytest and oxitest:** each prints `1 passed` on every test but guests. On guests, neither says that the first assert raised.

### Weak points of all three layouts

- On shelf, no layout says that the `with` is the shelf's own `__exit__`, and not a `suppress` (3 of 3).
- On menu, no layout says that the test's own line raised, or which keys the dict holds (3 of 3).

### Limits

- The agent wrote the layouts and the shared tests, and knew what the first raters asked for.
- Raters 1 and 2 each wrote a test whose raise lies in a second module, where a missing place costs the most.
- The raters are one model with one prompt. The screens name their runners, and rater 1 says that its context held notes on purba.

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/ratings/rater3.md).
- [The prompt](https://github.com/kalonji-tools/purba/blob/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/RATER_PROMPT.md), [the tests](https://github.com/kalonji-tools/purba/tree/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/seeds) and [the screens](https://github.com/kalonji-tools/purba/tree/7e560081fe2eba1ef2ae0bd07e7a670b5e3c30dd/proto/1981/screens).

The words "at line 9" stay as they are, because `main` names a line of the test without its file elsewhere too, as in [`the with at line 3 swallowed a raise, and line 4 did not run`](https://github.com/kalonji-tools/purba/blob/e197d6288677d5f511bb7f39291448e20d0b0a43/crates/execution/src/order.rs#L1540).

Assisted-by: Claude:claude-opus-5-6
