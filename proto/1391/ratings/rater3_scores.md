# Rater 3

The report of rater 3, as it returned it. `PORT_R` is oxitest, and `PORT_T` is purba ([`KEY.txt`](KEY.txt)).

All work is under `<eval>/blind/rater3/_review/`.

**Summary.** I ran every version, made every edit and ran every probe myself. All three suites match at baseline: 21 passed and 1 skipped, exit 0. PORT_T (the purba version) ranks first. It is the only version that catches both bad reasons at run time with a line that names the fault, and its rules make a newcomer learn the least API. It costs a long, repetitive file, and the type checkers report many errors on it. The ORIGINAL ranks second: it is the easiest to change, but its intent is hidden in conftest and it accepts an empty reason without a word. PORT_R (the oxitest version) is the most faithful port and the clearest when a test fails. But it ran and passed the test whose reason was `None`, and both type checkers missed it. An empty reason makes it abort the whole suite.

**1. Scores** (5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_R (oxitest) | PORT_T (purba) |
|---|---|---|---|
| 1 Readability | 4 | 3 | 3 |
| 2 Clarity | 3 | 4 | 4 |
| 3 Ease of use | 5 | 4 | 3 |
| 4 Complexity for the tester | 3 | 2 | 4 |
| 5 Complexity of the implementation | 2 | 1 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | n/a (reference) | 5 | 4 |
| 8 Reason that is not a str | 4 | 1 | 5 |
| 9 Empty reason | 2 | 3 | 5 |

**2. Per version**

ORIGINAL_pytest
- Strongest: it is short (111 non-blank lines in total). A new case is one tuple line, and a new test is 4 lines; both passed on the first run. pytest's failure diff was clear (`assert 'g!\n' == 'g?\n'`).
- Weakest: the intent is hidden. `writer` and the autouse reset come from conftest. A case id such as `test_format[e-<lambda>-e]` says little. No assert has a message. ty reports 9 diagnostics and pyright 9 errors, all in conftest.py; this is noise that hides new errors.

PORT_R (oxitest)
- Strongest: the cases are typed and named, for example `function_constant=FormatCase(...)`. ty caught my wrong-typed case at `test_add_option_format.py:65:28` ("Expected `str`, found `Literal[7]`"). Each assert message states the intent. A failure shows `bang_suffix - test_format` and the message. ty and pyright both report 0 errors.
- Weakest: the file has to work around the framework. Lines 15-23 hold a `TYPE_CHECKING` else-branch, because oxitest calls `get_type_hints()` at collection. Line 137 holds two checker-ignore comments. `__fixtures__.py:26` uses `Iterator` because neither checker accepts `Yields`. The `-vv` output shows only dots, with no test names and no skip reasons.
- Other cost: strict mode is set to abort, so one bare assert stopped all 24 tests with exit 3.

PORT_T (purba)
- Strongest: the framework's own errors tell you the fix. Three examples:
  - `[computed-expected] line 284 computes want, and an expected value is a literal`
  - `[assert-before-expectation] line 273: an assert ran in the act; one test checks one state; check this state in a test of its own`
  - `the parameter writer has no default, and purba cannot see which fixture builds it`
- Weakest: there is no fixture and no parametrize, so the file has 258 non-blank lines. `reset_logger()` is called 20 times, its definition is copied into 3 files, and each raises test is a 7-line try/except. A new case is a new 6-line function.
- The untyped `make_writer` copies give 24 ty diagnostics and 39 pyright errors. That noise would hide a real new error.

**3. Criteria 8 and 9**

Criterion 8 (reason is `REASONS.get("windows")`, which is `None`):
- ORIGINAL, 4: `ERROR at setup of test_file_deleted_before_write_without_delay / Error evaluating 'skipif': you need to specify reason=STRING when using booleans as conditions.` The test did not run, exit 1. ty (9:38) and pyright (9:45) also flag `str | None`. The line was enough to fix it (`REASONS["win"]`), but it gives no file:line and does not say the value was `None`.
- PORT_R, 1: it printed `21 passed · 1 skipped`, exit 0. The test ran and passed, ty and pyright passed, and no line named a fault. With the condition forced true, the test was skipped and the JSON report gave its reason as `"message": "None"`. There was nothing to fix from.
- PORT_T, 5: `tests/test_filesink_watch.py project error: TypeError: the reason of skip_if is a NoneType, not a str`, plus `blocked`, exit 4. The test did not run, and both checkers flag `skip_if` at 30:33. The line was enough; it names the file but not the line.

Criterion 9 (reason is `os.environ.get("SKIP_REASON", "")` with `SKIP_REASON` unset):
- ORIGINAL, 2: `SKIPPED [1] tests/test_template_strings.py:12: Skipped`, exit 0. The test was skipped. No fault was named; only the placeholder "Skipped" gives a hint.
- PORT_R, 3: `test_template_string  missing-mark-reason   skip` / `strict violations found — aborting (exit 3)`. None of the 22 tests ran. The line was enough to find the fix, but it says "missing" for a reason that is present and empty.
- PORT_T, 5: `tests/test_template_strings.py project error: ValueError: the reason of skip_if is empty`, exit 4. Only that file was blocked and the other 21 tests ran. The line was enough.

**4. Overall ranking**

Weights: readability 1, clarity 1.5, ease of use 1.5, tester complexity 1, implementation complexity 0.5, minimum test 0.5, fidelity 1.5 (ports only), criterion 8 1, criterion 9 1. Each score is a weighted mean over the criteria that apply to the version.

1. PORT_T: 37.5 / 9.5 = **3.95**
2. ORIGINAL_pytest: 28.5 / 8 = **3.56** (fidelity excluded)
3. PORT_R: 31 / 9.5 = **3.26**

PORT_R would beat the ORIGINAL if criteria 8 and 9 were dropped. The silent `None` reason decides it.

**5. Minimum working test** (files are `minO/`, `minR/`, `minT/`, and `minR2/` for the R variant without annotations; all pass)

The body is the same in every version:

```python
from loguru import logger


def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert "".join(out) == "a\n"
```

| Version | Non-blank lines | Imports | Names the tester must know | Extra demand |
|---|---|---|---|---|
| ORIGINAL | 5 | 1 | `logger`, the `test_` prefix | none |
| PORT_R | 5 | 1 | `logger`, the `test_` prefix | each assert needs a message under strict mode, or the run stops with `bare-assert` and exit 3; annotations are not required |
| PORT_T | 5 | 1 | `logger`, the `test_` prefix | the expectation must be last and compare against a literal (met here) |

**7. Fidelity detail**

- PORT_R checks the same things as the original.
  - All 20 items keep the same inputs and expected values.
  - A probe test (`fidR/`) shows the autouse reset runs: it passes with `__fixtures__.py`, and fails without it.
  - `clear` was dropped from the writer, which was unused.
  - Assert messages were added; they change no behavior.
- PORT_T has the same 20 cases and the same values, with these differences:
  - In `test_add_option_format.py` it resets the logger only before each test. The original also resets after each test, even when the test fails.
  - `pytest.raises` became try/except plus `isinstance`. That is equivalent.
  - The `^...$` match became exact equality. This is slightly stricter, because `$` would also accept a trailing `\n`.
  - The search for `.* most likely a mistake` became `" most likely a mistake" in str(error)`. That is equivalent.

**6. Bugs and rough edges (not scored)**

- Both NOTES.md files are stale.
  - PORT_R's notes report "1 passed · 1 skipped", describe a file-local `_Writer` (the format file uses `Writer`), and `__fixtures__.py` points to a "see NOTES.md" about `Yields` that is not there.
  - PORT_T's notes report "2 cases" and say the helper is copied into 2 files; it is in 3.
- oxitest: `--color=never --json` with no PATH printed `unexpected argument '--color'`, which blames the wrong flag; `--json` needs a PATH.
- oxitest: one bad parametrize in one file gave `collected 0 items`, so no test in the whole suite ran.
- oxitest: a strict-violation line can hold only a rule id with no line number, for example `dict-parametrize`.
- purba: a project error names the file, not the line.

I did not read the source of oxitest, purba or pytest, because it is outside my folder. Both complexity-of-implementation scores are therefore judged from each API, its error output, and the workarounds in the ports, not from the code. I did not run the template-string test on Python 3.14, so on every version its body is unexercised.
