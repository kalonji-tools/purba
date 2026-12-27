## Findings

The rating is on [`proto/1851-line-fixes` at `e1af0020`](https://github.com/kalonji-tools/purba/tree/e1af0020/proto/1851), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md) holds the whole report. Three raters, each in a fresh context, scored pytest, oxitest and two versions of purba on criterion 8, "what the line tells", on three seeds. The two versions differ only in their words ([L5-L6](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md?plain=1#L5-L6)):

- **A**: the words B of the first rating. The line of a missing folder is a project error of `pyproject.toml`, with exit 4.
- **B**: A with three fixes: `found mypkg in src` in place of `src/mypkg is in the root`, `under [tool.purba]` as `main` says it, and the nearest folder: `pyproject.toml project error: pythonpath under [tool.purba] names scr, which is no folder of the root; the nearest is src`.

**The lines of A and B are written, not run,** because the person chose written lines in round 0 ([Departures](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md#departures)).

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/ratings/means.txt)).

| seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. `src/mypkg`, not installed | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3. `pythonpath = ["scr"]`, a typo for `src` | 1.00 (1 · 1 · 1) | no counterpart | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 5. loguru in a flat layout, not installed | 2.00 (2 · 2 · 2) | no fault | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

Each rater scored B one point above A on seed 3, and gave A and B 5 on seeds 1 and 5. A scored what the same words scored in the first rating: 5, 4 and 5 ([L20](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md?plain=1#L20)).

### What the raters found

These are from [the strong and weak points, L24-L28](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md?plain=1#L24-L28):

- **A.** The line of seed 3 names no right value (3 of 3). "src/mypkg is in the root" is vague for a package two levels down (raters 1 and 3).
- **B.** "which is no folder of the root" reads awkwardly (3 of 3). The line of seed 3 names `src`, and does not say "change scr to src" (rater 3).
- **A and B.** "the root" is never printed as a path (rater 2). In loguru, 20 lines `blocked: ... did not load` follow the one line of the cause (3 of 3). loguru's `pyproject.toml` holds `[tool.purba.tags]` and no `[tool.purba]`, so a line `pythonpath = ["."]` added at the end of the file lands in `[tool.purba.tags]`, and neither line warns (rater 1).

### Departures

These are listed at [L32-L37](https://github.com/kalonji-tools/purba/blob/e1af0020/proto/1851/README.md?plain=1#L32-L37):

- No rater ran a form or seeded a fault: the seeds and the runs of pytest, oxitest and purba are those of the first rating.
- loguru's file is the one real test.
- Seeds 1 and 5 sit at the ceiling, so the rating does not tell whether `found mypkg in src` reads better than `src/mypkg is in the root`.
- Raters 2 and 3 drew the same letters.
