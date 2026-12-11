K and Q turn out to be the same port in the same form. Their `tests/` folders are byte-identical, and `run.py` and `FORM.md` differ only in the six bracket names. Both stopped all six seeds with exit 1 and a line that names the check, the case and a file line. Seed 3 needed a narrowed undo first, because their `restore` puts back every key. ORIGINAL_pytest and PORT_M passed all six seeds: each printed "28 passed", exited 0, and said nothing. Neither has a way to let a breach pass, because neither sees one.

**1. Scores**

| version | 8. what the line tells | 9. letting a breach pass |
|---|---|---|
| ORIGINAL_pytest | 1 | 1 |
| PORT_K | 4 | 4 |
| PORT_M | 1 | 1 |
| PORT_Q | 4 | 4 |

**2. Evidence**

Each seed was run alone, in its own copy, with its own `TMPDIR` under `_review/tmp/`.

**ORIGINAL_pytest**
- C8, every seed: `28 passed in 0.0Xs`, exit 0.
  1. Nothing checks the undo. Nearest thing: I deleted `teardown_method`. Passed.
  2. `eq_(write_and_read(backend, some_key), …)` writes `written_by_check`. Passed.
  3. The test overwrites the key `shared` each case. Passed, and the file kept it: 5 keys, `shared=b'some_key_75647'`.
  4. Nearest thing: the existing `extra_arguments` default, set on one class to `other_…db`. Passed, and left `other_51122160.db.db` in the run folder.
  5. With `tmp_path`: passed, and 4 `locked` folders were kept under `pytest-of-…/pytest-0/`.
  6. Passed, and left `seed6.log`.
- C9: there is no way to let a breach pass and nothing to start from. A tester has only a plain code comment, which nothing reads.

**PORT_M (oxitest 4.0.0)**
- C8, every seed: `28 passed`, exit 0.
  1. Nothing checks the undo. Nearest thing: I removed the `on_teardown(...)` undo. Passed.
  2. Passed.
  3. Passed.
  4. `dbm_file(name: str = test_fname)` is accepted, and the default is used. No case can set it. A probe showed a case field of the same name does not reach the fixture, with no warning. Nearest thing: a case carries `filename="other.db"`. Passed, and left `other.db.db` in the run folder.
  5. With `tmp: TempDir`: passed, and 4 `locked` folders stayed in `TMPDIR` with no notice.
  6. Passed, and left `seed6.log`.
- C9: same as the original. Nothing to start from, no way.

**PORT_K** (every seed exits 1)
1. Removed `Fingerprints[str]` from `DbmFile`: `! refused: [stock-without-fingerprints] the input db: the stock DbmFile offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it … so none of its 4 case(s) runs`, twice. It says what is wrong and what to add. It gives no line for `DbmFile`.
2. `! dbm_set_get_value › write_and_read(backend, some_key) == b'some value' …:120 · assert at line 86` / `[stock-changed-in-reading] reading it changed the stock DbmFile: a check reads what the act made, and changes nothing`, four times. The fix (move the write into the act) is implied. The key is not named.
3. The plain overwrite passed (exit 0), because `restore` puts every key back, so K has no counterpart. Nearest thing: I narrowed `restore` to the `some_key_*` keys, like the original's `teardown_method`. That narrowed version alone passed. With the overwrite added: `✗ dbm_set_get_value › stock` / `[stock-left-changed] dbm_set_get_value (…:123) left the stock DbmFile changed: after its restore (…:52) its fingerprint differs…`, then 7 cases `⊘ blocked: the stock DbmFile is dirty since dbm_set_get_value (…:123) left it changed`. The line does not say which key differs, so it cannot tell you whether to fix the test or the restore.
4. `use(DbmFile, name="other.db")` in one case: `! condition_set_get_value refused` / `[stock-parameter-set] line 124: … use(DbmFile, name=…) sets the input of a stock; … so a case cannot set it`. Exact. But FORM.md:204 says a test may suppress this check, while the line says "cannot".
5. `✗ … › tmpdir` / `[temporary-directory-left] its temporary directory …/case-_cy46zwn could not be removed, and is kept: PermissionError: … '…/locked'`, four times.
6. `✗ test_progressive_format › tree …:72` / `[file-left-in-tree] the case made or changed seed6.log, which is kept`.

