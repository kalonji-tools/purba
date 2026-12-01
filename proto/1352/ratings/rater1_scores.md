# Rater 1

The final report of rater 1, word for word. PORT_R is purba, PORT_T is oxitest; wording K is `PURBA_WORDS=2`, wording M is `PURBA_WORDS=1` ([`KEY.txt`](KEY.txt)).

All three versions pass as delivered: pytest 21 items, PORT_T on oxitest 21 items, PORT_R on purba 24 cases. They differ most in how each runner treats a broken or unused tag, and that decides the ranking. pytest is the easiest to write in and never fails silently, but it says nothing about a stale registered mark. PORT_T stays closest to the original and has the clearest intent, but its tag filter exits 0 and stays silent in both tag probes. PORT_R gives the best fault lines. To get there it repeats a lot of code, splits tests, and silently drops a test with a misspelled tag from a `tag(smoke)` run. purba's two wordings tie on every score. Wording K suggests the corrected line ("did you mean…"); wording M shows the tag's template form.

**1. Scores** (5 = best; for criteria 4 and 5, 5 = simplest)

| # | Criterion | ORIGINAL_pytest | PORT_T (oxitest) | PORT_R (purba) K / M |
|---|---|---|---|---|
| 1 | Readability | 4 | 3 | 3 |
| 2 | Clarity | 3 | 4 | 4 |
| 3 | Ease of use | 5 | 4 | 3 |
| 4 | Complexity for the tester | 3 | 2 | 3 |
| 5 | Complexity of the implementation | 2 | 2 | 4 |
| 6 | Minimum working test | 5 | 4 | 4 |
| 7 | Fidelity | (reference) | 5 | 4 |
| 8 | Misspelled tag prefix | 4 | 2 | K 3 / M 3 |
| 9 | Registered tag that no test carries | 2 | 1 | K 5 / M 5 |

**2. Per version**

- **ORIGINAL_pytest**
  - Strongest: the most compact form, 89 non-blank test lines, against 168 in PORT_T and 232 in PORT_R. Case g was one tuple line, and my new 7-line test passed on the first run.
  - Weak: the `writer` fixture reaches the test by parameter name from conftest, so nothing in the test file shows where it comes from. Generated ids such as `test_invalid_format[format2]` and `test_format[e-<lambda>-e]` do not say what the case tests.
  - Weakest: an unused registered mark goes unreported, and both runs exit 0.
  - Type checkers: ty reports 9 diagnostics and pyright 13 (11 errors, 2 warnings) before any change. Neither checks parametrize tuples; a 2-value case was caught only at collection ("the number of names (3) must be equal to the number of values (2)", exit 2).
- **PORT_T (oxitest)**
  - Strongest: it keeps all 8 functions and all 20 items, adds named cases (`close_before_open=MarkupCase(...)`), and adds an intent message on every assert ("1999 is not a leap year"). ty is clean, and ty caught my misspelled case field `expectd` before any run.
  - Weakest: `-E 'mark(smoke)'` printed "no tests ran" and exited 0 both when the tagged file had a NameError and when no test carried the mark.
  - Its own machinery forces boilerplate: the TYPE_CHECKING stand-in at test_add_option_format.py:15-23 is needed, because removing it gives a 10-frame traceback ending in `NameError: name 'FormatFunction' is not defined`, exit 3. The ignore comments at __fixtures__.py:22 run to 164 characters. Strict mode aborted the whole run, with 0 tests run, on my two bare asserts.
- **PORT_R (purba)**
  - Strongest: precise fault lines. They named the misspelled tag line with the fix, flagged the unused tag in pyproject.toml, and printed "the try at line 141 expects Exception, and the statement did not raise it". Failures read "expected 'g!' / reading 'g!\n'".
  - Weakest: repetition. `reset_logger()` appears 20 times and a try/except block 9 times, so 87 lines became 256. Case g needed a whole new 6-line function.
  - My two-state test was refused with `[assert-before-expectation] … check this state in a test of its own`. Each new test that uses `make_writer()` adds a pyright error (32 errors, up from 30).

**3. Criteria 8 and 9, one line each**

