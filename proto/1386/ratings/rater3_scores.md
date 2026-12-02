# Rater 3

KEY: PORT_R = oxitest, PORT_T = purba. The report below is the rater's final answer, word for word; `<eval>` replaces the eval folder.

Rater 3 report. All work is under `<eval>/blind/rater3/_review/`: copies `*_c3`, `*_c8`, `*_c9`, `*_c10`, `min_*` and the probes.

The pytest original is still the easiest form to write and change. Its weak point is a skip condition that is not a bool. PORT_R (oxitest) is the most faithful port and the only version with zero type-checker diagnostics. Its costs are a heavy concept load and strict mode, which refuses the whole run for one assert that has no message. PORT_T (purba) is plain, flat Python with clear refusal lines. But it refuses two natural forms: a reason held in a name, and a second skip. It also triples the code size and leaves the type checkers full of noise. PORT_R and PORT_T tie on my weighted score, and I break the tie on fidelity.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| criterion | ORIGINAL_pytest | PORT_R (oxitest) | PORT_T (purba) |
|---|---|---|---|
| 1 Readability | 4 | 3 | 3 |
| 2 Clarity | 3 | 4 | 4 |
| 3 Ease of use | 4 | 3 | 3 |
| 4 Complexity for tester | 3 | 2 | 4 |
| 5 Complexity of implementation | 2 | 2 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | — | 5 | 4 |
| 8 Reason from a name | 5 | 4 | 2 |
| 9 Skip twice | 5 | 4 | 3 |
| 10 Condition that is no bool | 2 | 3 | 4 |

**2. Per version**

ORIGINAL_pytest
- Strongest: it is compact (150 lines including conftest), and the failure output gives a real diff: `assert 'g!\n' == 'g?\n'  - g?  + g!` at `tests/test_add_option_format.py:21`.
- Weakest: hidden behaviour. `writer` and the autouse `reset_logger` are invisible from the test file. A string condition is run as code: with `CI=true` the run printed `Error evaluating 'skipif' condition / true / NameError: name 'true' is not defined` and exited 1.
- The type checkers cannot see the fixture: ty reports 9 diagnostics and pyright 9 errors + 2 warnings, all in conftest.

PORT_R (oxitest)
- Strongest: intent and types. Cases have names (`message_field=FormatCase(...)`, line 50), and every assert has a message (line 70). ty and pyright are clean (verified: "All checks passed!", 0 errors). ty caught my field typo `FormatCase(mesage=...)` with two precise errors at 65:12 and 65:23.
- Weakest: concepts and refusal of the whole suite. My new test without an assert message gave `bare-assert line 194 … strict violations found — aborting (exit 3)` and nothing ran. A tuple case instead of a dataclass gave `collected 0 items` and a traceback through `oxitest/_bridge/parametrize.py`.
- Extra cost: the `TYPE_CHECKING` shim at lines 15-23 (`FormatFunction = Callable[..., str]`) exists only because oxitest calls `get_type_hints()` at collection.
- `-vv` never prints a skip reason; I saw the reason only via `--json PATH`.

PORT_T (purba)
- Strongest: plain Python and clear rule lines. `[assert-before-expectation] line 269: an assert ran in the act; …` blocked only that one test, and the rest of the suite ran. Failure output: `expected 'g?\n' / reading 'g!\n'`.
- Weakest: size and repetition. It is 333 lines; `reset_logger()` + `make_writer()` repeat 20×, and an 8-line `error = None; try…` replaces each `pytest.raises`. Adding one case means a new 7-line function.
- The untyped `make_writer` gives ty 24 diagnostics and pyright 39 errors.
- It refuses `REASON` as a reason, and it refuses two skips on one test.

**3. Criteria 8, 9 and 10, one line each**

Criterion 8 (reason from a name):
- ORIGINAL 5: `reason=REASON` worked and the test ran (PASSED). With the condition forced true, it printed `SKIPPED [1] tests/test_filesink_watch.py:10: Windows can't delete file in use`.
- PORT_R 4: `reason=REASON` worked and the test ran. With the condition forced true, the reason appeared only in `--json` (`"message": "Windows can't delete file in use"`), never on screen.
- PORT_T 2: `project error: the reason of skip_if is no string literal with text, such as "needs a POSIX pipe"`, exit 4, and the passing test did not run. The line was enough to fix it, but only by putting the literal back, so the reason cannot come from `REASON`. ty and pyright were both silent.

