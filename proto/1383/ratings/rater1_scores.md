# Rater 1

The rater's final answer, word for word. Its letters: PORT_K = oxitest, PORT_M = decorator, PORT_W = comment ([`KEY.txt`](KEY.txt)).

The two purba ports come out on top. They tie on criteria 1–11, and the type checker breaks the tie for **M**, the version with the decorator mark. purba has the only messages that judge a known failure correctly: "a known failure passed, so remove its mark", and "a test takes one switch" when a test also has a skip. The cost is a long repetitive file: 245 lines against pytest's 87. **K (oxitest)** ports the test checks most faithfully and is the only version clean under both type checkers. But its known-failure workflow is the weakest. Its screen output never names an xfailed or xpassed test. A typo in a mark name stops every test in the run, and its hint points at the wrong fix. Neither checker sees its marks. **W (purba, comment mark)** gives the best message for a misspelled mark, but no type checker can see a comment.

**1. Scores (5 = best; complexity rows: 5 = simplest)**

| criterion | pytest | K | M | W |
|---|---|---|---|---|
| 1 Readability | 4 | 3 | 3 | 3 |
| 2 Clarity | 4 | 4 | 4 | 4 |
| 3 Ease of use | 5 | 3 | 3 | 3 |
| 4 Tester complexity | 3 | 2 | 4 | 3 |
| 5 Implementation complexity | 2 | 2 | 3 | 3 |
| 6 Minimum test | 5 | 4 | 5 | 5 |
| 7 Fidelity | — | 5 | 4 | 4 |
| 8 Mark a known failure | 4 | 3 | 5 | 5 |
| 9 The bug is fixed | 3 | 2 | 5 | 5 |
| 10 Misspelled mark | 4 | 2 | 4 | 5 |
| 11 Known failure + skip | 2 | 1 | 5 | 5 |
| 12 Type checker (scored apart) | 4 | 1 | 5 | 2 |

**2. Per version**

**pytest**
- Strongest: compact. Adding the case was one tuple line, and the new test needed 4 lines with no errors.
- Weakest: it never judged the xfail + skipif pair. It printed `SKIPPED`, `20 passed, 1 skipped`, exit 0.
- Without `strict=True`, an xpass gives `1 xpassed`, exit 0. This was probed.
- With `reason=1`, pytest crashed: `INTERNALERROR … 'int' object has no attribute 'removeprefix'`, exit 3.

**K (oxitest)**
- Strongest: all 20 items keep their checks under named cases, and ty and pyright are both clean. Typed case classes caught `mesage=` and `fmt=1` in ty (65:10, 65:21, 65:33).
- Weakest: even `--verbose=full` prints only `……x` and `19 passed · 2 xfailed`, with no test name and no reason.
- Clutter: the `TYPE_CHECKING`/`else` workaround (test_add_option_format.py:15-23) and 4 dataclasses. `strict="abort"` refused a new test with no assert message (`bare-assert line 194`, exit 3).

**M (purba, decorator)**
- Strongest: the known-failure lines are the clearest of the four, and the mark is typed. `known_failrue` was flagged by ty and pyright and refused by the runner.
- Weakest: 20 copied functions with a repeated try/`error = None`/assert pattern (test_add_option_format.py:189-315).
- pyright reports 17 `reportFunctionMemberAccess` errors from `make_writer`. Each new test adds more (26 became 28 after I added two).

**W (purba, comment)**
- Strongest: the misspelling error lists the right form: `…a known failure # purba: known_failure[<reason>]…`.
- Weakest: checkers cannot see the mark.
- Its two switches take different forms: a comment for a known failure, but `import purba` and a decorator for a skip.
- One blank line under the comment blocks the whole file: `line 13 marks a known failure above no test`.

**3. Criteria 8–12, one line each**

Criterion 8 (mark a known failure):
- pytest 4: 1 line. It printed `XFAIL … - progressive format drops a character`, `19 passed, 2 xfailed`, exit 0. `strict=True` must be known.
- K 3: 1 line, and the reason is required (a bare xfail gives `missing-mark-reason`, exit 3). The screen shows only `x`.
- M 5: 2 lines, `import purba` and the decorator. It printed `test_progressive_format known failure: progressive format drops a character`, `2 known failures`, exit 0.
- W 5: 1 comment line, same output, exit 0.

