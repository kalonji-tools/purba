## Resolved

The longer fix scored highest, or level with the short one, on each test. On a file that the act can make only once, it reached 5 from all three raters. The kit, the screens and the scores are on [`proto/1918-line-fixes` at `badbd333`](https://github.com/kalonji-tools/purba/tree/badbd333/proto/1918). A round compares only with itself.

### Criterion 8, "what the line tells"

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/badbd333/proto/1918/means.txt)).

| test, and its cause | `as rated` | `short fix` | `full fix` | pytest | oxitest |
|---|---|---|---|---|---|
| counter, a race | 3.00 (3 3 3) | 4.00 (4 4 4) | 4.00 (4 4 4) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| parcel, a `uuid4` | 3.00 (3 3 3) | 4.00 (4 4 4) | 4.00 (4 4 4) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| till, a file made once | 2.00 (2 2 2) | 3.00 (3 3 3) | 5.00 (5 5 5) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| guests, a count in a file | 2.00 (2 2 2) | 3.00 (3 3 3) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| tickets, an expectation | 3.33 (3 4 3) | 3.33 (3 4 3) | 3.33 (3 4 3) | 1.33 (2 1 1) | 1.33 (2 1 1) |
| the rater's own | 2.33 (3 2 2) | 2.67 (4 2 2) | 2.67 (4 2 2) | 2.00 (2 2 2) | 2.00 (2 2 2) |

### Strong and weak points

- **`as rated`:** it says that the outcome is not stable. Under `passed` it hides the other value. On till and guests, none of its three words is the cause.
- **`short fix`:** it gives the order of the two runs and the other value. On till it stops at the name of the exception. On guests its hint leaves out the cause.
- **`full fix`:** on till, the path and `raised in __init__() at shop/till.py:12` end the search. On guests its hint names the cause, last of four. On counter or parcel, that fourth cause was one more false lead for all three raters.
- **The three forms of purba:** all three raters say that `project error` can mean a broken setup, or does not say whether the test or the code is at fault.
- **pytest and oxitest:** each shows the line and both values of a failure, and neither says that another run can differ.

### Limits

- Raters 2 and 3 wrote a test on the order of a `set` of strings. That order is fixed for the life of a process, so no form of purba printed a line for it.
- The agent wrote the tests and the fixes, and knew what the first raters asked for. Rater 2 says that its context held notes on purba.
- The raters are one model with one prompt. The screens name their runners.

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/badbd333/proto/1918/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/badbd333/proto/1918/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/badbd333/proto/1918/ratings/rater3.md).
- [The prompt](https://github.com/kalonji-tools/purba/blob/badbd333/proto/1918/RATER_PROMPT.md), [the tests](https://github.com/kalonji-tools/purba/tree/badbd333/proto/1918/seeds) and [the screens](https://github.com/kalonji-tools/purba/tree/badbd333/proto/1918/screens).

On 2026-12-28, in the grilling of [What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836), the person picked `full fix`. Its spec holds the words.

Assisted-by: Claude:claude-opus-5-6
