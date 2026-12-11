The two form versions (M and Q) caught every seeded breach that has a counterpart in them. Each report line gives a bracketed name, the case, and a file:line. The original pytest suite and the oxitest port (K) printed `28 passed` with exit 0 for all six seeds, so their output tells a tester nothing. M and Q share one runner and the same test files. They differ only in the six bracket names (run.py L580-581 and the message strings), so every difference between M and Q comes from a name. In both, the failing line gives the name to suppress but not the comment syntax; that is only in FORM.md L209.

1. SCORES

| version | 8 What the line tells | 9 Letting a breach pass |
|---|---|---|
| ORIGINAL_pytest | 1 | 1 |
| PORT_K | 1 | 1 |
| PORT_M | 4 | 4 |
| PORT_Q | 4 | 4 |

2. EVIDENCE

Setup: each seed ran alone in its own copy under `_review/<V>.s<N>/`, with its own TMPDIR under `_review/tmp/`. The baseline of every version passed, 28 items, exit 0.

ORIGINAL_pytest. Criterion 8 = 1: every seed printed `============ 28 passed in 0.0Xs ============`, exit 0.
- s1: the suite has no check that the undo restored the file. Nearest: I deleted `teardown_method`. Output: 28 passed. Nothing told me anything.
- s2: `assert write_and_read(backend, some_key) == b"some value"`. 28 passed.
- s3: the test writes `"shared"`. 28 passed. Afterwards the dbm file holds `b'shared': b'overwritten'`.
- s4: the nearest counterpart is the existing parameter `extra_arguments = {}`. I set `{"filename": "other_….db"}` on the Proxy class. 28 passed, and `other_51122160.db.db` was left behind.
- s5: `tmp_path/locked`, mode 0o500. 28 passed. 4 `locked` folders were kept under `pytest-of-*/pytest-0` (pytest keeps them by design).
- s6: `logger.add("seed6.log")`. 28 passed, and `seed6.log` was left in the run folder.

Criterion 9 = 1: there is no mechanism. Seed 6 already passes, and the line gives no hint that anything needs a reason. All a tester has is a free comment (I wrote one in s6sup). No tool reads it, the output never shows it, and nothing flags it when it goes stale.

PORT_K. Criterion 8 = 1: every seed printed `28 passed`, then `fixture cache: 7/8 hits`, exit 0.
- s1: K has no check that the undo restored the file. Nearest: I removed `dbm_file`'s teardown. 28 passed. `test_51122160.db.db` and `.rw.lock` were left in the run folder.
- s2: `assert _write_and_read(...) == b"some value", "…"`. 28 passed.
- s3: the overwrite of `"shared"` passed silently.
- s4: `dbm_file(name: str = test_fname)`, plus a `name=` field set in the proxy case. 28 passed. The case value never reached the fixture: no `other_*` file was ever made. No line said so.
- s5: `tmp: oxi.TempDir` with a locked subfolder. 28 passed. 4 `test_backend_delete_*/locked` folders were kept, although TempDir's docstring says the folder is "deleted (with all contents) after the test completes".
- s6: 28 passed, and `seed6.log` was left.

Criterion 9 = 1: same as the original. oxitest has nothing to suppress and nothing that asks for a reason.

PORT_M. Criterion 8 = 4.
- s1: I removed `Fingerprints[str]` from `DbmFile`. Output: `! refused: [stock-without-fingerprints] the input db: the stock DbmFile offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it … so none of its 4 case(s) runs`, exit 1. This tells me what is missing and why it matters. It gives only the test's line, not the line of `DbmFile`.
- s2: `! dbm_set_get_value › write_and_read(backend, some_key) == b'some value'   tests/test_dbm_backend.py:120 · assert at line 86`, then `[stock-changed-in-reading] … a check reads what the act made, and changes nothing`. It names the check, the case and the line, and implies the fix: move the write into the act.
- s3: the literal seed passed (28 passed, exit 0). That is correct: `restore` writes back every key, so the overwrite was undone. Nearest: I narrowed `restore` to delete only added keys, and pre-made the file with `shared=b'orig'`. Output: `✗ dbm_delete › stock … [stock-left-changed] dbm_delete (…:116) left the stock DbmFile changed: after its restore (…:52) its fingerprint differs`, then `⊘ condition_delete blocked: the stock DbmFile is dirty since dbm_delete …`. It points at the restore line. It does not show which key differs, which is why I scored 4, not 5.
- s4: `! proxy_delete refused … [stock-parameter-set] line 130: the input db: use(DbmFile, name=…) sets the input of a stock; a stock's state comes from acts, so a case cannot set it`. Clear. The bracket says "parameter" while the message says "input".
- s5: `✗ dbm_delete › tmpdir … [temporary-directory-left] its temporary directory …/case-6ismzo2x could not be removed, and is kept: PermissionError … '/…/locked'`, 4 times. It names the path and the cause.
- s6: `✗ test_progressive_format › tree … [file-left-in-tree] the case made or changed seed6.log, which is kept`, exit 1.

