All four versions catch all four seeds. Every seeded run exits 1, and none passes. Where they differ is how the failure is printed. PORT_M gives a one-line verdict with no noise on every seed. PORT_K gives the best diff on the changed-message seed, but its warning port reports seed 3 poorly. PORT_T's lines start in oxitest's own files. On criteria 1 to 7, the original is the simplest to use. PORT_T is the most faithful port and states intent best, but its fixture idiom fails both type checkers and its framework is the heaviest. PORT_K and PORT_M are small, self-contained runners. PORT_K's try-and-store idiom costs it on readability, clarity and the smallest-test count.

All work is under `/tmp/claude-rating-1616-68dc11/blind/rater3/_review/`. Copies are `base_*`, `s{1-4}_*`, `add_*`, `min_*`, `err_*` and `fal_*`. The outputs are in `out_s{seed}_{version}.txt`, and the helper scripts are `run.sh` and `seed.sh`. All four baselines pass 21/21 with exit 0, and the type-checker counts match each CHECKERS.txt.

## 1. Scores

| | c8 s1 | c8 s2 | c8 s3 | c8 s4 | 1 Read | 2 Clar | 3 Ease | 4 Tester-cx | 5 Impl-cx | 6 MWT | 7 Fid |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 5 | 5 | 5 | 4 | 5 | 4 | 2 | 5 | n/a |
| PORT_K | 4 | 5 | 3 | 5 | 3 | 3 | 3 | 2 | 4 | 3 | 3 |
| PORT_M | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 3 | 4 | 5 | 4 |
| PORT_T | 3 | 4 | 4 | 4 | 4 | 5 | 3 | 3 | 1 | 5 | 5 |

## 2. Evidence

### ORIGINAL_pytest
- **Seed 1** (exit 1, 1 failed): `E Failed: DID NOT RAISE ValueError`, under the source line `with pytest.raises(ValueError, match=r".* most likely a mistake")` at :86. You get the type, the pattern and the line. It does not say that the call returned normally.
- **Seed 2** (5 failed): `E - Invalid format, color markups are not balanced` / `E + ...could not be parsed correctly`. The `-` and `+` lines have no labels, and the whole source is printed again for each of the 5 cases. The input is shown: `format = '<red>'`.
- **Seed 3**: `DID NOT WARN. No warnings of type (<class 'UserWarning'>,) were emitted. Emitted warnings: [].` This is complete.
- **Seed 4**: `Regex pattern did not match any of the 2 warnings emitted. Regex: "'target' is used by an argument" Emitted warnings: [UserWarning("The name 'target' is shared by an argument…")…]`. This is complete.
- **C1:** the loguru test file has 67 non-blank lines and the conftests 22. The parametrize tables are compact.
- **C2:** `raises`/`warns` with `match=` show the intent. Case ids are opaque on screen: `test_invalid_format[format2]`, `test_format[e-<lambda>-e]`.
- **C3:** the None case is a one-token edit (`[-1, 3.4, object(), None]`). The click test and my own two tests worked the first time: 25 passed. Checker counts stayed at 9/9, all in the copied conftest.
- **C4:** fixtures by name, conftest.py, autouse with a yield teardown, `parametrize("a, b", rows)`, `raises`, `warns`.
- **C5:** pytest is not in the folder. In the venv, `_pytest` and `pytest` hold 39,933 lines, plus 2,094 lines of pluggy. The port needs no workaround.
- **C6:** see section 4.

