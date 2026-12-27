## Findings

The rating is on [`proto/1854-dial-name` at `9d44b9ee`](https://github.com/kalonji-tools/purba/tree/9d44b9ee/proto/1854), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md) holds the whole report. Three raters, each in a fresh context, scored criterion 9, "what the key tells", first, on five names of the dial. Then they scored criterion 8, "what the line tells", on two versions of three lines ([L9-L13](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L9-L13)):

- **The names**, each in purba's three places: `cases-at-once`, `jobs`, `parallel`, and two names of other runners, `numprocesses` of pytest-xdist and `test-threads` of cargo-nextest. Each rater wrote what each name does before it read what the dial does.
- **A**: each line names the value and the rule: `--cases-at-once must be a whole number of 1 or more, not 0`.
- **B**: each line also says what to write: `… not 0: pass --cases-at-once 4 to run 4 cases at once`. On seeds 3 and 4 it names the table or the place to go.

**Each form and each line is written, not run,** because the person chose it in round 0 ([L52](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L52)).

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/means.txt)).

| criterion 9, seed 1 | mean |
|---|--:|
| `cases-at-once` | 4.33 (4 · 5 · 4) |
| `numprocesses` | 3.33 (3 · 4 · 3) |
| `jobs` | 2.67 (2 · 3 · 3) |
| `parallel` | 2.33 (2 · 3 · 2) |
| `test-threads` | 2.00 (2 · 2 · 2) |

| criterion 8 | A | B |
|---|--:|--:|
| 2. `purba --cases-at-once 0` | 4.00 (4 · 4 · 4) | 4.67 (5 · 5 · 4) |
| 3. `cases-at-once = "auto"` in `[tool.purba]` | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 4. `cases-at-once = 8` in `~/.config/purba/purba.toml` | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) |

`cases-at-once` scored one point above the next name, for each rater. B scored above A on each seed and for each rater, except seed 2 of rater 3, where both scored 4 ([L37](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L37), [L42](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L42)).

### What the raters found

These are from [L37-L46](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L37-L46):

- **`cases-at-once`** names the unit, the case. It does not tell that the cap holds for one module, or that a case is one call of a test and not the test (3 of 3).
- **`test-threads`** names a wrong mechanism: each rater guessed threads in one process.
- **`numprocesses`** names the right mechanism, and carries pytest-xdist's pool of workers for the whole suite (3 of 3).
- **`parallel`** reads as on or off, and **`jobs`** names no unit (3 of 3 on each).
- **On seed 4**, neither line fits the tester's goal, "each of their runs on this machine". `pyproject.toml` sets the count for each tester of the project, and no line says whether `PURBA_CASES_AT_ONCE` may set it (3 of 3).
- **On seed 2**, B's example of 4 sends a tester who typed 0 for "off" to 4, and not to 1 (3 of 3). pytest-xdist reads 0 as off ([`plugin.py` L187 at v3.9.0](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L187)).
- **On seed 3**, B does not say that purba has no `auto` (2 of 3).
- **"project error"** reads oddly for the tester's own file (3 of 3). [The record of configuration, L75](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L75) gives a key in a file that kind.

### Departures

These are listed at [L52-L58](https://github.com/kalonji-tools/purba/blob/9d44b9ee/proto/1854/README.md?plain=1#L52-L58):

- No prototype runs a form, no test is ported, and no rater ran a form or seeded a failure.
- No rater scored pytest or oxitest. The names of pytest-xdist and cargo-nextest stand beside the candidates, in purba's three places.
- The draw put `cases-at-once` first for raters 1 and 2.
- The lines spell `cases-at-once`. Each rater scored the names before it read the lines.