Criterion 9 (the bug is fixed):
- pytest 3: `FAILED … [XPASS(strict)]`, exit 1. It gives no next step, and removing the mark leaves `import pytest` unused.
- K 2: `X` and `1 xpassed · 20 passed`, exit 1. No test name, no next step.
- M 5: `failed: a known failure passed, so remove its mark`, exit 1. After the removal: 21 passed, exit 0. An unused `import purba` is left.
- W 5: same line. Removing one comment line is the whole fix.

Criterion 10 (misspelled mark):
- pytest 4: all 21 ran, and the test FAILED with `PytestUnknownMarkWarning: Unknown pytest.mark.xfial - is this a typo?`, exit 1. Enough to fix.
- K 2: `collected 0 items`, so no test in either file ran, exit 3. The hint says to register `xfial`. Following it made the test run unmarked and FAIL.
- M 4: `[foreign-decorator] the decorator purba.known_failrue is not purba's`, exit 4, 20 ran. It does not name the right spelling.
- W 5: the message names the correct form, exit 4, 20 ran. Enough to fix.

Criterion 11 (known failure + skip):
- pytest 2: silently `SKIPPED`, exit 0, pair not judged.
- K 1: `skipif` is an `unknown marker` (0 items, exit 3). Following the register hint made a skip that does nothing (`1 xfailed`). The working form, `oxi.mark.skip(when=…, reason=…)`, came only from runtime introspection. With it the run printed `1 skipped` and did not judge the pair.
- M 5: `project error: the test carries skip_if and known_failure, and a test takes one switch`. The test did not run, exit 4. Removing one switch fixes it.
- W 5: the same message and the same fix.

Criterion 12 (type checker):
- pytest 4: clean as marked. `reason=1` is flagged by ty (`Expected str, found Literal[1]`) and pyright (`reportArgumentType`). `xfial` is not flagged.
- K 1: `reason=1` and `xfial` pass both checkers, and the runner accepts them (exit 0). `oxi.mark` accepts any attribute name at runtime.
- M 5: `reason=1` is flagged by both at 15:22 and refused by the runner. The typo is flagged by both.
- W 2: `known_failure[1]` is the text "1", and the run printed `known failure: 1`, exit 0. Both checkers were silent, before and after the change.

**4. Ranking**

Weighting: criteria 1–11 equally (pytest has no score on fidelity, so I compare averages). Ties are broken by criterion 12, then by criteria 8–11.

1. **M**: 45/11 (4.1)
2. **W**: 45/11 (4.1); loses the tie on criterion 12, 5 against 2
3. **pytest**: 36/10 (3.6)
4. **K**: 31/11 (2.8)

**5. Minimum working test**

All four are 6 non-blank lines with 1 import (`from loguru import logger`), and the body is the same:
```python
def test_message():
    written = []
    logger.add(written.append, format="{message}")
    logger.debug("a")
    assert written == ["a\n"]
```
- **pytest, M, W:** 2 names to know (the `test_` prefix and `logger`). All passed on the first run, exit 0.
- **K:** the first run stopped with `bare-assert line 8`, exit 3. It passed after I added an assert message, so a third rule is needed.

**6. Rough edges (not scored)**
- **purba rule sheet:** TESTS.md line 25 says "A name bound to a literal also works". This is false: `expected = "x: hi\n"` gave `[computed-expected] line 262 computes expected`. W's NOTES claim is confirmed.
- **purba output:** it does not capture output, so loguru's stderr line printed during the minimum test. Piped into `head`, it gave `invocation error: cannot write to stdout: Broken pipe`.
- **W comment error:** it names "tag" and "suppression", which the rule sheet does not document.
- **oxitest:** one collection error, such as a typo in a case class, drops all 21 items. An xpass also exits 1 without `strict=True` (under this config).
- **M/W fidelity:** `reset_logger` runs only before each test, not after. `^…$` match became string equality, and the datetime check became `isoformat()` text.
- **Not checked:** K's NOTES claim that a teardown exception is "only a notice". I did not read the framework source either: it is outside my folder, so criterion 5 is judged from the API and runtime behaviour.
