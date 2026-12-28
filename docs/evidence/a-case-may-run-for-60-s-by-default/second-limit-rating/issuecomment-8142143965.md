## Findings of the blind rating

Three new raters scored each screen and each value, each in a fresh context and with the forms under shuffled letters. They got [this prompt](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/RATER_PROMPT.md?plain=1). The [README](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/README.md?plain=1) says what each form changes. A round compares only with itself.

### Criterion 8, "what the line tells", which comes first

The mean, with the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/means.txt)). A score in bold is on a screen where the fix prints something else than `as picked`.

| form | a test that waits | a test that must be killed | a load | the end of a module | the rater's own two hangs |
|---|---|---|---|---|---|
| `as picked` | 3.33 (3 3 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | 3.00 (3 3 3) | 3.00 (3 3 3) |
| `why killed` | 3.33 (3 3 4) | **4.00** (4 4 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | **4.00** (4 4 4) |
| `test's line` | **4.00** (4 4 4) | **3.33** (3 4 3) | **4.33** (4 4 5) | 3.00 (3 3 3) | **3.33** (3 4 3) |
| `each call` | **4.00** (4 4 4) | **4.33** (4 5 4) | **4.33** (4 4 5) | 3.00 (3 3 3) | **4.67** (4 5 5) |
| `exit` | 3.33 (3 3 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | **4.00** (4 4 4) | 3.00 (3 3 3) |
| `setting` | **3.33** (3 3 4) | **3.00** (3 3 3) | **3.00** (3 3 3) | **3.00** (3 3 3) | **3.00** (3 3 3) |
| pytest | 5.00 (5 5 5) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| oxitest | 2.00 (2 2 2) | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) | 2.00 (2 2 2) |

### Criterion 9, "what the key tells"

| `number` | `with its unit` | pytest's `timeout` | oxitest's `timeout` |
|---|---|---|---|
| 3.00 (3 3 3) | **4.00** (4 4 4) | 3.00 (3 3 3) | 3.00 (3 3 3) |

### What the raters name

- **`why killed`** is the only line that gives the reason, and it told them that the code swallows the stop (3 of 3). It does not say where that `except` is: the row under it still shows the innermost call (3 of 3).
- **`each call`** shows the function that never ends, or the one that swallows the stop (3 of 3). It does not say that the innermost call comes first (raters 2 and 3), and it gives no reason for the kill (3 of 3).
- **`test's line`** reads as if the test calls the innermost function itself, when calls are left out between them (3 of 3). It helps most on a load, where it prints the same as `each call`.
- **`exit`** says when it hung, and it led them to the `atexit` function (3 of 3). It can sound like a fault of Python itself (rater 3).
- **`setting`** can be the name of a setting, or `timed out` said twice (3 of 3).
- **`with its unit`** leaves nothing to guess about the value (3 of 3). `60s` in two places and `"60 s"` in others are two spellings (3 of 3). They leave open whether a bare `60` works (raters 1 and 2), and whether `2 min` works (rater 2).

**In each form of purba:**

- `project error` can mislead: it does not hint at a time limit (rater 1), it can be an error in the project's settings (rater 2), and it does not say whose error it is (rater 3). And `left Stock unchecked` has two readings or does not say what to do (3 of 3). Both are words of `main`.
- No screen says how to raise the limit (raters 1 and 2).
- In a loop that never sleeps, the innermost line changes from run to run (raters 1 and 2).

### Limits

- **No rater saw two fixes together.** Each fix changes another part of the screen, so I expect no clash. That is a judgement.
- Raters 1 and 2 say that their context held notes of the purba project. The index of those notes named the picks of [the first rating](https://github.com/kalonji-tools/purba/issues/1900), and no form of this one.
- The values were judged on paper, because no runner reads them yet.
- The agent wrote the tests, and no real suite is ported.
- The raters are one model with one prompt. Their agreement is not the agreement of three people.

The scores and the words of each rater: [rater 1](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/ratings/rater1.md?plain=1), [rater 2](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/ratings/rater2.md?plain=1), [rater 3](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/ratings/rater3.md?plain=1). The tests: [`seeds/`](https://github.com/kalonji-tools/purba/tree/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1900/seeds) and [`ported/`](https://github.com/kalonji-tools/purba/tree/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1900/ported).
