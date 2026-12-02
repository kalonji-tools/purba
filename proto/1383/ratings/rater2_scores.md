# Rater 2

The rater's final answer, word for word. Its letters: PORT_K = comment, PORT_M = oxitest, PORT_W = decorator ([`KEY.txt`](KEY.txt)).

The two purba ports, K (a comment mark) and W (a decorator mark), handle a known failure best. They print the reason, say "remove its mark" when the bug is fixed, and refuse a misspelled mark or a skip paired with a known failure, with a clear line. They pay for it in verbosity: 245 lines, 20 copies of `reset_logger()` and 9 try/except blocks. M (oxitest) is the most faithful and type-clean port, but its runner hides known failures: no test name and no reason, even with `--verbose=full`. A misspelled mark also stops the whole suite. The pytest original is the easiest to write and read, but its mark is the weakest.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| # | Criterion | ORIGINAL | K (comment) | W (decorator) | M (oxitest) |
|---|---|---|---|---|---|
| 1 | Readability | 4 | 3 | 3 | 3 |
| 2 | Clarity | 4 | 4 | 4 | 4 |
| 3 | Ease of use | 5 | 3 | 3 | 4 |
| 4 | Complexity, tester | 3 | 3 | 3 | 2 |
| 5 | Complexity, implementation | 2 | 3 | 3 | 2 |
| 6 | Minimum test | 5 | 5 | 5 | 4 |
| 7 | Fidelity | n/a | 4 | 4 | 5 |
| 8 | Mark a known failure | 4 | 5 | 4 | 3 |
| 9 | Bug is fixed | 3 | 5 | 5 | 2 |
| 10 | Misspelled mark | 3 | 5 | 4 | 2 |
| 11 | Known failure + skip | 3 | 5 | 5 | 2 |
| 12 | Type checker (apart) | 3 | 1 | 5 | 1 |

**2. Per version**

- **ORIGINAL**
  - Strongest: 87 lines. Adding a case was one tuple line, and a new test took 5 lines; both passed on the first run.
  - Weakest: the mark. A misspelled `xfial` silently became a plain failing test (exit 1); only a warning said "is this a typo?".
  - With `reason=1`, the `-rxX` run crashed: `INTERNALERROR> AttributeError: 'int' object has no attribute 'removeprefix'`, exit 3.
- **K (purba, comment mark)**
  - Strongest: every switch case prints a line that says what to do next, e.g. the misspelling line lists `# purba: known_failure[<reason>]`. The mark needs no import.
  - Weakest: the mark is a comment, so ty and pyright never see it.
  - The file is repetitive: 245 lines, and every case is a 6-line function.
  - The checkers report 12 (ty) and 26 (pyright) errors from the untyped `make_writer`, so they cannot help with new code.
- **W (purba, decorator mark)**
  - Strongest: the same runner messages as K, and both checkers also catch `known_fialure` and `known_failure(1)`.
  - Weakest: when I forgot `import purba`, the whole file failed to load. All 20 tests were "blocked", exit 4.
  - The misspelling line ("purba.known_fialure is not purba's") does not name the correct mark.
- **M (oxitest)**
  - Strongest: highest fidelity. It keeps the autouse reset with teardown, `oxi.raises(match=…)` and the real `datetime` comparison, and both checkers pass with 0 errors.
  - Weakest: it never shows which test is x, X or s, and never prints a reason.
  - When the strict mark held (the bug was "fixed"), the run printed "1 xpassed · 20 passed" and exited 1, with no test named. `--lf` then reran all 21.
  - It is harder to learn: frozen dataclass cases, a `TYPE_CHECKING` stand-in (I confirmed it is needed: without it, collection fails with `NameError: name 'FormatFunction'`), and an assert message on every assert.

**3. Criteria 8–12, one line each**

*8. Mark a known failure* (I changed "End" to "Enx" in the expected value)
- ORIGINAL 4: one line, no new import, `XFAIL … - progressive format drops a character`, 19 passed, 2 xfailed, exit 0. Not strict unless you ask for it.
- K 5: one comment line, no import, `known failure: progressive format drops a character`, "19 passed, 2 known failures", exit 0.
- W 4: the decorator plus `import purba`. Without the import, 20 tests were blocked, exit 4.
- M 3: one line, but the run showed only `......x......` and "2 xfailed". The reason never appears.

