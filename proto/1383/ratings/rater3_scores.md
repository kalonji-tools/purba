# Rater 3

The rater's final answer, word for word. Its letters: PORT_K = decorator, PORT_M = comment, PORT_W = oxitest ([`KEY.txt`](KEY.txt)).

Rater 3 report. All four versions ran from copies under `_review/`.

The two purba ports did best. K marks a known failure with a decorator, `@purba.known_failure("…")`. M marks it with a comment, `# purba: known_failure[…]`. They differ only in that mark. They win on the known-failure tasks because their run lines say what to do next, for example `failed: a known failure passed, so remove its mark` and `a test takes one switch`. They lose on readability and ease: the file grows to 245 lines of copied set-up, and the runner refuses some forms that its own rules say are allowed. W (oxitest) has the cleanest code and the best fidelity. Its runner output fails on every known-failure task: piped output shows no test name and no reason, and its hint for a misspelled mark leads to a wrong fix. K's mark is the only one that a type checker checks well. M's comment cannot be seen by a type checker.

**1. Table** (5 = best; for both complexity rows, 5 = simplest; criterion 12 is not in the sum)

| criterion | ORIGINAL | K (decorator) | M (comment) | W (oxitest) |
|---|---|---|---|---|
| 1 Readability | 4 | 3 | 3 | 3 |
| 2 Clarity | 3 | 4 | 4 | 4 |
| 3 Ease of use | 5 | 3 | 3 | 4 |
| 4 Tester complexity | 3 | 3 | 3 | 2 |
| 5 Implementation complexity | 2 | 3 | 3 | 2 |
| 6 Minimum test | 5 | 5 | 5 | 4 |
| 7 Fidelity | n/a | 4 | 4 | 5 |
| 8 Mark a known failure | 4 | 4 | 5 | 3 |
| 9 Bug fixed | 4 | 5 | 5 | 2 |
| 10 Misspelled mark | 4 | 4 | 5 | 2 |
| 11 Known failure + skip | 3 | 5 | 5 | 2 |
| Sum (1–6, 8–11) | 37 | 39 | 41 | 28 |
| 12 Type checker (apart) | 4 | 5 | 2 | 1 |

**2. Per version**

- **ORIGINAL (pytest).**
  - Strongest: adding a case is one tuple line, and a new test was 4 lines with no friction.
  - Weakest: the xfail has no reason, so a run shows only `XFAIL`. Case ids such as `test_format[e-<lambda>-e]` say little.
  - It needs the most framework knowledge: a conftest fixture that is injected, autouse, parametrize, `strict=True`.
- **K (purba, decorator mark).**
  - Strongest: every run line is self-explaining (`failed: a known failure passed, so remove its mark`).
  - Both type checkers flag `known_fialure` and `known_failure(1)`.
  - Weakest: 245 lines, 20 near-identical functions, each starting `reset_logger(); writer = make_writer()`.
  - TESTS.md:25 says "A name bound to a literal also works". The runner refused it: `[computed-expected] line 4 computes expected`. This verifies M's NOTES.
  - If you forget `import purba`, all 20 tests in the file are blocked (`NameError`, exit 4).
- **M (purba, comment mark).** Same strengths and weaknesses as K, plus these:
  - The mark needs no import.
  - The misspelling message lists the valid forms. Even `# pubra:` gives `did you mean # purba: known_failure[...]`.
  - Weakest: the mark is invisible to ty and pyright. `known_failure[1]` passes as the reason text "1".
- **W (oxitest).**
  - Strongest: the most faithful port, with real `datetime` equality and a reset before and after each test.
  - It is the only version that both checkers pass clean: 0 diagnostics, against 12 ty / 26 pyright for K and M.
  - Cases have names and checked types; ty caught my `expect=` typo.
  - Weakest: piped output (OUTPUT.txt) is only `....x`, with no names or reasons. Names appear only under a terminal (`script`).
  - The strict mode stops the whole suite for one assert without a message.
  - The unknown-marker hint is a trap.

**3. Criteria 8–12, one line each**

- **8 Mark a known failure**
  - ORIGINAL 4: one line, `@pytest.mark.xfail(reason="progressive format drops a character", strict=True)`. Run: `XFAIL … - progressive format drops a character`, `19 passed, 2 xfailed`, exit 0. You must remember `strict=True` yourself.
  - K 4: two lines (the mark and `import purba`). The first try without the import gave `NameError` and blocked 20 tests. Fixed run: `known failure: progressive format drops a character`, `19 passed, 2 known failures`, exit 0.
  - M 5: one comment line, no import. Same output, exit 0.
  - W 3: one line, `@oxi.mark.xfail(reason=…)` (strict by default). Piped output showed only `x` and `19 passed · 2 xfailed`, with no name or reason. Exit 0.