Criterion 9 = 4. I wrote `# purba: suppress[file-left-in-tree] seed 6: loguru's file sink writes seed6.log on purpose` above `@before`. The name was copied from the failing line; the syntax came from FORM.md. Output: `⚠ suppressed [file-left-in-tree] … seed6.log, which is kept`, then the reason on the next line, and the count line `· 1 suppressed`, exit 0. The guardrails worked:
- a typo got `names no check; did you mean 'file-left-in-tree'?`
- a missing reason got `suppress[file-left-in-tree] gives no reason`
- a stale suppression got `! line 71 suppresses file-left-in-tree, which test_progressive_format does not break`, `1 project error`, exit 1.

A reader of the test file can tell from the name alone that the test leaves a file in the tree. It is not a 5 because the failing line does not show the comment syntax.

PORT_Q. The output is identical to M's except for the bracket names.

Criterion 8 = 4:
- s1: `[no-fingerprints]`
- s2: `[reading-changed-stock]`
- s3 (nearest variant): `[stock-not-restored]`, same blocked lines.
- s4: `[stock-set-by-case]`
- s5: `[directory-not-removed]`
- s6: `[tree-changed]`

Name by name against M:
- M is a little clearer on s1, where Q drops the subject ("no fingerprints" of what?).
- M is a little clearer on s5, where Q drops "temporary".
- M is a little clearer on s6, where "tree-changed" does not say that the file stays.
- Q is a little clearer on s4, because it names the case, which is what must change, and it avoids M's parameter/input mismatch.
- Q points at the restore on s3.
- s2 is a tie.

Overall this is not a full point of difference.

Criterion 9 = 4. The same mechanics and guardrails as M (`did you mean 'tree-changed'?`, `gives no reason`, `1 project error`). In the test file, `suppress[tree-changed]` leans on the reason line more than M's name does: "tree" has no explanation outside FORM.md.

3. STRONG AND WEAK POINTS

- ORIGINAL. Strong: no ceremony. Weak: all six breaches are silent. Also, pytest 9.2 never calls the module's `teardown()`, so even the baseline leaves `test_51122160.db.db` and `.rw.lock` behind (this confirms K's NOTES).
- K. Strong: the baseline cleans up the dbm files (verified). Weak:
  - all six breaches are silent;
  - a TempDir that cannot be removed is kept silently, against its own docstring;
  - a case field named like a fixture parameter is dropped silently (s4).
- M. Strong:
  - every breach that has a counterpart gives a named line with the case and a file:line;
  - the stock blocks later cases that take it (s3b);
  - the suppression is checked for its name, its reason and staleness.
  Weak:
  - no fingerprint diff on `stock-left-changed`;
  - the s1 refusal gives no line of `DbmFile`;
  - the suppression syntax is not printed on the failing line.
- Q. The same as M. Its names are sentence-shaped (`reading-changed-stock`, `stock-not-restored`, `stock-set-by-case`), but three of them drop the subject (`no-fingerprints`, `directory-not-removed`, `tree-changed`).

4. No sum, ranking or weighting is given.

5. BUGS AND ROUGH EDGES (not scored)

- M and Q: a dirty stock outlives the run. I reran s3b against the file the first run left dirty: `28 passed`, exit 0. The breach shows once, then becomes the next run's baseline (confirms NOTES claim 2).
- M and Q: `use(DbmFile, name=…)` types as `DbmFile`, not `str`. pyright: `Argument of type "DbmFile" cannot be assigned to parameter "db" of type "str"`. ty: `Expected str, found DbmFile`. So suppressing `stock-parameter-set` would still leave a type error.
- M and Q: the dbm file lives at `tempfile.gettempdir()` at import. Without TMPDIR it is `/tmp/test_<hex>.db`, shared across runs.
- K: oxitest accepted a fixture parameter with a default and ignored it without a notice.
- Reading the venv was denied. I found K's `TempDir` through `python -I -c "import oxitest; print(...__doc__)"` and the oxitest CLI, not by reading files.
- I restored write permission on the 16 seeded `locked` folders under `_review/tmp/`, so `_review/` can be removed.

Not checked: seeds 1–5 in the loguru file, and whether M and Q refuse a suppression of a check that can never be suppressed (FORM.md says they do).
