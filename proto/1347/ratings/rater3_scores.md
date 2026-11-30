# Rater 3

The rater's report, word for word. [`KEY.txt`](KEY.txt): K = purba with a tag on the decorator, M = purba with a tag in a comment, W = oxitest.

The original pytest file is still the easiest to write and change. On fidelity it scores 5 because it is the reference. Of the three ports, M (purba, tag as a comment) reads and fails most clearly. But type checkers cannot see its tag, and a misspelled `# purba:` prefix drops the tag with no message. K (purba, tag as a decorator) costs an extra import, but the type checkers check its tag. W (oxitest) is the most faithful port and the quickest to extend. It also has the heaviest framework: one bad mark stops the whole run, and a tag filter that picks nothing exits 0.

**1. Scores** (5 = best; for both complexity rows, 5 = simplest)

| # | Criterion | ORIG | K | M | W |
|---|---|---|---|---|---|
| 1 | Readability | 4 | 3 | 4 | 3 |
| 2 | Clarity | 3 | 4 | 5 | 4 |
| 3 | Ease of use | 5 | 2 | 2 | 4 |
| 4 | Complexity for the tester | 3 | 3 | 3 | 2 |
| 5 | Complexity of the implementation | 2 | 3 | 4 | 1 |
| 6 | Minimum working test | 5 | 5 | 5 | 4 |
| 7 | Fidelity | ref (5) | 4 | 4 | 5 |
| 8 | Put a tag | 5 | 3 | 4 | 4 |
| 9 | Two tags | 5 | 4 | 4 | 3 |
| 10 | Misspelled tag word | 2 | 5 | 5 | 3 |
| 11 | Misspelled tag form | 3 | 4 | 3 | 3 |
| 12 | Type checker | 2 | 4 | 1 | 2 |

**2. Per version**

**ORIGINAL (pytest)**
- Strongest: cost of a change. The new case was one line, `("g", "{message}!", "g!\n"),`, and my new test was 4 lines. Both passed on the first run (`23 passed`).
- Weakest: tag safety. `@pytest.mark.smkoe` still ran, with only a `PytestUnknownMarkWarning: … is this a typo?` and exit 0. A `-m smoke` run would leave it out.
- The case ids say little, such as `test_invalid_format[format2]` and `test_format[e-<lambda>-e]`. The dateutil asserts have no messages.

**K (purba, `@purba.tag("smoke")`)**
- Strongest: the tag is a typed call. `@purba.tag(1)` gets `Expected str, found Literal[1]` from ty, and pyright reports the same.
- Weakest: cost of a change. Each case is a 7-line function. The file is 223 non-blank lines against 111, with 20 copies of `reset_logger()` + `make_writer()` and 9 copies of `error = None`/try/except.
  - My new test took 3 runs: first `[assert-before-expectation] line 263`, then `[type-alone] line 271`. No rules sheet names `[type-alone]`.
- The names `test_format_a`…`_f` and `re.search(...) is not None` hide intent. A failure prints `expected is not None (NoneType) / reading None`.
- Fidelity:
  - Checks more: 6 truthiness asserts became `is True`.
  - Checks less: the reset after each test is gone, and `tag(smoke)` now picks 4 cases instead of 1.
  - Checks differently: the dateutil test is split into 4 tests that rebuild their state, and try/except replaces `pytest.raises`. Mutants for "did not raise" and for a wrong expected value both failed, as they should.

**M (purba, `# purba: tag[smoke]`)**
- Strongest: clarity. The names say what each test does (`test_format_level_twice`, `test_YMD_could_be_day_year_only`), and the error check is `str(error) == "Invalid format, …"`. A failure prints `the try at line 157 expects ValueError, and the statement did not raise it`.
- Weakest: tools cannot see the tag.
  - With `# purba: tag[1]`, ty printed `All checks passed!`.
  - My probe `# prbua: tag[smoke]` gave `24 cases: 24 passed`, exit 0, and `tag(smoke)` silently ran 3 of the 4 tests.
- Fidelity: the same as K. The anchored `^…$` match becomes `==`, and the `.*` search becomes `in`; both are equivalent here.

**W (oxitest)**
- Strongest: fidelity and ease of extending. It keeps the same 9 tests and 21 items. A case is one line. ty and pyright flagged a misspelled `expectd=` before the run. A probe confirmed that `oxi.raises(match=)` is enforced.
- Weakest: the size of the framework. It has 52 public names and a 137-line `run --help`. The port also needed workarounds:
  - a `TYPE_CHECKING` stand-in at lines 15–23;
  - a combined `# pyright: ignore[…]  # ty: ignore[…]` comment on line 137.
- A failed `raises` points first into `oxitest/_bridge/_raises.py:40`, not the test.
- Fidelity:
  - Checks more: every assert has a message.
  - Checks less: an exception in fixture teardown still exits 0 (probed; NOTES says so too).

