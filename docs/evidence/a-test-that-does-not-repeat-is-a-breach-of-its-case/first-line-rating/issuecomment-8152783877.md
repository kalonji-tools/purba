## Resolved

The words that say where to look help where they name the cause, and cost where they do not. No form reached 5. By name alone, all three raters found `runs-differ` too close to `readings-differ`. The kit, the screens and the scores are on [`proto/1916-run-line-rating` at `d8823219`](https://github.com/kalonji-tools/purba/tree/d8823219/proto/1916). A round compares only with itself.

### Criterion 8, "what the line tells", which comes first

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/means.txt)).

| test, and its cause | `what it saw` | `and where to look` | pytest | oxitest |
|---|---|---|---|---|
| counter, a race | 3.00 (3 3 3) | 4.00 (4 4 4) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| parcel, a `uuid4` | 3.00 (3 3 3) | 4.00 (4 4 4) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| till, a file made once | 3.00 (3 3 3) | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| tickets, an expectation | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| the rater's own | 2.67 (3 2 3) | 3.33 (4 2 4) | 2.00 (2 2 2) | 2.00 (2 2 2) |

### Criterion 9, "what the name tells"

| name | mean (raters 1, 2, 3) | what the raters say |
|---|---|---|
| `not-repeatable` | 3.67 (3 4 4) | It fits the second call. All three first guessed that the test leaves something behind. |
| `runs-differ` | 3.33 (4 3 3) | It says what purba saw, and not what differs. It looks like `readings-differ`. |
| `flaky` | 3.00 (3 3 3) | Known at once. It invites a rerun, or excuses the test. |

### Strong and weak points

- **`what it saw`:** true on each test, and it sent no rater the wrong way. It names no cause and no next step.
- **`and where to look`:** it named the cause of counter, parcel and two of the raters' own tests. On till, none of its three words is the cause, and all three raters say that it cost them.
- **Both forms of purba:** `raises in another` does not name the exception, and under `passed` the other value is missing. All three raters wanted both. All three read "one run" and "another" in two ways, such as two runs of their own.
- **"a draw"** has a second reading for all three, such as a tie or a picture.
- **pytest:** it shows the source of the test and the value. It never says that another run can differ.
- **oxitest:** it is short, with the file and the line. It never says that another run can differ.

### Two things the raters found that no score shows

**purba named the wrong cause more often than [#1915 measured](https://github.com/kalonji-tools/purba/issues/1915#issuecomment-8152125197).** Raters 1 and 3 saw `[readings-differ]` where the cause was a clock. purba runs the test in order, then alone, three times. A clock that turns over every 10 ms can fall into step with that. The table counts rater 3's test ([`order.txt`](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/order/order.txt)).

| wrong cause, of the differences seen | the order of the prototype | each second pair reversed |
|---|---:|---:|
| one job, nothing beside it | 31 of 104 | 0 of 104 |
| eight jobs at once | 24 of 144 | 4 of 123 |

In 80 runs of tickets, where an expectation is the cause, both orders named it each time.

**purba cannot see a cause that is fixed for the life of a process.** Rater 2's test takes the first of a `set` of names. Its outcome changed between runs of purba, and neither form printed a line in 28 runs each ([`rater2.md`](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/ratings/rater2.md)).

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/ratings/rater3.md).
- [The prompt](https://github.com/kalonji-tools/purba/blob/d8823219/proto/1916/RATER_PROMPT.md), [the tests](https://github.com/kalonji-tools/purba/tree/d8823219/proto/1916/seeds) and [the screens](https://github.com/kalonji-tools/purba/tree/d8823219/proto/1916/screens).

### Limits

- The agent wrote the tests and knew the hint. Two of its three words are the causes of counter and parcel, and the clock is the cause that raters 1 and 3 picked.
- The raters are one model with one prompt. The screens name their runners.
- The names in a suppression were judged on paper, because the prototype does not build it.

[What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836) uses these scores. In its grilling, on 2026-12-28, the person picked the name `not-repeatable` and reversed each second pair of the extra runs. A second rating scores a fix for the words: it names the exception and the other value, says "a random value" for "a draw", and gives no hint where the other run raises.

Assisted-by: Claude:claude-opus-5-6