Criterion 9 (skip twice):
- ORIGINAL 5: two stacked `skipif` marks work and the test ran. With the second condition forced true it printed `…:9: needs Python 3.8`.
- PORT_R 4: two stacked `oxi.mark.skip` marks work and the test ran. With the second forced true, `--json` showed "needs Python 3.8", but nothing showed on screen.
- PORT_T 3: `project error: skip_if stands twice on the test; join the conditions with or, under one reason`, exit 4, and the test did not run. The line was enough: one edit made it pass. But the joined reason ("…, or needs Python 3.8") no longer says which condition fired.

Criterion 10 (`os.environ.get("CI")`):
- ORIGINAL 2: without CI, the test ran and raised `NameError: Template`. That error is expected on Python 3.12 once the version guard is gone. With `CI=true` it printed `NameError: name 'true' is not defined`, exit 1. The line is not enough: it does not say that a string condition is run as code. `bool(...)` fixed it. ty and pyright did flag `str | None` beforehand.
- PORT_R 3: it accepts any truthy value silently. Without CI: `1 error · 21 passed`, exit 1, from the same NameError. With `CI=true`: `21 passed · 1 skipped`, exit 0. No line names a fault, and the checkers are silent, so `CI=false` would also skip.
- PORT_T 4: `tests/test_template_strings.py project error: TypeError: the condition of skip_if is a NoneType, not a bool`, and the test was blocked (with `CI=true` the same line said `str`), exit 4 both times. ty and pyright both flagged `str | None` against `bool`. The line was enough: after `bool(...)` it gave `raised: NameError` (exit 4) without CI and `skipped: not on CI` (exit 0) with `CI=true`.

**4. Ranking and weighting**

Weights: Readability 10, Clarity 15, Ease of use 15, Complexity for tester 10, Complexity of implementation 5, Minimum test 5, Fidelity 15, criteria 8 / 9 / 10 = 8 / 8 / 9. The original has no fidelity score, so its average uses the other 85.

| rank | version | weighted average |
|---|---|---|
| 1 | ORIGINAL_pytest | 3.62 |
| 2 | PORT_R (oxitest) | 3.51 |
| 3 | PORT_T (purba) | 3.51 |

PORT_R is placed above PORT_T on the higher-weighted fidelity row, where it scores 5 against 4. It also has zero type-checker diagnostics, against 24 for PORT_T.

Fidelity detail behind those scores:
- PORT_R checks the same values. I proved its autouse reset runs: with `autouse=False` my probe failed with "found 14" handlers. It drops the unused `Writer.clear`, and the case ids change.
- PORT_T resets only before each test in `test_add_option_format.py`, not after. It replaces `match=r"^…$"` with `==` and `.* most likely` with `in`; both are equivalent here. `tmp_path` becomes `tempfile.TemporaryDirectory()`.

Ease of use (criterion 3) detail:
- ORIGINAL: one 1-line tuple for the case, then a 4-line test; both passed on the first run.
- PORT_R: one 1-line named case; my new test needed a second run because strict mode refused the bare assert.
- PORT_T: two new 6-7 line functions; both passed on the first run.

**5. Minimum working test**

The same body works in all three: `from loguru import logger`, then `out = []`, `logger.add(out.append, format="{message}")`, `logger.debug("a")`, `assert out == ["a\n"]`. All pass; ty is clean on all three.

| version | non-blank lines | imports | names the tester must know |
|---|---|---|---|
| ORIGINAL | 6 | 1 | the `test_` prefix |
| PORT_R | 6 | 1 | the `test_` prefix, plus strict mode's required assert message (the first try aborted with `bare-assert line 8`) |
| PORT_T | 6 | 1 | the `test_` prefix, plus the rule that an expectation is one comparison with a literal side (a list literal is accepted) |

**6. Bugs and rough edges (not scored)**
- **Stale port notes:** both NOTES.md files claim a run of "1 passed, 1 skipped", but OUTPUT.txt and my runs show 22 items. PORT_R's notes also cite a `run-output.txt` that does not exist.
- **oxitest collection error:** one bad file collects 0 items and runs nothing, and the traceback shows oxitest's internals.
- **Log output not captured:** neither port captures loguru's stderr; the minimum test printed the log line in both. oxitest also shows a mangled module name (`_oxitest_collect_988fe8523ba3:test_min:7`).
- **purba output gaps:** a failed assert prints no file:line, and the skip_if project errors carry no line number. A raised test exits 4, not 1.
- **pyright in PORT_T:** every `writer.read()` is flagged (`reportFunctionMemberAccess`), so a real new error would be hard to see.

I did not read either runner's source, so criterion 5 is judged from each API and from what each port had to work around. I did not check Windows behaviour or Python 3.14.
