# Rater 2 (K = form, M = oxitest)

The rater's final report, as it returned it.

I ran all three versions and did every task in each one. PORT_K is the strongest overall. Its runner checks the shared file's undo itself: it fails the case that broke the undo, names the restore line, and blocks the cases after it. It also fails a case that leaves a file in the working directory. PORT_M ports the tests most faithfully and is clean in both type checkers. But oxitest only prints a notice when a teardown fails, so a broken undo still ends "10 passed", exit 0. A leaked file is not reported at all. The pytest original is simplest to learn and write. It cannot check an undo unless the tester writes the check by hand, and it says nothing about a leaked file.

All runs and edits are under `$EVAL/blind/rater2/_review/` (folders c3_*, c6_*, c8_*, c9a_*, c9b_* and the mutant copies).

## 1. Scores (5 = best; for rows 4 and 5, 5 = simplest)

| Criterion | ORIGINAL | PORT_K | PORT_M |
|---|---|---|---|
| 1 Readability | 4 | 4 | 3 |
| 2 Clarity | 3 | 5 | 4 |
| 3 Ease of use | 4 | 4 | 3 |
| 4 Complexity for the tester | 4 | 2 | 3 |
| 5 Complexity of the implementation | 3 | 2 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | n/a | 3 | 5 |
| 8 Shared file with an undo | 4 | 5 | 2 |
| 9 Two leaks | 3 | 5 | 2 |

## 2. Per version

ORIGINAL (pytest)
- Strongest: it is short and familiar. Adding the case took 1 line and the new test took 6, each on the first try.
- Weakest: the test ids say little (`test_format[e-<lambda>-e]`, `test_invalid_format[format2]`) and no assert has a message.
- The `writer` fixture uses attributes on a function (conftest.py:29-30). That gives 4 pyright errors and 6 ty errors, so neither checker can check a case.
- The 9b leak (`leftover.txt`) passed silently: "11 passed", exit 0.
- pytest 9.2 never calls the module's `teardown()`. A plain run leaves `test_51122160.db.db` and `.rw.lock` in the working directory (I checked this).

PORT_K (its own form, `run.py` plus `cases.py`)
- Strongest: clear output and checks. Each check prints its own text and value. A failure shows `expected`, `reading`, `why` and `inputs`.
- Its errors are precise. For a misspelled input it printed `gives 'mesage', which is no input of test_format; did you mean 'message'?`. For a wrong type it printed `gives message=1 (int), and test_format declares str`. Both checkers also caught the bad `case()` calls (missing, unknown and wrong-typed arguments).
- Weakest: a tester must learn 210 lines of rules in FORM.md. Among them: an expected value cannot be computed (`assert writer.read() == message + "\n"` was refused), and every branch must go both ways.
- pyright starts at 6 errors and ty at 4, so a new error is hard to see. Part of this comes from the form's own rule to give a wrong-typed input the type `object`.

PORT_M (oxitest 4.0.0)
- Strongest: fidelity. Each original assert is kept, it runs the same 28 items, and pyright and ty both report 0 errors.
- Weakest: the undo check is weak. A failed assert in a teardown is only a notice after the summary, and the run exits 0.
- Every case set needs its own frozen dataclass (4 of them in the loguru file). An assert with no message aborts the whole run (exit 3).
- To make one fixture use another, `fx: Fixtures` and a bare name both failed with `undo() missing 1 required positional argument`. Only `oxi.Fixture[str]` worked, and ty then flags it (`invalid-type-form`).
- The port needed several workarounds:
  - a runtime stand-in for `FormatFunction` (test_add_option_format.py:15-23);
  - `str()` around a `FrozenProxy` value (test_dbm_backend.py:111);
  - type-ignore comments for two checkers on one line (test_add_option_format.py:137).

## 3. Criteria 8 and 9, one line per version

Criterion 8 (shared file with an undo):
- ORIGINAL 4: I wrote the check myself as an assert in the undo fixture. With the undo broken it printed `ERROR at teardown of test_add_key[alpha]` and a dict diff, exit 1. With the assert removed it printed only "10 passed". It took 21 lines, and neither checker caught anything.
- PORT_K 5: a no-op restore gave `dbm_set_get_value … left the stock DbmFile changed: after its restore (tests/test_dbm_backend.py:53)`, then 9 cases blocked, exit 1. With the `Fingerprints` base removed it printed `refused: … offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it`, all 10 cases refused. It took +13/−15 lines. Both checkers caught my wrong `Contents` type.
- PORT_M 2: with the undo broken it printed "10 passed", exit 0, plus six `fixture 'undo' teardown failed during …` notices. With the assert removed it was silent. It took 22 lines, two failed attempts to reach the other fixture, and ty flagged `Fixture[str]`.