**3. Criteria 8–12, one line per version**

**8. Put a tag**
- ORIG 5: I added `@pytest.mark.slow` and `"slow"` in markers. Registering is optional (without it you only get a warning). `-m slow` printed `1 passed, 20 deselected`.
- K 3: I added three lines: the decorator, `import purba`, and `slow = "…"`.
  - Without the import: `[foreign-decorator] … the file does not import purba`, and 20 tests were blocked.
  - Without the registration: `holds no tag "slow"; did you mean "smoke"?`, exit 3.
- M 4: I added the comment and `slow = "…"`, with no import. An unregistered tag gets the same misleading "did you mean smoke".
- W 4: I added the decorator and `"slow: …"`. Without the registration you get a collection error with a hint ready to paste. The run printed only `.`, so you need `oxitest query tests` to see which test ran.

**9. Two tags**
- ORIG 5: two stacked decorators. `smoke and not slow` printed `21 deselected`, exit 5.
- K 4: 4 lines, because the test is split into 4. Both tags picked `4 cases: 4 passed`, and smoke-not-slow printed `0 cases`, exit 2.
- M 4: the same, written as 4 comment lines.
- W 3: one line. But `mark(smoke) & !mark(slow)` printed `no tests ran` with **exit 0**.

**10. Misspelled tag word (`smkoe`)**
- ORIG 2: the test ran, with a warning only.
- K 5: `holds no tag "smkoe"; did you mean "smoke"?`. Only that test was blocked, and the printed lines were enough to fix it.
- M 5: the same line, and also enough.
- W 3: `unknown marker 'smkoe'`, 0 items collected, exit 3. The hint says to register `"smkoe: <description>"`, which is the wrong fix.

**11. Misspelled tag form (`mrak`, `tga`)**
- ORIG 3: an `AttributeError` with a caret at line 6. The whole session stopped and no test ran.
- K 4: `the decorator purba.tga is not purba's`. Only that file's 4 tests were blocked, but there is no line number.
- M 3: the best message (`line 4 … a tag reads # purba: tag[<word>]`), and only that test was blocked. But no type checker sees it, and a misspelled prefix fails silently.
- W 3: a traceback through `_bridge/_loader.py:184`, then 0 items and exit 3.
- In ORIG, K and W, both checkers had already flagged the misspelled form before the run.

**12. What a type checker sees**
- As tagged, both checkers said nothing about the tag in any version.
- ORIG 2: `@pytest.mark.1` is a syntax error (`Expected newline, found float`).
- K 4: `@purba.tag(1)` was flagged by both checkers. They cannot catch a misspelled word such as `smkoe`.
- M 1: both checkers stayed silent both times.
- W 2: `oxi.mark.smoke` reveals as `Any`, and `@oxi.mark.1` is a syntax error.

**4. Ranking**

Weights out of 100: Clarity 15, Ease of use 15, Fidelity 15, Readability 10, tester complexity 10, implementation complexity 5, minimum test 5, and criteria 8–12 at 5 each. ORIGINAL gets 5 for fidelity as the reference.

1. ORIGINAL 77
2. M 73
3. K 70
4. W 69

Leaving fidelity out and rescaling to 100 gives ORIGINAL 73, M 72, K 68, W 64, so the order holds.

**5. Minimum working test**

All four versions need 6 non-blank lines and one import (`from loguru import logger`). The tester must know the `test_` prefix and `assert`.
- K and M also need `[tool.purba]` in `pyproject.toml`, which the version already has. Their run also printed loguru's stderr line into the output.
- W also needs an assert message. My first attempt got `bare-assert line 8`, exit 3.

The files are in `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/37fe391f-8ebe-4ac2-986a-46430b143f33/scratchpad/eval/blind/rater3/_review/min/`.

**6. Bugs and rough edges (not scored)**
- **purba**:
  - `[type-alone]` and `# purba: suppress[…]` exist but no rules sheet documents them.
  - `[type-alone]` is satisfied by binding the exception and never checking it.
  - A malformed `# purba:` comment is caught in a full run but silently left out of a `tag(...)` run.
  - Test output is not captured.
  - The NOTES of K and M name run files that are not in their folders.
  - In K and M, pyright reports one error for every `writer.read()` (30 at baseline), so a real error is hard to see.
- **oxitest**:
  - `-v` and `-vv` print only dots.
  - The query `mark(smkoe)` silently selects 0 tests.
  - An invalid query prints ANSI escape codes even with `--color=never`.

I did not verify W's collection-time `get_type_hints` claim, and I did not read either runner's source. The implementation scores come from the public API, the help output, tracebacks and probes. Splitting the dateutil test in K and M made criterion 9 cost 4 edits instead of 1.
