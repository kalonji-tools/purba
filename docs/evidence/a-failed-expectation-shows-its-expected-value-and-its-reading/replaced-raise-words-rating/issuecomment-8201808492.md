## Resolved

On 2026-12-29 the person picked `cleanup rows`, as rated. No wording scored higher on any test. The kit, the screens and the scores are on [`proto/1989-swallowed-words` at `439b6c65`](https://github.com/kalonji-tools/purba/tree/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989). A round compares only with itself.

### Criterion 8, "what the line tells"

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/means.txt)).

| test, and what is wrong | `as now` | `cleanup rows` | `one row` | pytest | oxitest |
|---|---|---|---|---|---|
| till, the code raises, and its cleanup raises because of that | 3.00 (3 3 3) | 4.33 (4 5 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| cellar, a wrong key in the test | 3.00 (3 3 3) | 5.00 (5 5 5) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| van, two faults in the code, and two managers on one line | 2.00 (2 2 2) | 4.67 (4 5 5) | 3.00 (3 3 3) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| kitchen, two cleanups raise | 2.00 (2 2 2) | 4.67 (5 5 4) | 3.00 (3 3 3) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| the rater's own | 2.33 (2 3 2) | 5.00 (5 5 5) | 3.33 (3 4 3) | 1.00 (1 1 1) | 1.00 (1 1 1) |

### Strong and weak points

- **`cleanup rows`:** it names each raise with its message and its place, in the order in which they happened. On van it alone places the second fault of the code (3 of 3). The last row still says "it" after two or three raises. All three raters took it for the last one, which is right. It is the longest, with seven rows on kitchen. On till, its extra rows show only a result of the first raise, and can send the tester to the test (3 of 3).
- **`one row`:** it is true, and it alone says that one raise took the place of the other. It gives no message and no place of the second raise (3 of 3). On kitchen it leaves out the raise between the first and the last (3 of 3). On van it names line 9 twice, for two managers (3 of 3).
- **`as now`:** its last row reads as false on every test (3 of 3), and it never says that a cleanup raised. On van it made each rater suspect that the code under test swallows a raise (3 of 3).
- **pytest and oxitest:** each prints `1 passed` on every test.

Each rater also corrected only the first fault on one test or more, and ran again. Every wording then passed, and the raise of the cleanup stayed hidden. So the first failed run is the only one that can name it.

### Limits

- The agent wrote the wordings and the shared tests.
- The raters are one model with one prompt. The screens name their runners, and rater 1 says that its context held notes on purba.

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/ratings/rater3.md).
- [The prompt](https://github.com/kalonji-tools/purba/blob/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/RATER_PROMPT.md), [the tests](https://github.com/kalonji-tools/purba/tree/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/seeds) and [the screens](https://github.com/kalonji-tools/purba/tree/439b6c653f9a0e030ef093cf9237d57bd5a64ee0/proto/1989/screens).

Assisted-by: Claude:claude-opus-5-6