### PORT_K
- **Seed 1**: `✗ … › try … the \`try\` at line 161 expects ValueError, and the statement did not raise it at :162 logger.add(writer, format=format)`, then `⊘ 'most likely a mistake' in got blocked: the act did not end as the test says`. It names the statement. The pattern sits on a separate line with unclear wording.
- **Seed 2**: `expected 'Invalid format, color markups could not be parsed correctly' (str) / reading '…are not balanced' (str) / why they differ from character 30 / inputs writer=use(writer) format='<red>'`. This is the best diff of the four.
- **Seed 3**: `✗ len(seen) >= 1 expected 1 (int) reading 0 (int) why \`0 >= 1\` does not hold`, then a second ✗ `reading it raised IndexError: list index out of range`. "No warning" has to be inferred. "expected 1" misstates a `>=` check, and the IndexError is noise.
- **Seed 4**: `expected "'target' is used by an argument" / reading "The name 'target' is shared by an argument…"`. This is clear.
- **C1:** the loguru file has 130 non-blank lines. `writer=use(writer)` appears 20 times and `@before(reset_logger)` 8 times. Each raise takes a 6-line try block: :111-117, :127-132, :160-165.
- **C2:** the try idiom (`got = None; try…; assert got.startswith(…)`, :112-117) hides that a raise is expected. The click port at :29-30 checks `len(seen) >= 1` and only the first warning. The case names help (`markup_crossed`, `format_level_twice`).
- **C3:** the None case is one line and passed. My first click test was refused: `line 46: the expected value computes \`UserWarning\`; an expected value is a literal…`. The hint points to literals or inputs, but the shape that works is `assert isinstance(seen[0].message, UserWarning)`. After that fix, 25 passed. Checker counts are unchanged at 13 pyright / 12 ty, but 4 of those errors come from the form's own `got = None` idiom (:117, :165) and the `format: object` call (:114). A case with a missing input is caught by the runner (`gives no 'writer', an input of test_invalid_format with no default`) and by pyright (`Argument missing for parameter "writer"`).
- **C4:** FORM.md has 239 lines. To write these files a tester needs `case`, `use`, `before`, the rule that the act ends at the first check, the allowed check shapes, the literal-expected rule, the one-path rule for the act, the try-of-one-path idiom, `catch_warnings(record=True)`, and "a test with cases has no default".
- **C5:** run.py has 3,546 lines and cases.py 242, both in the folder; run.py has 126 top-level functions and classes.
- **C7:** all 21 items and every value are kept. It checks more: `test_invalid_format` now checks the message prefix. It checks less: the click port never checks the `UserWarning` category. It checks differently: only `seen[0]` is checked, where pytest.warns matches any warning. The teardown of `reset_logger` is dropped, which is harmless with one forked process per case.

### PORT_M
- **Seed 1**: `the \`raises\` at line 154 expects ValueError matching '.* most likely a mistake', and the statement did not raise it`. One line holds the type, the pattern and the verdict.
- **Seed 2**: `expects ValueError matching '^Invalid format…correctly$', and it raised 'Invalid format, color markups are not balanced'` plus `inputs … format='<red>'`.
- **Seed 3**: `the \`warns\` at line 24 expects UserWarning matching "'target'…", and the statement did not warn it`. Two `⊘ … blocked` lines follow.
- **Seed 4**: `…and it warned "The name 'target' is shared by an argument…", "…"`. Two `⚠` notes repeat the warnings.
- **C1:** 120 lines. It has the same `use(writer)` and `@before` repetition as PORT_K, but `with raises(…)` reads like pytest.
- **C2:** at :154, `with raises(ValueError, match=r".* most likely a mistake")` shows the intent directly. The case names help.
- **C3:** all additions passed the first time (25 passed), with no new checker errors (11/10). The missing-input error is the same as in PORT_K.
- **C4:** FORM.md has 247 lines. It is PORT_K's form plus `raises` and `warns`, with their rules: one type, `match=` by keyword only, type-alone refused, and each ends the act.
- **C5:** run.py has 3,565 lines and cases.py 322.
- **C7:** the mapping is 1:1, with the same types and `match=`. It checks more: `test_invalid_format` gets a `match=` it did not have, because the form forces it (NOTES says so). The teardown is dropped.

### PORT_T
- **Seed 1**: the failure block starts at oxitest's own `_bridge/_raises.py:40 raise AssertionError(msg)`. The trace leads to test line :185, and the message is `└ Expected ValueError to be raised`. The pattern appears only in the source line, and the paths are long absolute paths.
- **Seed 2**: `└ Pattern '^Invalid format…correctly$' not found in 'Invalid format, color markups are not balanced'`, with `fmt = '<red>'`. The framework frame comes first.
- **Seed 3**: `└ No warning of type 'UserWarning' was raised`, with frames from `_warns.py` and `contextlib.py`.
- **Seed 4**: `└ Pattern "'target' is used by an argument" not found in any 'UserWarning' warning messages. Got: ["The name 'target' is shared…", …]`.
- **C1:** the loguru file has 142 lines and the fixtures file 26. There are 4 frozen dataclasses. The TYPE_CHECKING stand-in at :15-23 and a two-checker ignore at :137 add noise. Otherwise it is familiar Python.
- **C2:** the assert messages state the intent. Example: :102-104 says "a format function that omits {exception} must not get the traceback appended". The cases have good names.
- **C3:** all additions passed the first time (25 passed). Every new test that uses `oxi.Fixture[CliRunner]` adds one pyright error (`Cannot access attribute "invoke" for class "Fixture"`) and one ty error (`invalid-type-form`), so counts went from 1/1 to 3/3. An assert without a message gives only `bare-assert line 194 … aborting (exit 3)`, and no test runs. `-vv` prints only dots, so you cannot see that a new test ran.
- **C4:** a tester needs `oxi.fixture(lifetime=, autouse=)`, `oxi.Fixture[T]` (an unannotated parameter is not injected), `__fixtures__.py`, one frozen-dataclass case class for each parametrized test, `oxi.raises`/`oxi.warns`, strict-mode rules, and the `Iterator[None]`-instead-of-`Yields` rule.
- **C5:** oxitest holds 16,975 lines of Python plus a 14 MB compiled extension, `_oxitest.cpython-312…so`. `__all__` has 45 names. The port carries 3 workarounds. I confirmed one by deleting the stand-in: `NameError: name 'FormatFunction' is not defined`, 1 collection error, exit 3.
- **C7:** the same checks on all 20+1 items. It adds messages, renames `format` to `fmt`, makes the writer a class, and keeps the autouse teardown.

