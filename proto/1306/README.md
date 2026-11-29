# The blind rating of the line that refuses a test file whose path no query can name. Never merge.

Three raters, each in a fresh context, scored three builds of purba beside pytest and oxitest.
The builds differ only in the line that stage one prints for a test file whose path holds a character that no id can hold.
Build A prints the issue's first words, build B its second, and build C the first words with no `[unnamed-path]` and with "rename it".
Each rater ran each version, ported from loguru's `test_add_option_format.py` and held twice, under its own name and as `tests/test_add_option_format copy.py`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The form

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba A | purba B | purba C |
|---|---|--:|--:|--:|--:|--:|
| the line that refuses a test file whose path no query can name | run the suite, seed a failure in each file, run the failures again, rename the copy out of the refusal and back, and run each time | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |

The line on each build, from [`ratings/redteam.txt`](ratings/redteam.txt):

```text
A  tests/test_add_option_format copy.py project error: [unnamed-path] no query can name this file, because its path holds " "
B  tests/test_add_option_format copy.py project error: [unnamed-path] the path holds " ", which an id cannot hold; rename the file
C  tests/test_add_option_format copy.py project error: no query can name this file, because its path holds " "; rename it
```

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), from [`ratings/redteam.sh`](ratings/redteam.sh), tagged C1 to C11).

- A gives no remedy (3 of 3). B and C each say to rename the file (3 of 3).
- B and C tie at 3 for each rater. In its own ranking, rater 2 put B above C because B names the cause "in terms of the id you see on screen", and gives "a tag you can search for"; rater 3 put B above C for "a rule tag you can grep in `rules/TESTS.md`". Rater 1 tied them.
- On each build, a failure seeded in the copy never ran while the copy kept its name (3 of 3) ✓ C2, and the rerun of `.purba/failed.q` printed nothing about the copy (3 of 3) ✓ C3.
- Once the other failure is fixed, `purba @.purba/failed.q` prints `1 case: 1 passed` and exits 0, while the copy still holds a failing test (rater 1) ✓ C4.
- No line says that the copy's 20 tests did not run; the count reads `20 cases` (raters 1 and 2) ✓ C1.
- After the rename, each build ran `40 cases`, and the rerun ran each seeded failure (3 of 3) ✓ C7.
- pytest ran both files, and `pytest --lf` reran both failures under each name (3 of 3) ✓ C10. Its id, pasted without quotes, gives `ERROR: file or directory not found` (raters 2 and 3) ✓ C10.
- oxitest ran both files, and `--lf` reran both (3 of 3) ✓ C10. `--lf` is listed only in `oxitest run --help`, not in `oxitest --help` (3 of 3) ✓ C10. Its `-vv` names no test on a passing run (3 of 3).

The rules quote the bracket `[unnamed-path]` beside the other checks' brackets, and say nothing of a suppression. So this round did not test whether a tester reads the bracket as a check that a suppression can name.

## The rest of the round

The seven criteria of the earlier rounds, word for word, as context. For both complexity rows, 5 is simplest. Each rater scored A, B and C the same on each row, so one column holds them.

| criterion | pytest | oxitest | purba A, B and C |
|---|--:|--:|--:|
| readability | 4.00 | 3.00 | 4.00 |
| clarity | 4.00 | 5.00 | 3.00 |
| ease of use | 4.67 | 3.67 | 3.00 |
| complexity for the tester | 3.33 | 2.00 | 3.33 |
| complexity of the implementation | 2.33 | 1.67 | 3.00 |
| smallest test | 5.00 | 4.00 | 4.33 |
| fidelity | reference | 5.00 | 4.00 |

Each rater's own ranking, by its own weighting: rater 1 pytest 4.35, oxitest 3.90, B 3.40, C 3.40, A 3.30; rater 2 pytest 4.35, oxitest 3.60, B 3.45, C 3.45, A 3.30; rater 3 pytest 4.00, oxitest 4.00 (3.75 without fidelity), B 3.35, C 3.35, A 3.20.

## Faults of these builds and this kit, not of the words

- The refusal prints on every run that walks the copy, also for a query that picks none of its tests: `purba 'name(message_field)'` prints it and exits 4 (rater 1) ✓ C5. A suite whose every case passes exits 4 while the copy keeps its name (rater 3) ✓ C1.
- A query that names the copy gives `column 30: expected &, | or the end of the query`, which does not name the space (3 of 3) ✓ C6.
- After the copy is renamed back, the rerun of the earlier `.purba/failed.q` exits 3 and names the nearest file (rater 3) ✓ C8.
- `purba | head -1` exits 3, `cannot write to stdout: Broken pipe` (rater 1) ✓ C9.
- `purba '@.purba/failed.q & !tests'` says that an id which names a test `names no test` (rater 2 and the porter) ✓ C11.
- The port's notes are older than the rules: the porter read `rules-a/` before four fixes ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)), so its first claim, that `@<file>` does not combine, contradicts `RERUN.md` (3 of 3). The notes cite `../scratch/out/`, which the raters did not have (rater 1); those outputs are [`ratings/porter/`](ratings/porter), where a hook trimmed trailing spaces.
- The faults of the port in the earlier rounds hold. A raise that stops raising is the project error `[second-path]`, exit 4, and does not fail (3 of 3). A regex that does not match prints `expected is not None`, `reading None` (raters 1 and 3). purba does not capture output (3 of 3). pyright reports 52 errors on the purba port (raters 1 and 3).
- The output of the pytest original names the path of the venv of build A; no rater named it.

## How it ran

| what | where |
|---|---|
| purba | the code of [`ec64d70b`](https://github.com/kalonji-tools/purba/commit/ec64d70ba8d28ebc4fe95995b1da0825ca34d5eb) on this branch, from [`main` at `b3db1d48`](https://github.com/kalonji-tools/purba/commit/b3db1d48); `maturin build` on a clean detached checkout, as is (A), with `PURBA_PROTO_WORDS=B` (B), and with `PURBA_PROTO_WORDS=C` (C); [`probes/`](probes) shows the line on each build, and pytest and oxitest on the same project |
| the venvs | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, and one build of purba each |
| purba's rules | [`rules-a/`](rules-a), [`rules-b/`](rules-b) and [`rules-c/`](rules-c): `TESTS.md` and `RERUN.md` of the earlier round, with no `PLATFORM.md`, and a paragraph on a test file's path; the three differ only in the line they quote |
| the port | [`benchmark/purba/`](benchmark/purba): the port of loguru's file of the earlier rounds, which the porter kept unchanged, and its byte-for-byte copy; [`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md) |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest) and [`benchmark/oxitest/`](benchmark/oxitest): the earlier rounds' loguru files, with no psutil, each held twice |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`rater1_scores.md.gz`](ratings/rater1_scores.md.gz), [`rater2_scores.md`](ratings/rater2_scores.md) and [`rater3_scores.md.gz`](ratings/rater3_scores.md.gz) (gzipped, since they quote a misspelling that the typos hook rewrites) |
