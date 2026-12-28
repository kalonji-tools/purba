## Resolved

The line that first tells the tester to put the file back scored higher than "says why" in each seed, and the person picked it on 2026-12-28. The name of the check is `file-changed-in-tree`. [The findings of the first round](https://github.com/kalonji-tools/purba/issues/1939#issuecomment-8163997920) hold the earlier scores.

### The words

At `--cases-at-once` above 1, a line of the run:

```text
test_append.py project error: [file-changed-in-tree] written.txt changed while test_quiet_4, test_quiet_5, test_quiet_6, test_writer ran: put it back, then run with --cases-at-once 1 to see which test changed it
test_make.py project error: [file-changed-in-tree] prices.json was made while test_quiet_4, test_quiet_5, test_quiet_6, test_price ran: delete it, then run with --cases-at-once 1 to see which test made it
test_remove.py project error: [file-changed-in-tree] kept.txt was removed: put it back, then run with --cases-at-once 1 to see which test removed it
```

One case at a time, the line of the case that removed a file:

```text
test_remove.py::test_remover project error: [file-changed-in-tree] the case removed kept.txt
    a test can suppress it above its def: # purba: suppress[file-changed-in-tree] <reason>
```

### Scores of the second round

Three new raters scored the picked line beside "says why", on criterion 8, "what the line tells". 5 is best. Each cell is the mean, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/means.txt)). A round compares only with itself.

| form | a test appends | a child process appends | a test removes | the code under test makes a file if it is missing |
|---|---|---|---|---|
| the picked line | 4.00 (4 4 4) | 4.00 (4 4 4) | 3.33 (3 3 4) | 4.00 (4 4 4) |
| says why | 3.67 (3 4 4) | 3.67 (3 4 4) | 2.33 (2 2 3) | 2.00 (2 2 2) |
| pytest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| oxitest | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |

One case at a time, the line of the case that removed a file scored 4.00 (4 4 4), and pytest and oxitest 1.00 each.

**The first step decides whether the second run names the test.** On the prototype of [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859), a run at 1 named the test in [two of six cases](https://github.com/kalonji-tools/purba/blob/9030ed5a/proto/1939/again/again.txt) in the folder that the first run left. It named the test in [six of six](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/put-back.txt) once the folder was as before.

### Weak points that the person keeps

- **One case at a time, the only advice is how to suppress the check** (3 of 3: [rater 1 L44](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater1.md?plain=1#L44), [rater 2 L46](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater2.md?plain=1#L46), [rater 3 L50](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater3.md?plain=1#L50)).
- **The line of a removed file names no test** (3 of 3: [rater 1 L28](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater1.md?plain=1#L28), [rater 2 L64](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater2.md?plain=1#L64), [rater 3 L64](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater3.md?plain=1#L64)).
- **The names of the tests carry no module of their own** (2 of 3: [rater 1 L64](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater1.md?plain=1#L64), [rater 3 L65](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater3.md?plain=1#L65)). The line starts with the module.

### Limits

- The two lines differ in the module, the check and the first step, so a score does not say which of them moved it. One rater says that [only the first step changed its route](https://github.com/kalonji-tools/purba/blob/07f285ae/proto/1939/round-2/ratings/rater1.md?plain=1#L53).
- The lines of purba are written, and no build prints them. The raters followed each second run in their heads.
- The three raters are one model with one prompt, so their agreement is not the agreement of three people.

The kit, the prompt and each report are on [`proto/1939-tree-line-rating` at `07f285ae`](https://github.com/kalonji-tools/purba/tree/07f285ae/proto/1939/round-2). [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806) records the words and the name.

Assisted-by: Claude:claude-opus-5-6