- **9 Bug fixed** (the parser returns 2014-04-25T20:00)
  - ORIGINAL 4: `FAILED`, `[XPASS(strict)]`, exit 1. The output does not say to remove the mark. After I removed it: 21 passed, exit 0.
  - K 5 / M 5: `failed: a known failure passed, so remove its mark`, exit 1. That line was enough. After removal: `21 cases: 21 passed`, exit 0.
  - W 2: `X`, `1 xpassed · 20 passed`, exit 1. There is no test name, no "failed" and no hint. `--lf` then re-ran all 21 items. After removal: 21 passed.
- **10 Misspelled mark**
  - ORIGINAL 4: the test ran and FAILED. `PytestUnknownMarkWarning: Unknown pytest.mark.xfial - is this a typo?`, exit 1. That was enough to fix it.
  - K 4: `[foreign-decorator] the decorator purba.known_fialure is not purba's`. The other 20 tests ran; exit 4. The line does not give the right name, but both checkers flag it.
  - M 5: `reads as no tag, no known failure and no suppression; … a known failure # purba: known_failure[<reason>]`, exit 4. That was enough.
  - W 2: `collected 0 items` (no test ran) and `unknown marker 'xfial'`. The hint says "register it in pyproject.toml". When I followed the hint, the test became a plain failure (exit 1).
- **11 Known failure + skip**
  - ORIGINAL 3: `SKIPPED … runs only on Windows`, exit 0. The pair is not judged, so there is nothing to fix.
  - K 5 / M 5: `project error: the test carries skip_if and known_failure, and a test takes one switch`. The test did not run; exit 4. That line was enough: I removed the skip and the run exited 0.
  - W 2: first I wrote `mark.skipif`, which gave `unknown marker` and ran 0 items. When I registered it as the hint says, the skip became a silent no-op. The real form, `mark.skip(when=…)`, gave `s` and `20 passed · 1 skipped`, exit 0, and the pair was not judged.
- **12 Type checker** (as marked, every version is clean in both checkers)
  - ORIGINAL 4: with `reason=1`, ty says ``Expected `str`, found `Literal[1]` ``, and pyright gives an error.
  - K 5: with `reason=1`, both checkers flag it against `known_failure(reason: str, /)`. Both also catch the misspelled mark.
  - M 2: both checkers see nothing. The runner shows `known failure: 1`.
  - W 1: `reason=1` passes both checkers and the runner (the run prints `XFAIL … 1`). The misspelled mark is not caught either.

**4. Ranking.** Equal weight on criteria 1–6 and 8–11 (10 criteria, the same for all four). Fidelity is added only to the ports, and criterion 12 is a tiebreaker only.

1. **M**, 41 (+4 fidelity = 45)
2. **K**, 39 (43)
3. **ORIGINAL**, 37
4. **W**, 28 (33)

Criterion 12 narrows M's lead over K but does not flip it.

**5. Minimum working test** (`_review/min_*/tests/test_min.py`; all pass)

| version | non-blank lines | imports | names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 (loguru) | `logger`, the conftest fixture `writer` |
| K | 6 | 1 | `logger` only (`written.append` as the sink) |
| M | 6 | 1 | `logger` only (`written.append` as the sink) |
| W | 6 | 1 | `logger`, the rule that every assert needs a message |

W's first attempt failed with `bare-assert line 8`, exit 3.

**6. Rough edges (not scored)**

- The purba rules and the runner disagree on a name bound to a literal (TESTS.md:25 against `[computed-expected]`).
- purba does not capture output. loguru's default stderr line (`… | DEBUG | test_min:test_min:7 - a`) printed into the run.
- In K and M, the reset now runs only before each test, not after as in the original. Both whole folders also carry 12 ty / 26 pyright diagnostics from the helpers they inherited, so new errors hide in that noise.
- oxitest prints test names and reasons only on a terminal; the verbosity flags change nothing when piped.
- oxitest's "register the marker" hint makes a misspelled built-in mark a silent no-op.
- oxitest's `--lf` re-ran everything after an XPASS.
- W had two real workarounds; I reproduced the first:
  - Removing the runtime stand-in for `FormatFunction` gives `NameError` at collection.
  - Its fixture is annotated `Iterator[None]` instead of `oxi.Yields[None]`, which, per its NOTES, neither checker accepts.
- `pytest -v` cuts the xfail reason to `(prog...)`.

I did not check W's claim that an exception in teardown is only a printed notice. I also did not read either framework's source, which is not in the folder, so criterion 5 is judged from each API and from the workarounds.
