## Findings

The rating is on [`proto/1855-line-fixes` at `d7a44928`](https://github.com/kalonji-tools/purba/tree/d7a44928/proto/1855), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md) holds the whole report. Three raters, each in a fresh context, scored criterion 8, "what the line tells", on two versions of two lines ([L7-L18](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md?plain=1#L7-L18)):

- **A**: the words B of [the first rating](https://github.com/kalonji-tools/purba/issues/1854#issuecomment-8120270100), as its raters read them.
- **B**: A with the fix that round 0 chose. On seed 2 it says `pass --cases-at-once 1 to run one case at a time, or 4 to run 4 at once`. On seed 3 it adds `purba has no "auto";` and says `under [tool.purba]`, as `main` does for a key.

**Each line is written, not run,** because the person chose it in round 0 ([L46](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md?plain=1#L46)).

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/means.txt)).

| criterion 8 | A | B |
|---|--:|--:|
| 2. `purba --cases-at-once 0` | 3.33 (3 · 4 · 3) | 4.67 (4 · 5 · 5) |
| 3. `cases-at-once = "auto"` under `[tool.purba]` | 3.67 (4 · 3 · 4) | 4.33 (4 · 4 · 5) |

B scored above A on each seed and for each rater, except seed 3 of rater 1, where both scored 4 ([L32](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md?plain=1#L32)).

### What the raters found

These are from [L33-L40](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md?plain=1#L33-L40):

- **On seed 2, B's fix covers both readings of 0** (3 of 3). Each rater found that A sends a tester who typed 0 for "off" to 4.
- **On seed 2, B does not say that 1 is the default** (3 of 3). Round 0 chose these words: with `cases-at-once = 4` under `[tool.purba]`, a run without the flag runs 4 cases at once, so "the default" would be false. No line tells a tester who meant 0 as "no limit" that purba has no such value (2 of 3).
- **On seed 2, B's "4 to run 4 at once" leaves out the word "cases"** (1 of 3).
- **On seed 3, `purba has no "auto"` stops a tester from trying another spelling** (3 of 3). One rater found that the rule already rules `auto` out, and scored both versions 4.
- **No line says why 4, and no line of seed 3 gives a line number in `pyproject.toml`** (3 of 3).
- **The lines of seed 2 start with `purba:`, and the lines of seed 3 with `pyproject.toml`** (3 of 3). A and B share it.

### Departures

These are listed at [L46-L51](https://github.com/kalonji-tools/purba/blob/d7a44928/proto/1855/README.md?plain=1#L46-L51):

- No prototype runs a line, no test is ported, and no rater seeded a failure.
- No form of another runner stands beside A and B. pytest-xdist reads `-n 0` as off and takes `-n auto`, so it prints no line for either seed.
- The first draw gave X = A to each rater, so `blind.sh` drew again, once.
- On seed 3, B changes two things, and the score does not tell which change moved it. Two raters found that `under` and `in` tell the same.
- A scored lower here than in the first rating: 3.33 beside 4.67 on seed 2, and 3.67 beside 5.00 on seed 3. Each rating scores two versions side by side.