C9:
- The printed line gives the name only. It does not say the check can be suppressed, or how. I needed FORM.md:209 for `# purba: suppress[<name>] <reason>`.
- I wrote `# purba: suppress[file-left-in-tree] the loguru file sink writes seed6.log in the run's folder on purpose` above `@before(reset_logger)`. Result: `⚠ suppressed [file-left-in-tree] the case made or changed seed6.log, which is kept`, the reason on the next line, `· 1 suppressed` in the count, exit 0.
- Mistake probes:
  - A misspelled name is refused: `names no check; did you mean 'file-left-in-tree'?`
  - No reason is refused: `gives no reason`.
  - A stale suppression is flagged: `! line 71 suppresses file-left-in-tree, which test_progressive_format does not break`, `1 project error`, exit 1.
  - A comment without `purba:`, or with a blank line under it, is silently ignored: the case fails with the same line and no hint.
- In the test file, `suppress[file-left-in-tree]` tells a reader that a file is left in the run folder.

**PORT_Q**
- C8: the same lines and exit codes as K, under these names: `[no-fingerprints]`, `[reading-changed-stock]`, `[stock-not-restored]`, `[stock-set-by-case]`, `[directory-not-removed]`, `[tree-changed]`.
- C9: the same mechanics and the same probe results (`did you mean 'tree-changed'?`). The test file reads `suppress[tree-changed]`.
- Names compared with K's:
  - Three of Q's names drop their subject, where K's keep it: `no-fingerprints` (of what?), `directory-not-removed` (which directory?), `tree-changed` (which tree, changed how?).
  - `stock-not-restored` names the step the line points at (`restore` at :52), which suits seed 3.
  - `tree-changed` matches the real trigger, "made or changed", better than `file-left-in-tree`.
  - `stock-set-by-case` can read as "the case passed the stock itself".
  - Overall: the words after each name are identical and carry the cause, so I judge the gap smaller than one point on either criterion.

**3. Strong and weak points**

**ORIGINAL_pytest**
- Strong: nothing new to learn.
- Weak:
  - It sees no seed.
  - Even unseeded, it leaves `test_51122160.db.db` and `.rw.lock` in the run folder, because pytest 9.2 never calls the module's `teardown()`.
  - Its `teardown_method` deletes a fresh random key, so it never undoes anything. Seed 3's breach is already there before any seed.

**PORT_M**
- Strong:
  - It deletes the db files the original leaves (`base_PORT_M` is clean).
  - pyright and ty report 0 errors (also on my seed 4 copy).
- Weak:
  - It sees no seed.
  - It keeps the original's do-nothing undo: `on_teardown(lambda: backend.delete(_gen_some_key()))`.
  - No case can set a fixture's parameter, and an unrouted case field passes silently.
  - Its `TempDir` docstring says the folder is "deleted (with all contents) after the test completes", yet 4 folders remained.

**PORT_K / PORT_Q** (identical apart from the names)
- Strong:
  - Every seed is stopped by a named, located line with exit 1.
  - Blocked cases name the case that caused them.
  - The restore truly puts the file back.
  - Suppression requires a reason, hints at misspellings, flags stale suppressions, and shows each one in the report.
- Weak:
  - No line says a check can be suppressed, or how.
  - Two malformed comment shapes are ignored silently.
  - Seed 3 shows no difference between the fingerprints.
  - Seed 4's "cannot" contradicts the form.
  - pyright reports 6 errors on the unchanged port (CHECKERS.txt).

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- K/Q: a stock left dirty by one run becomes the next run's baseline. I ran the clean `base_PORT_K` against the `TMPDIR` that seed 3 left dirty: 28 passed, exit 0, and `[b'shared']` was still in the file. This confirms NOTES item 2.
- K/Q: pyright sees seed 4 only as a type mismatch: `Argument of type "DbmFile" cannot be assigned to parameter "db" of type "str"` (:124).
- M: the `TempDir` cleanup failure is silent, and an unused case field gives no warning (both above).
- K/Q: the stock's file lives in the runner's `TMPDIR`, outside any one case's folder (per NOTES), so nothing removes it after the run.

I did not run ty on the seeded copies, did not test M under `-n` or `--schedule random`, and did not run the `s6p_*` copies of M and the original, because they have nothing to add and are identical to `s6`. I set `0o500` folders back to `u+w` under `_review/tmp`.
