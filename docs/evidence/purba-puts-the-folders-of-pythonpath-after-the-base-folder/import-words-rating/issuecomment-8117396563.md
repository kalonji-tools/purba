## Findings

The rating is on [`proto/1849-import-words` at `11f3dfec`](https://github.com/kalonji-tools/purba/tree/11f3dfec/proto/1849), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md) holds the whole report. Three raters, each in a fresh context, scored pytest, oxitest and two versions of purba. They scored criterion 8, "what the line tells", on four seeds, and criterion 9, "what the key tells", on the key. The two versions differ only in their words ([L5-L6](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L5-L6)):

- **A**: the key `import-roots`. Each line names the value and the key: `src/mypkg is in the root: add "src" to import-roots`.
- **B**: the key `pythonpath`. Each line also names the table and the file: `src/mypkg is in the root: add "src" to pythonpath in [tool.purba] of pyproject.toml`. The line of seed 2 adds `: rename tests/calendar.py`.

**The lines of A and B are written, not run,** because the person chose a rating of one hour ([L40](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L40)).

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/ratings/means.txt)).

| seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| criterion 8, 1. `src/mypkg`, not installed | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| criterion 8, 2. `tests/calendar.py` beside a test that uses `http.cookiejar` | no fault | no fault | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| criterion 8, 3. the setting names `scr`, a typo for `src` | 1.00 (1 · 1 · 1) | no counterpart | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| criterion 8, 5. loguru in a flat layout, not installed | 2.00 (2 · 2 · 2) | no fault | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| criterion 9, 4. the key | 4.33 (4 · 4 · 5) | no counterpart | 3.33 (3 · 3 · 4) | 4.33 (4 · 4 · 5) |

Each rater scored B one point above A on each seed ([L22](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L22)).

### What the raters found

These are from [the strong and weak points, L26-L30](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L26-L30):

- **A.** No line names the file or the table. The line of seed 2 gives no action, and the line of seed 3 does not name the key. "is in the root: add "src" to import-roots" uses "root" in two senses (3 of 3 on each).
- **B.** The line of seed 3 does not suggest `src`, and the key does not say what its folders are relative to (3 of 3 on each).
- **pytest.** Its hint "make sure your test modules/packages have valid Python names" points away from the cause, and its setting `scr` leaves no trace (3 of 3).
- **In loguru,** 20 lines `blocked: ... did not load` follow the one line of the cause.

### Found while building

- **pytest 9.2.0 and oxitest 4.0.0 pass seed 2.** There, the prototype of purba blocks the module with `ImportError: cannot import name 'timegm' from 'calendar'`. Why pytest passes is unmeasured ([L34](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L34)).
- **oxitest passes loguru that is not installed,** because it appends the root to `sys.path` ([L35](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L35)).

### Departures

These are listed at [L40-L45](https://github.com/kalonji-tools/purba/blob/11f3dfec/proto/1849/README.md?plain=1#L40-L45):

- No rater ran a form or seeded a fault: the seeds and the runs of pytest, oxitest and purba came first.
- loguru's file is the one real test.
- The lines of B name `pythonpath`, so the key and the words of each line change together.
- Raters 1 and 3 drew the same letters.
