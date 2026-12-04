# Rater 2's report

Word for word, as the rater returned it. Rater 2's key: K = nest, M = tune, Q = oxitest ([`KEY.txt`](KEY.txt)).

RATER 2 REPORT. All work is in `<eval>/blind/rater2/_review/`.

**Summary.** I ran every version, made every change the brief asked for, and ran pyright and ty on each.
- **K and M are the same code except for one thing.** Their `run.py` files are byte-identical (`diff` gives 0 lines). The only difference is how a case sets an input of a fixture the test does not name: K nests it (`dirs=use(dirs, uid=use(uid, value=0))`), M lists it (`tune=[use(uid, value=0)]`). So the two score the same everywhere except criterion 8, where M's flat `tune` was shorter.
- **Both K and M catch mistakes well.** Each mistake I made was refused with a line number and a fix hint, and pyright and ty caught every misspelled input. Their weak point is the failure screen: it hides the value that decides the result.
- **Q (oxitest) keeps the original checks most faithfully, but it is the hardest to use.** It cannot set the input of a fixture the test does not name. It said nothing about a case written on a fixture (exit 0). It also needed type-checker workarounds.
- **Original pytest remains the simplest overall.**

**1. Scores** (1–5; 5 = best, and 5 = simplest on rows 4 and 5)

| Criterion | ORIGINAL pytest | K (nest) | M (tune) | Q (oxitest) |
|---|---|---|---|---|
| 1 Readability | 4 | 4 | 4 | 3 |
| 2 Clarity | 4 | 3 | 3 | 4 |
| 3 Ease of use | 4 | 4 | 4 | 3 |
| 4 Complexity for the tester | 3 | 2 | 2 | 2 |
| 5 Complexity of the implementation | 3 | 2 | 2 | 2 |
| 6 Minimum working test | 5 | 5 | 5 | 4 |
| 7 Fidelity | ref | 4 | 4 | 5 |
| 8 Fixture input the test does not name | 4 | 4 | 5 | 2 |
| 9 Two mistakes | 4 | 5 | 5 | 2 |

**2. Per version**

**ORIGINAL pytest**
- Strongest: the shortest version. The loguru file is 87 lines (K/M 158, Q 186). Every failure shows real values: `{'foo': '0o700'} != {'foo': '0o750'}`, with the id `[config-user]`.
- Weakest: no help from the type checkers, and a case's values are positional. `pytest.param(0, "/xdg/site/foo", id="root")` only means "uid 0" once you read the header and `indirect=["uid"]`.
- The conftest already gets 9 pyright errors (`conftest.py:15`, `:27–31`) before any change.

**K (nest)**
- Strongest: cases have named inputs, both type checkers and the runner check them, and refusals are precise. A typo gave `gives 'mesage', which is no input of test_format; did you mean 'message'?`, and pyright and ty flagged the same line.
- Weakest: the failure screen hides the decisive value.
  - In the platformdirs failure, the inputs line reads `uid=use(uid, value=…)` and the reading is `{'foo': False, 'sub': False}`.
  - The cause is the rule against a computed expected value, which pushed the comparison into the reading (`test_unix.py:75`).
- Rules sheet: `FORM.md` is 202 lines. The runner `run.py` is 3120 lines and uses AST rewriting, a fork per case, and path tracing.

**M (tune)**
- Same as K, except in criterion 8: `tune=[use(uid, value=0)]` is flat and readable.
- The runner refuses a tune of a fixture the test does not reach, and names the line: `tune=[use(root_owned_paths, …)] sets the inputs of root_owned_paths, which no input of test_user_data_dir_follows_uid uses`.
- Weakest: on a failure, the inputs line drops the tune completely (`inputs expected='/xdg/HOME/foo'`). Nothing on screen shows the uid.