Criterion 9 (two leaks):
- ORIGINAL 3:
  - (a) `ERROR at teardown of test_overwrite_seed` with `{b'seed': b'2'} != {b'seed': b'1'}`, then test_read_seed failed, exit 1. This names the test but points at the undo's assert line, not at the write.
  - (b) silent, exit 0. A tester would find the file only through `git status`.
- PORT_K 5:
  - (a) `test_overwrite_seed (tests/test_dbm_backend.py:137) left the stock DbmFile changed … restore (…:53)`, and `test_read_seed blocked: … dirty since test_overwrite_seed`, exit 1.
  - (b) `test_uses_scratch › tree … the case made or changed leftover.txt, which is kept`, exit 1. It names the test and the file, but not the fixture `scratch` or its line.
  - The printed lines were enough to find both.
- PORT_M 2:
  - (a) the victim test_read_seed failed (`b'2' != b'1'` at :176), exit 1. The real culprit is named only in a notice below the summary.
  - (b) silent, "11 passed", exit 0.

## 4. Overall ranking

Weighting: criteria 1–7 count ×1 each; criteria 8 and 9 count ×2 each, because they test what the runner does about shared state. Criterion 7 does not apply to the original. Averages: PORT_K 45/11 = 4.09, ORIGINAL 37/10 = 3.70, PORT_M 32/11 = 2.91.

Ranking: **PORT_K > ORIGINAL > PORT_M**.

## 5. Minimum working test (in `_review/c6_*`)

Each passed with 6 non-blank lines and 1 import (`from loguru import logger`). The test is a `test_*` function that does `out = []`, `logger.add(out.append, format="{message}")`, `logger.debug("a")` and `assert out == ["a\n"]`.
- ORIGINAL: names to know are `test_` and `assert`. It passed on the first try.
- PORT_K: the same, plus that a check must be one comparison. It passed on the first try.
- PORT_M: the same, plus that every assert needs a message. The first run aborted (`bare-assert line 8`, exit 3) and passed once I added `, "sink gets a"`.

Ease of use (criterion 3) by attempts:
- ORIGINAL: case 1 line, test 6 lines, both first try.
- PORT_K: case 1 line, test 10 lines, both first try.
- PORT_M: case 1 line; test 17 lines, second try. A missing dataclass field gave a raw Python traceback that showed only the first bad case. A wrong-typed field (`message=1`) ran and passed; only the type checkers caught it.

## 7. Fidelity details

PORT_M (5):
- Checks the same: every assert, and `raises` has no `match` on test_invalid_format, as in the original.
- Checks more: a message on every assert, and the dbm files really are deleted at the end.
- Differs: `format` is renamed `fmt`, and the backend check from `setup_class` runs once per item.

PORT_K (3):
- Checks more: it adds `match=` on test_invalid_format, and it checks that the file is restored after each case.
- Checks less: `setup_class` is dropped. `== NO_VALUE` became `isinstance(…, NoValue)`, which is looser.
- Differs: the file moved from the working directory to `/tmp`. Each case now starts with no file, so the cases no longer share its contents. `teardown_method` is dropped.

## 6. Bugs and rough edges (not scored)

- `oxitest run --help | head` panics (`failed printing to stdout: Broken pipe`).
- `oxitest -vv` prints only dots and never the names of passing tests.
- In oxitest, `fx: Fixtures` on a fixture gives an error that sends you to the fixture body.
- PORT_K's shared file sits in the shared `/tmp`, so two runs at the same time would use the same file. Its runner has no step at the end of a run, so my criterion-8 copy left `/tmp/test_51122160.db.db` and `.rw.lock` behind. I did not delete them, because another rater may be using them.
- PORT_K seeds the file at import. FORM.md does not cover code that runs at module level.

I did not time the edits in minutes, so ease of use is reported as attempts and lines. I did not read oxitest's source: it lives outside my folder, and its tracebacks point there.
