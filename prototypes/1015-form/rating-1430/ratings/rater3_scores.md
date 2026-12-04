# Rater 3's report

Word for word, as the rater returned it. Rater 3's key: K = nest, M = tune, Q = oxitest ([`KEY.txt`](KEY.txt)).

Rater 3 report. I ran every version: the suites, both type checkers, and all the edits under `_review/`.

PORT_K and PORT_M are the same code. `diff` shows they differ only in how a case reaches a fixture the test does not name: K nests it, `dirs=use(dirs, uid=use(uid, value=0))`, and M lists it, `tune=[use(uid, value=0)]`. Both ports are easy to read, refuse mistakes with good messages, and their type checking works. They cost a long rules sheet (2680 words) and a 2781-line runner. PORT_Q is the most faithful port, but it cannot set an input of a fixture. It accepted a parametrized fixture without a word, and both checkers reject its `Fixture[T]` unless the tester writes an alias. The pytest original is still the most familiar, but its checkers see nothing.

All four suites pass: 24 items each. pyright and ty are clean on K, M and Q, apart from pyright's 2 "Expression value is unused" warnings on the original's `1 / 0` lines, which K and M keep. On the original, both checkers report 9 errors, all in the copied conftest.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | K (nest) | M (tune) | Q |
|---|---|---|---|---|
| 1 Readability | 4 | 4 | 4 | 3 |
| 2 Clarity | 3 | 4 | 4 | 4 |
| 3 Ease of use | 4 | 4 | 4 | 3 |
| 4 Tester complexity | 3 | 2 | 2 | 2 |
| 5 Implementation complexity | 3 | 2 | 2 | 2 |
| 6 Minimum test | 5 | 5 | 5 | 4 |
| 7 Fidelity | ref | 4 | 4 | 5 |
| 8 Setting an unnamed fixture's input | 4 | 4 | 5 | 2 |
| 9 Two mistakes | 4 | 5 | 5 | 2 |

**2. Per version**

- **ORIGINAL (pytest)**
  - Strongest: it is short and familiar (67+42 lines, plus a 46-line conftest), and its errors are clear: "function uses no argument 'fromat'".
  - Weakest: the checkers see nothing. My `fromat` typo got no checker error, so pytest only finds it when it collects the tests.
  - The cases are positional tuples, and the failure id is noisy: `test_format[a-Message: {message}-Message: b\n]`.
  - `writer` and the autouse reset come from the conftest and are not visible in the test file.
- **PORT_K**
  - Strongest: every case is one line with named inputs, `format_g = case(test_format, message="g", …)`. A typo is caught three times: by pyright, by ty, and by the runner ("did you mean 'format'?").
  - The failure report has expected, reading, why and inputs lines.
  - Weakest: the platformdirs check became `{name: mode == expected …} == {"foo": True, "sub": True}`. On a wrong mode the screen shows `reading {'foo': False, 'sub': False}`, not the mode. The inputs line hides the value: `uid=use(uid, value=…)`.
- **PORT_M**
  - Same as K. In addition, `tune=[use(uid, value=0)]` is flat, so a reader of one case sees the uid without following the dirs→uid chain.
  - Weakest: the failure's inputs line leaves out the tune completely (`inputs expected='/xdg/site/foo'`).
  - Because `tune` is typed `Sequence[object]`, the checkers accept `tune=[uid]`; only the runner refuses it.
- **PORT_Q**
  - Strongest: it keeps the same checks, the teardown and the reload fixture. Each assert has a message, and a failure shows a full diff of the modes.
  - Weakest: a case cannot set a fixture's input. `uid` became two fixtures, `uid_root` and `uid_user`.
  - Without the alias `type Fixture[T] = T`, the checkers fail. I verified this: pyright says `Operator "/" not supported for types "Fixture"`, and ty reports 3× `invalid-type-form`.
  - Four extra case dataclasses, plus `TYPE_CHECKING` else-branches for the runtime.

**3. Criteria 8 and 9, the deciding evidence**

Criterion 8:
- ORIGINAL 4: `indirect=["uid"]` works on a fixture the test does not name (12 lines). The checkers catch nothing, and you must read the header to know that 0 goes to `uid`.
- K 4: 8 lines, and one case line alone shows `uid=use(uid, value=0)`. pyright and ty caught `value="0"` and `valu=`. But the nesting runs to 119-character lines, and the runner did not refuse the wrong type (the case failed instead).
- M 5: 8 lines, `tune=[use(uid, value=0)]`, readable alone and caught by both checkers. The runner said "sets 'valu' … did you mean 'value'?".
- Q 2: the FixtureRef field never reaches `dirs`. The run gave `AmbiguousFixtureError: 2 fixtures provide type 'int'`, then `unexpected keyword argument 'uid'`. My workaround is two `dirs_*` fixtures (18 lines), so the uid shows only through a fixture's name.

