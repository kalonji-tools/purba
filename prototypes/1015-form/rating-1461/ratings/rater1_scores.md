The two form ports, PORT_M and PORT_Q, use the same runner and the same test files. A diff shows only one difference: the six names in brackets (in FORM.md's table and 8 lines of run.py). Both runners caught all six seeds. Each printed a line that names the case and the cause, and in most seeds the fix too. In both, a one-line `# purba: suppress[...]` comment lets seed 6 pass, but the failing line never says that the check can be suppressed, or how. ORIGINAL_pytest and PORT_K caught none of the six seeds: every run printed "28 passed" and exited 0. Neither has a way to let a breach pass, because nothing reports a breach.

**1. Scores**

| Version | 8 What the line tells | 9 Letting a breach pass |
|---|---|---|
| ORIGINAL_pytest | 1 | 1 |
| PORT_K | 1 | 1 |
| PORT_M | 5 | 4 |
| PORT_Q | 5 | 4 |

**How I seeded** (each seed in its own copy under `_review/`, with a fresh TMPDIR):
- **Seed 1:** in M/Q, I removed the `Fingerprints[str]` base from `DbmFile`. K and O have nothing that checks the undo, so I removed the undo itself (K: the delete after `yield` in `dbm_file`; O: `teardown_method`).
- **Seed 2:** a helper `write_and_read(backend)` writes a key and is called inside the check.
- **Seed 3:** the test calls `backend.set_serialized("pinned", b"overwritten")`. M/Q's restore puts every key back, so in those two I also changed restore to remove only added keys, and made `open()` write "pinned" first.
- **Seed 4:** M/Q: `DbmFile.__init__(self, name=test_fname)`, and the case `condition_set_get_value` sets `db=use(DbmFile, name=…)`. K: `dbm_file(name=test_fname)`. No oxitest case can set that, so the nearest thing was a case field `FixtureRef` that holds `functools.partial(dbm_file, name="other.db")`. O: `DBMBackendConditionTest` sets the fixture class's `extra_arguments` (default `{}`) to `{"filename": "other.db"}`.
- **Seed 5:** a folder `locked/` that holds a file, mode 0o500, in the case's temporary directory.
- **Seed 6:** `test_progressive_format` writes `stray.log` into the run's folder.

**2. Evidence**

**ORIGINAL_pytest: criterion 8 = 1.** All six seeds printed `28 passed in 0.0Xs` and exited 0. Nothing tells the tester anything. What each seed left behind, which no line reports:
- Seed 1: no visible change; `teardown_method` only deletes a new random key.
- Seed 4: `other.db.db` in the run's folder.
- Seed 5: 4 locked folders under `TMPDIR/pytest-of-*/pytest-0/`.
- Seed 6: `stray.log`.

**ORIGINAL_pytest: criterion 9 = 1.** There is nothing to suppress. All a tester has is a comment above the `def`, which nothing reads. With the comment, the run printed the same as without it (28 passed, exit 0).

**PORT_K: criterion 8 = 1.** All six seeds printed `............................` and `28 passed`, with exit 0, even under `-vv`. What each seed left behind, which no line reports:
- Seed 1: `test_51122160.db.db` and `.rw.lock` in the folder.
- Seed 4: the default parameter alone passes. The nearest attempt gave exit 4: `condition - test_backend_set_get_value … └ fixture '' not found. Hint: declare it with @oxi.fixture…`. That line names an empty fixture, not the cause.
- Seed 5: four folders `test_backend_set_get_value_*` in TMPDIR.
- Seed 6: `stray.log`.

**PORT_K: criterion 9 = 1.** The same as the original. With the comment the run printed the same as without it.

**PORT_M: criterion 8 = 5.** One line per seed:
- **Seed 1:** `! refused: [stock-without-fingerprints] the input db: the stock DbmFile offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it / so none of its 4 case(s) runs`. 8 refused, exit 1. It gives the cause and the fix.
- **Seed 2:** `! dbm_set_get_value › write_and_read(backend) == b'some value'  …:120 · assert at line 86 / [stock-changed-in-reading] reading it changed the stock DbmFile: a check reads what the act made, and changes nothing`, once for each of 4 cases. Exit 1. It names the check, the line and the rule.
- **Seed 3:** `✗ dbm_set_get_value › stock … [stock-left-changed] … left the stock DbmFile changed: after its restore (…:55) its fingerprint differs…`, then 7 lines `⊘ … blocked: the stock DbmFile is dirty since dbm_set_get_value … left it changed`. Exit 1. It names the case and the line of restore, but not which key changed: no diff is shown (run.py `left_dirty`).
- **Seed 4:** `! condition_set_get_value refused … [stock-parameter-set] line 126: … use(DbmFile, name=…) sets the input of a stock; … so a case cannot set it`. Exit 1.
- **Seed 5:** `✗ … › tmpdir … [temporary-directory-left] its temporary directory …/case-9n1hggzf could not be removed, and is kept: PermissionError: … '…/locked'`, once for each of 4 cases. Exit 1.
- **Seed 6:** `✗ test_progressive_format › tree … [file-left-in-tree] the case made or changed stray.log, which is kept`. Exit 1.

**PORT_M: criterion 9 = 4.** The failing line gives the name, but it does not say the check can be suppressed or how. I needed FORM.md:209 (`# purba: suppress[<name>] <reason>`) and the table at :199–206. After that it took one line above `@before`. The run then printed `⚠ suppressed [file-left-in-tree] the case made or changed stray.log, which is kept`, my reason on the next line, `· 1 suppressed` in the count line, and exit 0. Two probes show the comment is guarded:
- A misspelt name gives `suppress[file-left-in-tre] names no check; did you mean 'file-left-in-tree'?`.
- No reason gives `gives no reason`.

Both refuse the test. Read on its own in the test file, `file-left-in-tree` says what it lets pass.

**PORT_Q: criterion 8 = 5.** The test files are byte-identical to M's. Every count and exit code matched M's for all six seeds. Only the bracket names differ: `[no-fingerprints]`, `[reading-changed-stock]`, `[stock-not-restored]`, `[stock-set-by-case]`, `[directory-not-removed]`, `[tree-changed]`. Taking the names one by one, the gain goes both ways:
- Q's `stock-not-restored` points at the restore, which is where seed 3's fault was.
- Q's `stock-set-by-case` names who did it.
- M's `temporary-directory-left` says which directory.
- M's `file-left-in-tree` says what was left.

The words after the name are the same in both and carry the meaning, so the score is the same.

**PORT_Q: criterion 9 = 4.** `# purba: suppress[tree-changed] …` gave the same ⚠ lines and exit 0. `tree-changed` matches the check's scope ("made or changed") more exactly. But a reader of the test file who has not read FORM.md does not learn from it which tree is meant, or that a file is involved; my reason had to name `stray.log`.

**3. Strong and weak points**
- **ORIGINAL_pytest.** Strong: no noise. Weak: all six seeds are silent. pytest 9.2 never calls the module's `teardown()`, so even the unseeded run leaves `test_51122160.db.db` and `.rw.lock` in the run's folder.
- **PORT_K.** Strong: the unseeded run leaves no file behind, and strict mode forces a message on every assert. Weak: nothing watches the state on disk, and `-vv` shows only dots. The one error I could provoke (seed 4) names `fixture ''`. Undeletable temporary folders are kept without a word.
- **PORT_M and PORT_Q.** Strong:
  - Seed 1 is refused before the run.
  - Seed 2's line names the assert's line.
  - The blocked lines explain why 7 cases did not run.
  - A suppression is checked and shows in the report.

  Weak:
  - Seed 3 shows no fingerprint diff.
  - No failing line says that its check can be suppressed.
  - Seed 4's line says "a case cannot set it", but FORM.md lists that check as one a test can suppress.
  - Each failing case adds an `inputs` line and a `random was seeded` line, which is noise when 4 cases fail at once.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- **M/Q: a rerun hides seed 3.** Run again with the same TMPDIR, seed 3 gives `28 passed`, exit 0, because the file left from the first run becomes the checkpoint. The porter's NOTES item 2 also reports this.
- **M/Q: misleading type-checker message on seed 4.** For `use(DbmFile, name=…)`, pyright says `test_dbm_backend.py:126:8 - error: Argument of type "DbmFile" cannot be assigned to parameter "db" of type "str"`, and ty says `invalid-argument-type … Expected str, found DbmFile`. `use`'s overload for a stock takes no keywords, so the checkers report a type mismatch, not the rule.
- **K: fixtures missing from `query`.** `oxitest query fixtures --detail dbm_file` gives `error: no fixtures matching 'dbm_file'`: a fixture declared in the test module is not listed.
- **K: wrong error for a `FixtureRef` default.** A dataclass field `FixtureRef` with the default `= dbm_file` gives a UsageError that says it "is decorated @oxi.fixture on a method of class BackendCase".
- **K: compact mode rejects `FixtureRef`.** Compact mode refuses `FixtureRef` fields.
- **Cleanup.** The seed-5 runs left 16 folders with mode 0o500 under `_review/tmp`. I set them writable again so they can be deleted.

Not checked: I did not repeat the misspelt-name and no-reason probes on Q, because its run.py differs from M's only in the name strings. I ran pyright and ty only on M's seed 4. My seed 3 in M/Q changes their restore, so it does not match the other versions exactly.