## 3. Strong and weak points

- **ORIGINAL_pytest:** strongest on ease (a one-token case edit, no new checker errors) and on warning failures (seeds 3 and 4 are complete). Weak on the seed-2 diff (unlabelled -/+, printed 5 times) and on opaque ids (`format2`). The framework is large: about 42k lines.
- **PORT_K:** the seed-2 report (expected, reading, first differing character, inputs) is the best of the four. The runner is in the folder and readable (3.8k lines). Weak: the try idiom adds lines and causes type-checker errors (:117, :165). The click port drops the category check and reports seed 3 as `0 >= 1` plus an IndexError. It refused `is UserWarning` with a hint that does not lead to the fix.
- **PORT_M:** every seed gives one clear line that names the expectation and the outcome. It took my additions the first time with no new checker errors. Weak: `writer=use(writer)` 20 times and `@before` 8 times. The form forces an extra `match=` on `test_invalid_format`, which changes fidelity.
- **PORT_T:** the most faithful port; its assert messages state intent; its MWT is as small as pytest's. Weak: failure blocks start in oxitest's own files, and the `Fixture[T]` idiom fails both checkers on each use. The port works around stub-only types and `Yields`. The strict-mode error is terse and stops the whole run. `-vv` shows no test names.

## 4. Minimum-working-test counts (non-blank lines; all pass)

| | loguru `filter=filter` | click `_click_default_help` |
|---|---|---|
| ORIGINAL_pytest | 5 lines; `pytest`, `logger`; knows `pytest.raises` | 10 lines; `click`, `pytest`, `CliRunner`; knows `pytest.warns` |
| PORT_K | 8 lines; `logger` only; knows the try-of-one-path shape and `got = None` | 12 lines; `warnings`, `click`, `CliRunner`; knows `catch_warnings(record=True)` and the `isinstance` and `in` check shapes |
| PORT_M | 5 lines; `cases.raises`, `logger` | 10 lines; `click`, `cases.warns`, `CliRunner` |
| PORT_T | 5 lines; `oxitest as oxi`, `logger`; knows `oxi.raises` | 10 lines; `click`, `oxi`, `CliRunner`; knows `oxi.warns` |

The files are in `_review/min_*/tests/`.

## 5. Rough edges (not scored)

- **PORT_K and PORT_M:** the first run of the click minimum test failed with `[file-left-in-tree] the case made or changed app/click/__pycache__/_textwrap.cpython-312.pyc`. Python writes bytecode for a lazily imported module of the code under test, and that folder is watched. A rerun passes.
- **PORT_T NOTES:** they name `tests/__fixtures__.py`, but the file is `tests/loguru/__fixtures__.py`. They also leave out the click file's pyright and ty errors.
- **PORT_T:** `RUN.md`'s `-vv` gives only `.....................`.
- **PORT_K and PORT_M:** a failed seed run also prints a `random was seeded … --seed N` line, even though no test uses `random`.
- **PORT_K, seed 3:** a check reading `seen[0]` gets an IndexError, which is reported as a second failure.

Checks I did not run: I did not run the type checkers on the `min_*` tests. I did not falsify my own loguru markup test; I did falsify the "no warning" click test in all four versions, and each one failed. The PORT_K/PORT_M seed-1 scores (4 and 5) rest on a fine distinction.