Criterion 9:
- ORIGINAL 4:
  - (a) "duplicate parametrization of 'uid'", exit 2. Fixed from the line.
  - (b) "Marks cannot be applied to fixtures." at tests/test_unix.py:48, exit 2. The line is enough to remove the mark, but not to say how to set the input.
- K 5:
  - (a) "sets the inputs of uid twice … keep one `use(uid, …)`", exit 1.
  - (b) "uid_zero at line 103 is a case of uid, which is no test of this file … `case(test_…, x=use(uid, value=…))`", exit 1.
  - Both were fixed from the line alone; the other cases still ran.
- M 5: the same two messages. The hint in (b) shows the `x=use(…)` form, not `tune`. That was enough here, because the test names `uid`.
- Q 2:
  - (a) "parametrize: field overlap between layers: ['uid']", line 65, exit 3. Fixed from the line.
  - (b) **Silent**: 4 passed, exit 0, in both decorator orders. Only a test that asks for `uid` brings an error, "uid() missing 1 required positional argument: 'value'", and its hint says to check the fixture body, which is wrong. A tester finds it only when a test uses the fixture, and then looks in the wrong place.

**4. Ranking**

Weights: Clarity 20%, Ease of use 15%, Fidelity 15%, Readability 10%, Tester complexity 10%, criterion 8 10%, criterion 9 10%, Implementation 5%, Minimum test 5%. The original has no fidelity score, so its weights are rescaled over the other 85%.

1. **M: 3.95**
2. **K: 3.85**
3. **ORIGINAL: 3.65**
4. **Q: 3.20**

M beats K only on criterion 8, because the flat `tune` beats the nesting. Q loses on 8 and 9, despite the best fidelity.

**5. Minimum working test** (each in `_review/<V>_c6/tests/test_min.py`, all passed)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 (`from loguru import logger`) | `logger`, the `test_` prefix; the autouse reset runs unseen |
| K | 5 | 1 | `logger`, `test_`; no form import needed, and with no `@before` the default stderr handler stays but it still passes |
| M | 5 | 1 | same as K |
| Q | 5 | 1 | `logger`, `test_`, and an assert message is required (strict) |

Body: `writer = []`, `logger.add(writer.append, format="{message}")`, `logger.debug("a")`, `assert writer == ["a\n"]`. Q also needs `, "…"` on the assert.

**Notes on 3, 5 and 7**

Ease of use (3). Each edit took about a minute. In K and M, the new case was 1 line and the new test was 5 lines, including `@before`. In Q, the first run aborted with `bare-assert line 194`, exit 3; it passed after I added a message.

Implementation (5): K and M are a 2781-line `run.py` (AST rewrite, `dis`, `sys.monitoring`, `os.fork` for each case) plus a 236-line `cases.py`. For Q, judging from what it demanded: `get_type_hints` at collection forced a runtime stand-in for the stub-only `FormatFunction`, and fixtures resolve by type. I read Q's API only through `oxitest --help` and Python docstrings.

Fidelity (7):
- K and M check more than the original: `match=` on `test_invalid_format`.
- In K and M the platformdirs check is equivalent, but its diagnostics are weaker.
- K and M drop the reset after a case and `_reload_after_test`. Patches and environment variables are never restored; the fork makes that safe.
- Q keeps every check. It splits `uid` into two fixtures. Its notes say a teardown exception is only a printed notice; I did not verify that.

**6. Bugs and rough edges (not scored)**

- K and M: the runner does not check the type of a fixture input set by a case. `use(uid, value="0")` failed instead of being refused, although FORM.md says the runner checks input types.
- M: a positional tune, `case(test, [use(uid, value=0)], …)`, is silently accepted.
- K and M: the "twice" refusal prints the same location twice (`test_unix.py:123 and test_unix.py:123`) when both uses sit on one line.
- K and M: `if True:` in the act was not refused as a one-way branch, probably because Python folds the constant away.
- Q: failure locals show `uid = <function uid_user …>`, not the value 0 or 1000.
- Q: tracebacks show oxitest from an editable checkout outside the folder (`/home/…/oxitest/python/oxitest/_bridge/_loader.py`).
- Q: the label "bare-assert" for `assert x == y` without a message is misleading.
- My own slip: a `sed` in `PORT_K_c9a` changed a second line. I restored it and ran it again (7 passed).

I did not check Q's claim about the teardown exception. I read oxitest only through its own help and docstrings, not its source.