*9. The bug is fixed* (I set the expected value to `datetime(2014, 4, 25, 20, 0)`, what the parser returns today)
- ORIGINAL 3: `FAILED … [XPASS(strict)]`, exit 1. It does not say to remove the mark.
- K 5: `failed: a known failure passed, so remove its mark`, exit 1. After I removed it: 21 passed, exit 0.
- W 5: the same line and the same result.
- M 2: `X` and "1 xpassed · 20 passed", exit 1, with no name. After I removed the mark: 21 passed.

*10. A misspelled mark*
- ORIGINAL 3: all 21 ran, the test failed, and a warning asked "is this a typo?". Exit 1. The printed lines were enough.
- K 5: project error on line 13 that lists the valid forms. 20 ran, exit 4. The printed lines were enough.
- W 4: `[foreign-decorator] … known_fialure is not purba's`. 20 ran, exit 4. The lines were enough only because the misspelled name is visible.
- M 2: "collected 0 items", so no test ran, exit 3. The hint said to register `xfial` in `markers`. I followed it, and the test ran unmarked and failed.

*11. A known failure and a skip on one test*
- ORIGINAL 3: the test was skipped, exit 0, and the pair was not judged. With RUN.md's `-rxX`, the skip reason is not shown.
- K 5: `project error: the test carries skip_if and known_failure, and a test takes one switch`, exit 4. I removed the skip from that line alone.
- W 5: the same line and the same fix.
- M 2: my pytest-style `skipif` attempt stopped the whole suite (0 items). I had to read the docstring to find `mark.skip(when=…)`. The run then showed only `s`, exit 0, and the pair was not judged.

*12. What a type checker sees*
- ORIGINAL 3: both checkers were clean on the mark as written. Both flagged `reason=1` as "Expected `str`, found `Literal[1]`". They missed `xfial`.
- K 1: a comment is invisible to both checkers, so `[1]` passed both and the runner printed `known failure: 1`.
- W 5: both checkers flagged `known_failure(1)` and `known_fialure`; the runner also refused the number.
- M 1: `reason=1` passed ty, pyright and the runner, and both checkers missed `xfial`.

**4. Ranking**

Weighting: criteria 1–11 weigh the same, averaged over the rows that apply (fidelity does not apply to the original). Criterion 12 is shown apart.

1. **K** — 4.09
2. **W** — 3.91
3. **ORIGINAL** — 3.60
4. **M** — 3.00

If criterion 12 is added at equal weight, W (4.00) passes K (3.83).

**5. Minimum working test**

Files are in `_review/min_*`. Every version needed the same body:

```python
from loguru import logger


def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert "".join(out) == "a\n"
```

| Version | Non-blank lines | Imports | Names to know | First run |
|---|---|---|---|---|
| ORIGINAL | 6 | 1 | the `test` prefix, `logger.add`, `logger.debug` | passed |
| K | 6 | 1 | the same, plus "the expected value is a literal" and "asserts come last" | passed |
| W | 6 | 1 | the same as K | passed |
| M | 6 | 1 | the same, plus an assert message under `strict = "abort"` | exit 3 (`bare-assert line 8`); passed after I added the message |

**6. Bugs and rough edges (not scored)**
- **purba rules sheet is wrong:** `rules/TESTS.md:25` says "A name bound to a literal also works". My probe got `[computed-expected] line 7 computes expected`.
- **purba does not capture output:** loguru's default stderr line appeared in the minimal run.
- **pytest crash:** `reason=1` with `-rxX` gives an INTERNALERROR, yet the count still reads "1 xfailed".
- **oxitest output:** `-vv` and `--verbose=full` print no per-test lines.
- **oxitest collection:** an unknown marker stops collection of the whole suite.
- **oxitest has no skipif:** its skip is `mark.skip(when=…)`, and the error never tells you that.
- **Not checked:** M's claim that a raising teardown is "only a notice". I also could not read the source of purba or oxitest (outside my folder), so criterion 5 rests on the public API (purba 3 public names, oxitest 52, pytest 91) and on the workarounds I confirmed.
