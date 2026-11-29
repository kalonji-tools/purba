# The blind rating of the line that reruns the failures and the line that counts the files a platform leaves out. Never merge.

Three raters, each in a fresh context, scored two builds of purba beside pytest and oxitest.
The builds differ only in the words of two forms: the line that names `.purba/failed.q`, and the line that counts the files that `[tool.purba.platform]` leaves out.
Build A prints the words of the record of selection, and build B labels each line.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and three tests of psutil, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The two forms

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba A | purba B |
|---|---|--:|--:|--:|--:|
| the line that reruns the failures | seed two failures, run only them, fix one, run them again, from the project and from `tests/` | 3.33 (3 · 4 · 3) | 2.33 (2 · 3 · 2) | 4.00 (4 · 4 · 4) | **5.00** (5 · 5 · 5) |
| the line that counts the files a platform leaves out | run, add a Linux-only file, break the guard of the macOS file | **4.00** (4 · 4 · 4) | 2.67 (2 · 3 · 3) | 3.33 (3 · 3 · 4) | 3.67 (4 · 3 · 4) |

The words that each build prints, from [`rules-a/`](rules-a) and [`rules-b/`](rules-b), and on each build in [`probes/rules/`](probes/rules):

```text
A  purba @.purba/failed.q
B  rerun the 2 failures: purba @.purba/failed.q

A  linux leaves out 1 file: [tool.purba.platform]
B  [tool.purba.platform] leaves out 1 file on linux
```

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), from [`ratings/redteam.sh`](ratings/redteam.sh)).

- **The line that reruns the failures.** Both builds print the command to copy, and from `tests/` they print `@../.purba/failed.q` (3 of 3) ✓. B says what the line is, and its count follows the fix: `rerun the 1 failure` (3 of 3). A is a bare command with no words (3 of 3). B counts a blocked case as a failure: `rerun the 5 failures` for 1 failed and 4 blocked (rater 1) ✓. pytest's and oxitest's `--lf` work from the project and from `tests/`, but no output names it (3 of 3), and `oxitest --help` does not list it, only `oxitest run --help` (3 of 3) ✓. Of two failures, a fixed case of `parametrize` gets a new id, and pytest's `--lf` drops it with `run-last-failure: rerun previous 1 failure` (rater 1) ✓. oxitest's header of a failed case, `no_fields - test_format`, is no id to copy (3 of 3).
- **The line that counts the files a platform leaves out.** Both builds give the count and the cause, and name no file (3 of 3). A's colon reads as if the files follow, or as if the table were the file (raters 1 and 2). pytest names the skipped test, and cuts its reason at 80 columns (3 of 3); its typo in `MACOS` gives a `NameError` at the line (3 of 3). oxitest prints only `s`, even at `-vv` (3 of 3) ✓. In both builds, a typo in an id of the table gives `names no test; the nearest is tests/sysinfo/test_osx.py`, exit 3 (3 of 3). A typo inside `path(…)` leaves out nothing, and the macOS test runs (raters 2 and 3) ✓. A misspelled key, such as `linx`, passes without a word (rater 3) ✓. On Linux, purba never reads the `macos` key, so a broken one passes (3 of 3) ✓.

## The rest of the round

The seven criteria of the rating of the implicit root, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba A | purba B |
|---|--:|--:|--:|--:|
| readability | 4.00 | 3.00 | 4.00 | 4.00 |
| clarity | 4.00 | 5.00 | 3.00 | 3.00 |
| ease of use | 4.67 | 4.00 | 3.00 | 3.00 |
| complexity for the tester | 3.33 | 2.00 | 3.00 | 3.00 |
| complexity of the implementation | 2.00 | 2.00 | 3.00 | 3.00 |
| smallest test | 5.00 | 4.00 | 5.00 | 5.00 |
| fidelity | reference | 4.33 | 3.00 | 3.00 |

Each rater scored A and B the same on every row but the two forms.
Each rater's own ranking, by its own weighting: rater 1 pytest 4.20, B 3.50, oxitest 3.35, A 3.30; rater 2 pytest 78, oxitest 69, B 68, A 66 (of 100); rater 3 pytest 4.03, B 3.58, oxitest 3.53, A 3.45.

## Faults of these builds and this kit, not of the forms

- A platform's query that names a file that does not exist refuses each run as an invocation error, and names no table (raters 2 and 3) ✓. The record of selection makes it a project error; this prototype does not.
- A test whose expected exception is not raised is blocked by `[second-path] … reaches line 39 of raised, which did not run`, exit 4, and does not fail (3 of 3), as in the rating of the implicit root.
- `[computed-expected]` made the port check `cpu_count() - value == 0`, so a failure shows only the difference (3 of 3). `[second-path]` refused `next(x for x in f if …)` (3 of 3).
- purba does not capture output, so loguru's default line printed (3 of 3).
- The porter read the rules before four fixes ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)), and its [`NOTES.md`](benchmark/purba/NOTES.md) quotes the old words (rater 1). Its "`test_add_option_format.py` is unchanged" means unchanged from the earlier port, and each rater read it as unchanged from the original (3 of 3).
- The oxitest port of psutil's tests is by hand, and calls `oxi.skip()` in each test. Rater 2 found `oxi.mark.skip(when=…, reason=…)`, which runs under strict; whether it names the skipped test in the report is unmeasured. The notes of the oxitest port, from the earlier rating, say ty and pyright are clean; pyright reports 2 errors in the files of psutil (raters 1 and 2).
- The macOS test calls `psutil.memory_physical()` at psutil's `9410f432`, and psutil 7.2.2 from PyPI has none (3 of 3), so it fails on macOS in every version.
- The prompt says loguru's file holds 9 tests; it holds 8 functions and 20 items (raters 1 and 3), as in the earlier ratings.
- The output of the pytest original names the path of the venv of build A; no rater named it.

## How it ran

| what | where |
|---|---|
| purba | the code of [`01a388be`](https://github.com/kalonji-tools/purba/commit/01a388be) on this branch, from [`main` at `887fa3e0`](https://github.com/kalonji-tools/purba/commit/887fa3e0); `maturin build` on a clean detached checkout, once as is (A) and once with `PURBA_PROTO_WORDS=B` (B); [`probes/rules/`](probes/rules) shows each line on each build |
| the venvs | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, psutil 7.2.2, and one build of purba each |
| purba's rules | [`rules-a/`](rules-a) and [`rules-b/`](rules-b): `TESTS.md` (not rated), `RERUN.md`, `PLATFORM.md`; the two differ only in the 2 lines they quote |
| the port | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules-a/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); loguru's file is the port of the rating of the implicit root; 22 cases pass |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest) and [`benchmark/oxitest/`](benchmark/oxitest): loguru's file of the rating of the implicit root, and three tests of psutil's [`tests/test_linux.py`](https://github.com/giampaolo/psutil/blob/9410f4328af630da3f8edd04909bc21461ca757e/tests/test_linux.py) and [`tests/test_osx.py`](https://github.com/giampaolo/psutil/blob/9410f4328af630da3f8edd04909bc21461ca757e/tests/test_osx.py) under `tests/sysinfo/`, with the helpers they import trimmed from its `tests/__init__.py` |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md.gz`](ratings/rater2_scores.md.gz) (gzipped, since it quotes a misspelling that the typos hook rewrites) and [`rater3_scores.md`](ratings/rater3_scores.md) |