**Q (oxitest)**
- Strongest: fidelity. The asserts are unchanged plus messages, and it keeps the teardown, `_reload_after_test` and pytest's item ids. Failures show a diff and the intent: `uid 1000 places the config file's new dirs with mode 0o750`.
- Weakest: workarounds and fixture semantics.
  - `Fixture[T]` and `FixtureRef[T]` fail both type checkers, so the port aliases them under `TYPE_CHECKING` (`test_unix.py:26–29`). It also needs a runtime stand-in for `FormatFunction` (`test_add_option_format.py:18–23`).
  - There is no indirect parametrize, so uid is split into `uid_root` and `uid_user`.
  - `-vv` prints only dots. Failure locals show `uid = <function uid_user …>`, not the value.

**3. Criteria 8 and 9, one line each**

Criterion 8:
- ORIGINAL 4: 12 non-blank lines, passed, both checkers silent. A case alone does not say which slot is the uid: `pytest.param(0, "/xdg/site/foo", id="root")`.
- K 4: 16 lines, passed. A `valu=` typo was caught by pyright, ty and the runner ("did you mean 'value'"). The case shows the uid, but the line is long and you need to know the chain test → dirs → uid.
- M 5: 12 lines, passed, with the same typo checks. `tune=[use(uid, value=0)]` shows the uid on the case line.
- Q 2: the natural attempt failed with `AmbiguousFixtureError: 2 fixtures provide type 'int': 'uid_root', 'uid_user'`. The workaround is a fixture per value (`dirs_root`, `dirs_user`), 20 lines. The case no longer sets uid: you must follow `dirs_root` → `uid_root` → `_patch_geteuid(patch, 0)` to find it. With the port's alias, pyright and ty catch a wrong `FixtureRef`.

Criterion 9:
- ORIGINAL 4:
  - (a) uid set twice: `duplicate parametrization of 'uid'`, exit 2. It names the test, not the line, but is enough to fix.
  - (b) a case on the fixture: `tests/test_unix.py:48 … Failed: Marks cannot be applied to fixtures.`, exit 2. Enough.
- K 5:
  - (a) on one line: Python refuses it (`SyntaxError: keyword argument repeated: uid (line 116)`, file refused, exit 1). Through two paths: `sets the inputs of uid twice … keep one use(uid, …)`, exit 1. Enough.
  - (b) `uid_zero at line 125 is a case of uid, which is no test of this file`, exit 1. Enough. Both checkers stayed silent on (b).
- M 5: (a) `sets the inputs of uid twice, at test_unix.py:114 and test_unix.py:114 … keep one use(uid, …)`, exit 1. (b) the same refusal as K. Both are enough to fix from the line.
- Q 2:
  - (a) `parametrize: field overlap between layers: ['uid']` at line 65, exit 3. Enough.
  - (b) silent: `28 passed`, exit 0, both checkers silent. It surfaces only if a test requests that fixture, and then as `uid() missing 1 required positional argument: 'value'`, with a misleading hint to "check the fixture function body". A tester would find it only by noticing that their cases never ran.

**4. Ranking**

Weights: Clarity 15, Ease 15, Fidelity 15, Criterion 8 15, Readability 10, Tester complexity 10, Criterion 9 10, Implementation 5, Minimum test 5. The original counts 5 on fidelity, since it is the reference.

| Version | Weighted score |
|---|---|
| ORIGINAL pytest | 4.05 |
| M (tune) | 3.85 |
| K (nest) | 3.70 |
| Q (oxitest) | 3.10 |

Without the fidelity row, M (3.82) and ORIGINAL (3.88) are about equal, then K (3.65), then Q (2.76).

**Criterion 3 details.** In all four versions the case "g" was one line and passed on the first run. My new test was `test_extra_field`, which binds `user="ann"` and checks `"ann hi\n"`.
- K and M: the test needs `@before(reset_logger)` and `use(writer)` repeated on it.
- Q: strict mode refuses a missing message (`bare-assert line 194`, exit 3).
- A misspelled case field: pyright and ty caught it in K, M and Q. At run time K/M refused only that case with a hint; Q raised a Python traceback and collected 0 items.
- ORIGINAL has no typing, so the checkers did not help there.

**5. Minimum working test** (files in `_review/min/{O,K,M,Q}/tests/`; all pass)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL, standalone | 6 | 1 (`logger`) | none |
| ORIGINAL, with conftest `writer` | 5 | 1 | the `writer` fixture |
| K | 6 | 1 | none; no import from `cases` |
| M | 6 | 1 | none |
| Q | 6 | 1 | none, but the assert must carry a message (strict abort) |

**6. Bugs and rough edges (not scored)**
- **oxitest, teardown errors:** an exception in an autouse fixture's teardown still gives `24 passed`, exit 0, and only "24 warnings". This confirms the port's note.
- **oxitest, fixtures matched by type:** a fixture parameter whose name matches no fixture is resolved by type. A `FixtureRef` field does not reach a fixture inside another fixture.
- **K/M, factory defaults:** every factory input must have a default, so `uid(value: int = 0)` exists. A case that forgets uid runs silently as root, where the original would error.
- **K/M, "twice" refusal:** it names the same line twice when the case is on one line.
- **K/M, hint for a case of a fixture:** it always suggests `x=use(uid, value=…)` (`run.py:2944–2948`), even under `tune` and for a fixture the test does not name.
- **K/M, pyright warnings:** pyright warns `Expression value is unused` on `1 / 0` (lines 95 and 105). Q avoided this with `_ = 1 / 0`.

I did not read the oxitest source, which is outside my folder. Q's implementation score comes from its API, its runtime docstrings and the port's workarounds. Fidelity scores come from reading the code and one mutation each (`0o700` → `0o750`) in ORIGINAL, K and Q, not from a full mutation run.