Criterion 8 (misspelled prefix; fix tried from the printed line alone):
- ORIGINAL_pytest, 4: both runs were loud with exit 2 and the test did not run ("NameError: name 'pytset' is not defined", tests/test_internals.py:6). The line was enough, though it names no correct spelling, and the error interrupted all 20 other tests.
- PORT_T, 2: the whole run reported the NameError and exited 3, with 0 of 21 tests collected. The `-E 'mark(smoke)'` run printed "no tests ran", exited 0, and showed no error line.
- PORT_R K (did-you-mean wording), 3: the whole run printed "project error: line 7 starts # purab:; did you mean # purba: tag[smoke]?", exited 4, and ran the other 23 tests. That line was a ready fix. But `tag(smoke)` printed "3 cases: 3 passed" and exited 0, dropping the test silently.
- PORT_R M (template wording), 3: the whole run printed "line 7 starts # purab:, and a tag reads # purba: tag[<word>]", which was enough to fix it, and exited 4. The `tag(smoke)` run had the same silent drop, 3 cases and exit 0.

Criterion 9 (tag registered, no test carries it):
- ORIGINAL_pytest, 2: both runs were silent with exit 0. Extra probe: `-m smoke` gave "21 deselected", exit 5.
- PORT_T, 1: both runs were silent with exit 0. Extra probe: `-E 'mark(smoke)'` gave "no tests ran", exit 0.
- PORT_R K, 5: the whole run printed `pyproject.toml project error: no test carries the tag "smoke" of [tool.purba.tags]`, still ran all 24 cases, and exited 4. The file-only run exited 0, as TAGS.md:19 says it should. I deleted the key from the line alone, and the rerun gave 24 passed, exit 0.
- PORT_R M, 5: the same behaviour, with "smoke under [tool.purba.tags] is a tag that no test carries". The line was enough.

**4. Overall ranking**

Weights: readability 10, clarity 15, ease of use 15, complexity for the tester 10, complexity of the implementation 5, minimum test 5, fidelity 15, criterion 8 15, criterion 9 10. Fidelity has no score for the original, so all three are compared on the other 85 points.

1. ORIGINAL_pytest, 3.59
2. PORT_R, 3.53 for both wordings (3.60 with fidelity)
3. PORT_T, 2.82 (3.15 with fidelity)

Between the two ports, PORT_R ranks above PORT_T. Without criteria 8 and 9 the order would be the original 3.50, PORT_R 3.42, PORT_T 3.33. The tag-fault handling decides the ranking.

**5. Minimum working test** (each passed; files under `_review/c6_*/tests/test_min.py`)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL_pytest | 5 | 1 (`loguru.logger`) | the `test_` prefix, the `writer` fixture and its `.read()` |
| PORT_T | 6 | 1 | `test_`; strict mode needs an assert message (a bare assert aborted the run, exit 3); `Writer` is not shared across files, so I used a list sink |
| PORT_R | 6 | 1 | `test_`; the expectation rules (last, one comparison, a literal on one side) |

In PORT_R, loguru's default stderr line still reached the terminal, because purba captured none of it. Silencing it needs a 7th line, `logger.remove()`.

**6. Bugs and rough edges (not scored)**

- oxitest:
  - `-E 'mark(smokey)'`, a mark nobody declared, exits 0.
  - A failed `oxi.raises` is located at `oxitest/_bridge/_raises.py:40`. Under `--tb=line` it prints as `:40` after the test path.
  - `-vv` prints only dots, never test names.
  - `assert not f()` failing shows "value: False".
- purba:
  - QUERY.md:29 says a term that names nothing exits 3, but `tag(smoke)` with no carriers exits 4 (the porter's claim, confirmed).
  - A regex failure prints "expected  is not None (NoneType)", with a double space and without the searched string.
  - It writes `.purba/` into the project.
- PORT_T's NOTES.md:3 says "ty and pyright are clean", but pyright reports 2 errors in test_internals.py; the claim holds only for the loguru file.
- Fidelity checks: in both ports, a missing exception, a wrong regex and a wrong exception type each failed a test.
- PORT_R differences from the original:
  - It drops the after-test logger reset.
  - It uses `is True` 6 times, which is stricter than the original's truthiness checks.
  - `tag(smoke)` selects 4 tests, not 1.
  - When one dateutil state fails, the other 3 still run.

I did not check PORT_T's claim that an exception in fixture teardown is only a printed notice. Neither runner's source is in my folder, so criterion 5 is judged from each API, its `--help` output, and the workarounds the ports needed. All scratch work is under `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/04d2e2a2-9944-4f84-85b2-30a9ef949fb5/scratchpad/eval/blind/rater1/_review/`.
