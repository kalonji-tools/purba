## Findings of the first round

"says why" scored best on what the line tells, in each seed. Each rater scored the name `file-changed-in-tree` highest. Two raters found a hole in the advice of the line, and a probe confirms it. So the person agreed on 2026-12-28 to a second round.

The kit, the reports and the scores are on [`proto/1939-tree-line-rating` at `9030ed5a`](https://github.com/kalonji-tools/purba/tree/9030ed5a/proto/1939). Each rater got [the same prompt](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/RATER_PROMPT.md), in a fresh context, with letters in place of the forms ([`KEY.txt`](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/KEY.txt)). The lines of purba are written, and the screens of pytest and oxitest are real.

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/means.txt)). A round compares only with itself.

| criterion 8, what the line tells | a test appends | a child process appends | a test removes |
|---|---|---|---|
| says why | 4.00 (4 4 4) | 4.00 (4 4 4) | 3.33 (3 4 3) |
| short | 3.33 (3 4 3) | 3.33 (3 4 3) | 2.33 (2 3 2) |
| names only | 3.00 (3 3 3) | 3.00 (3 3 3) | 2.00 (2 2 2) |
| pytest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| oxitest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |

One case at a time, the line of the case that removed a file scored 4.00 (4 4 4), and pytest and oxitest 1.00 each.

| criterion 9, what the name tells | |
|---|---|
| `file-changed-in-tree` | 4.00 (4 4 4) |
| `file-left-in-tree` | 3.00 (3 3 3) |
| `tree-changed` | 3.00 (3 3 3) |

### What the raters found

- **"short" reads as the cure** (3 of 3: [rater 1 L33](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater1.md?plain=1#L33), [rater 2 L34](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater2.md?plain=1#L34), [rater 3 L50](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L50)). `run with --cases-at-once 1` can mean that the tests must not run together. "to see which test changed it" removes that reading.
- **`[file-left-in-tree]` contradicts "the case removed kept.txt"** (3 of 3: [rater 1 L55](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater1.md?plain=1#L55), [rater 2 L53](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater2.md?plain=1#L53), [rater 3 L67](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L67)). For a file that a test made, it is the best of the three names.
- **The line of the run names no check** (3 of 3: [rater 1 L98](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater1.md?plain=1#L98), [rater 2 L77](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater2.md?plain=1#L77), [rater 3 L91](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L91)), **and gives the names of the tests with no module** (3 of 3: [rater 1 L95](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater1.md?plain=1#L95), [rater 2 L78](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater2.md?plain=1#L78), [rater 3 L92](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L92)).
- **A removed file must be put back before the second run** (2 of 3: [rater 2 L39](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater2.md?plain=1#L39), [rater 3 L41](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L41)).

### A second run does not always name the test

[`again.sh`](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/again/again.sh) runs a module at 4, and then at 1 in the folder that the first run left. It uses the prototype of [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859), on Linux with CPython 3.13.13. Three batches gave the same runs at 1 ([`again.txt`](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/again/again.txt)).

| what the test does | the run at 1 |
|---|---|
| appends to a file | names the test |
| makes a file, and writes it again each time | names the test |
| makes a folder, and raises when it is there | the test fails, and the walk names nobody |
| removes a file, and raises when it is not there | the test fails, and the walk names nobody |
| makes a file only when it is not there | passes, and the walk names nobody |
| removes a file if it is there | passes, and the walk names nobody |

### What the person picked

- **The words are those of "says why".**
- **The line first tells the tester to put the file back,** or to delete a file that a test made.
- **The line starts with the module and the check,** as [the line of a `Shared` stock that names no case, L87 at `c565c0bb`](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/the-cases-of-a-run-can-share-one-stock.md?plain=1#L87) does.
- **The check is `file-changed-in-tree`,** and no longer `file-left-in-tree`.

The first pick gives `project error: kept.txt was removed: run with --cases-at-once 1 to see which test removed it`. All four give `test_remove.py project error: [file-changed-in-tree] kept.txt was removed: put it back, then run with --cases-at-once 1 to see which test removed it`. The second round scores one beside the other.

### Limits

- Each rater saw the tests before it wrote what the screens tell. The second round keeps the two apart.
- Names such as `test_remover` give the answer away ([rater 3 L90](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/ratings/rater3.md?plain=1#L90)).
- The three raters are one model with one prompt, so their agreement is not the agreement of three people.

Assisted-by: Claude:claude-opus-5-6
