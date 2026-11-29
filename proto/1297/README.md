# The blind rating of the line that reruns the failures, in the words of the count. Never merge.

Three raters, each in a fresh context, scored three builds of purba beside pytest and oxitest.
The builds differ only in the line that names `.purba/failed.q`.
Build A prints the words of the record of selection, build B the label of the earlier round, and build C a count in the words of the count line.
Each build prints the path of the file from the root.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and three tests of psutil, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The form

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba A | purba B | purba C |
|---|---|--:|--:|--:|--:|--:|
| the line that reruns the failures | seed two failures and an import that fails, run only them, fix one and remove the import, run them again, from the project and from `tests/` | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.33 (4 · 5 · 4) | **5.00** (5 · 5 · 5) |

The line on each build, from [`ratings/redteam.txt`](ratings/redteam.txt), for 2 failed and 2 blocked:

```text
   22 cases: 18 passed, 2 failed, 2 blocked; 1 project error
A  purba @.purba/failed.q
B  rerun the 4 failures: purba @.purba/failed.q
C  rerun 2 failed, 2 blocked: purba @.purba/failed.q
```

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), from [`ratings/redteam.sh`](ratings/redteam.sh)).

- C repeats the words of the count line (3 of 3) ✓, and its count follows the fix: `rerun 1 failed` (raters 2 and 3) ✓.
- B calls the 2 blocked tests failures, where the count line says `2 failed, 2 blocked` (3 of 3) ✓. Rater 2 still gave it 5: `rerun the 4 failures:` "was enough on its own".
- A is a bare command, which does not say what it does (3 of 3) ✓.
- Each build ran past the import that fails, blocked its 2 tests, and reran those 4 cases, from the project and from `tests/` (3 of 3) ✓.
- pytest stops at the import, `Interrupted: 1 error during collection`, exit 2, and its output names no `--lf` (3 of 3) ✓. oxitest collects 0 items, exits 3, and names no `--lf` (3 of 3) ✓; only `oxitest run --help` lists it (3 of 3) ✓. The first `--lf` after the fix ran all 23 tests in both (3 of 3).

This round seeds a blocked test for each rater, and the earlier round seeded only failures.

## The rest of the round

The seven criteria of the earlier round, word for word, as context. For both complexity rows, 5 is simplest. Each rater scored A, B and C the same on each row, so one column holds them.

| criterion | pytest | oxitest | purba A, B and C |
|---|--:|--:|--:|
| readability | 4.00 | 3.00 | 4.00 |
| clarity | 3.67 | 4.67 | 3.00 |
| ease of use | 4.33 | 4.00 | 3.00 |
| complexity for the tester | 3.00 | 2.00 | 3.33 |
| complexity of the implementation | 2.00 | 1.67 | 3.00 |
| smallest test | 5.00 | 4.00 | 4.67 |
| fidelity | reference | 4.33 | 3.00 |

Each rater's own ranking, by its own weighting: rater 1 pytest 3.75, oxitest 3.50, C 3.50, B 3.40, A 3.40; rater 2 pytest 3.85, oxitest 3.75, C 3.45, B 3.45, A 3.35; rater 3 C 3.55, A 3.40, B 3.40, oxitest 3.25, pytest 3.25.

## Faults of these builds and this kit, not of the form

- After a run with no failure, `purba @.purba/failed.q` prints `cannot read .purba/failed.q: No such file or directory (os error 2)`, exit 3 (rater 1) ✓. The words do not say that the last run had no failure.
- `purba --help` prints `--help names no test; the nearest is tests`, exit 3 (rater 1) ✓. A test of command pins that a flag is a query ([`crates/command/src/lib.rs` L642-L646 at `373b0976`](https://github.com/kalonji-tools/purba/blob/373b0976/crates/command/src/lib.rs#L642-L646)), and a record leaves `--help` to a later change ([L55 at `373b0976`](https://github.com/kalonji-tools/purba/blob/373b0976/docs/decisions/a-pinned-candidate-decides-when-a-milestone-is-done.md?plain=1#L55)).
- A platform's query that names a file that does not exist refuses each run with `names no test`, and names no table (rater 3), as in the earlier round.
- The faults of the port in the earlier round hold. A raise that stops raising is the project error `[second-path]`, exit 4, and does not fail (3 of 3). `a - b == 0` shows only the difference (3 of 3). purba does not capture output (3 of 3). Its `NOTES.md` says loguru's file is unchanged (3 of 3). The notes of the oxitest port say pyright is clean, and pyright reports 2 errors in the files of psutil (raters 2 and 3).
- psutil 7.2.2 has no `memory_physical`, which the macOS test calls (raters 1 and 2).
- The prompt says loguru's file holds 9 tests; it holds 8 functions and 20 items (raters 2 and 3).
- The output of the pytest original names the path of the venv of build A; no rater named it.

## How it ran

| what | where |
|---|---|
| purba | the code of [`15574e5d`](https://github.com/kalonji-tools/purba/commit/15574e5d) on this branch, from `proto/rating-rerun-and-platform` at [`ff39bb8d`](https://github.com/kalonji-tools/purba/commit/ff39bb8d), from [`main` at `887fa3e0`](https://github.com/kalonji-tools/purba/commit/887fa3e0); `maturin build` on a clean detached checkout, as is (A), with `PURBA_PROTO_WORDS=B` (B), and with `PURBA_PROTO_WORDS=C` (C); [`probes/`](probes) shows the line on each build |
| the venvs | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, psutil 7.2.2, and one build of purba each |
| purba's rules | [`rules-a/`](rules-a), [`rules-b/`](rules-b) and [`rules-c/`](rules-c): `TESTS.md` and `PLATFORM.md` of the earlier round's `rules-b/`, and `RERUN.md`; the three differ only in the line they quote |
| the port | [`../1293/benchmark/purba/`](../1293/benchmark/purba), the port of the earlier round; its `checkers.sh`, run with the venv of each build, rewrote no byte of its `CHECKERS.txt.gz` |
| pytest and oxitest | [`../1293/benchmark/pytest/`](../1293/benchmark/pytest) and [`../1293/benchmark/oxitest/`](../1293/benchmark/oxitest), as in the earlier round |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md.gz`](ratings/rater2_scores.md.gz) (gzipped, since it quotes a misspelling that the typos hook rewrites) and [`rater3_scores.md`](ratings/rater3_scores.md) |
