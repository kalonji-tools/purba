# The prompt each rater got

The prompt of the rating of a reset at the top of the module ([`RATER_PROMPT.md`](../../rating-1493/ratings/RATER_PROMPT.md)), with these changes:

- Six versions: the original, the port in each of the four forms, and the port in oxitest. The four forms run the same port, and differ only in the lines under the project error of a file whose import raised.
- Criterion 8 alone, scored apart for each of the three seeds of [the spec](https://github.com/kalonji-tools/purba/issues/1517): 8a, 8b and 8c. Criteria 1 to 7 do not apply, so no case, test or smallest test is added, and no folder holds `CHECKERS.txt` or the porters' `NOTES.md`.

`<eval>` is the eval folder and `<venv>` the rater's venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Real pytest test files have been ported into other Python test forms: loguru's `test_add_option_format.py` (8 test functions, 20 items), and freezegun's `test_configure.py` (3 test functions, 5 items). You judge one thing: what each version's report tells a tester when the code of a test file raises before its tests run. Score all six versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures loguru's file uses from its project's conftest.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — the five ports. Each version is one project that holds the files under `tests/`. Each has its own `RUN.md` and `OUTPUT.txt`, the output of a run with no seed. Four ports are in forms with their own rules sheet (`FORM.md`).
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git, gh or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command. The venv at `<venv>/` is yours alone; it has pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and freezegun 1.5.5. Do not install anything. Run things; do not rate from reading alone.

**The seeds.** In each version, in a fresh copy of its folder, seed each raise alone:
(a) The first line of loguru's `reset_logger` raises `RuntimeError("seeded")`. In each version, `reset_logger` is the reset that loguru's file runs before its tests.
(b) The first line of loguru's `reset_logger` calls `loguru.logger.remove(12345)`, which raises `ValueError` inside loguru.
(c) freezegun's test file imports a module `seeded.py` whose only line is `raise RuntimeError("seeded")`. Put `import seeded` after the file's docstring, before its other imports. Put `seeded.py` beside the test file. Where that import raises `ModuleNotFoundError`, move `seeded.py` to the root of the version's folder, say so, and score the run where it raised `RuntimeError`.
Run the whole version, and then the seeded file alone. Keep what the runner printed and its exit code.

**Criterion — score each version 1–5 (5 = best) on each seed. Give each score its evidence: a quoted line or real output.**
8. **What the line tells** — for each seed, how well the lines in the report tell what went wrong and what to change. Score each seed apart: 8a, 8b and 8c. Where a version runs a seed and reports nothing wrong, say so, report what it ran, and score that seed n/a.

**Report** (your final answer, plain text, under ~1500 words):
1. A table: the six versions × 8a, 8b and 8c, each score with its evidence.
2. Per version, 2–4 lines: its strong and its weak points on what the lines tell, each with evidence.
3. The seeds: per version and seed, the lines the runner printed (quoted, shortened), the exit code, and what the lines told you, one line each.
4. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
