I ran every version. I edited only copies under `/tmp/claude-1431/eval/blind/rater1/_review/`. The pytest original is the easiest to work with. The oxitest port (PORT_R) has the clearest intent and keeps the most of what the original tests. It costs the most ceremony, and its strict mode stops the whole run over one assert that has no message. The purba port (PORT_T) is plain and easy to scan. Its most important flaw: when an expected exception is not raised, which is a real regression, it reports a "project error [second-path]" with exit 4, not a failure with exit 1. On criterion 8 it refuses both tests that compare to a name. Each wording's line was enough to fix the test, and wording M is clearer than wording K.

## 1. Scores (5 = best; for both complexity rows, 5 = simplest)

| Criterion | pytest original | oxitest port (R) | purba port (T) |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 5 | 3 |
| 3 Ease of use | 5 | 3 | 3 |
| 4 Complexity for the tester | 3 | 2 | 3 |
| 5 Complexity of the implementation | 2 | 1 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | ref | 5 | 4 |
| 8 Expected value that is a name | 5 | 5 | K: 2 · M: 3 |

## 2. Per version

**pytest original**
- Strongest: ease of use. The new case was 1 line, the new test was 6 lines, and both passed on the first run (23 passed). Its errors were helpful. A misspelled fixture printed `fixture 'writr' not found` and the list of available fixtures. A case with the wrong number of values printed the name count against the value count.
- Weakest: `writer` and `reset_logger` reach each test by parameter name from `conftest.py`. Nothing in the test file shows where they come from.
- Case ids are opaque, for example `test_format[e-<lambda>-e]`. ty reports 9 diagnostics in `conftest.py:12-28`, and the checkers catch nothing in the tests.

**oxitest port (R)**
- Strongest: clarity. Cases have names (`function_constant=FormatCase(...)`, around `test_add_option_format.py:61`). Each assert has a message that states its intent, for example "a format function that omits {exception} must not get the traceback appended". A failure printed the location (`:71`), the case values, the left and right values with a caret, and the message.
- Weakest: ceremony and abort behaviour. The loguru file is 142 non-blank lines against 67 in the original. It needs a `TYPE_CHECKING`/`else` stand-in for `FormatFunction` (lines 15-24), because oxitest calls `get_type_hints()` at collection. My new test without a message aborted the whole run with exit 3 and 0 tests run: `test_level_filter  bare-assert  line 195`.
- ty caught a misspelled case field (`unknown-argument`). A case field that does not match a parameter name showed up only at run time, as `TypeError ... unexpected keyword argument 'fmt'`, at `oxitest/_bridge/_runners.py:201` (oxitest's own file).
- I confirmed the notes' "looser" claim. I added an autouse fixture that raises in teardown, and the run printed "21 passed · 21 warnings" with exit 0.

**purba port (T)**
- Strongest: each format case reads as literal in, literal out, for example `assert format_output("b", "Nope") == "Nope\n"` (line 37). A failure prints `expected 'Nope!\n'` and `reading 'Nope\n'`, then a rerun command.
- Weakest: a missing raise is reported as a project error, not a failure. I changed one input to `add_error("<red>ok</red>")`. The output was `project error: [second-path] line 123 reaches line 105 of add_error, which did not run…` and the exit code was 4. A real regression reads like a mistake in how the test is built.
- A failure line has no `file:line`. Every test must call `reset_logger()` by hand. The untyped `make_writer` makes pyright report a new false error in each new test that calls `writer.read()` (my test: line 189).

## 3. Criterion 8, one line each

I added both tests to each copy and ran the whole suite.

- **pytest original — 5:** both tests passed (23 passed, exit 0). With a wrong value, the failure resolved the name: `assert 'a\n' == 'b\n'`.
- **oxitest port — 5:** both passed (23 passed, exit 0) once each assert had a message. A failure showed `- left: 'a\n' + right: 'b\n'` beside `== EXPECTED`.
- **purba, wording K (`PURBA_WORDS=2`) — 2:** `[computed-expected] line 195 hides its expected value in expected, and an expected value is a literal`. The run printed 21 passed, 2 blocked, and exit 4.
  - The line was enough: I put the literal `"a\n"` in place of the name, and both tests passed.
  - "Hides its expected value in expected" nearly repeats itself, because the lower-case name is not quoted. "Hides" is a metaphor, and `EXPECTED` is a constant, not a computed value.
- **purba, wording M (`PURBA_WORDS=1`) — 3:** `[computed-expected] line 186 compares to the name EXPECTED, and an expected value is a literal`. The counts and exit code were the same as K.
  - The line was enough. It says exactly what was found (a name) and what the rule wants (a literal).
  - It scores below pytest and oxitest because it refuses a correct, common way to write a test. The fix also leaves `expected = "".join(...)` as a dead binding, and purba does not flag it.

## 4. Overall ranking

Weights: Clarity 20, Fidelity 20 (the original gets 5 as the reference), Readability 15, Ease of use 15, Tester complexity 10, Criterion 8 10, Minimum test 5, Implementation complexity 5.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | pytest original | 4.30 |
| 2 | oxitest port | 3.85 |
| 3 | purba port, wording M | 3.45 |
| 3 | purba port, wording K | 3.35 |

Between the two ports, oxitest is first. It keeps every check and adds intent, and its costs are ceremony. purba is simpler to read, but it misreports a regression and refuses a valid expected value.

## 5. Minimum working test

Saved in `_review/min_O`, `_review/min_R` and `_review/min_T`. All three pass.

```python
from loguru import logger


def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert out == ["a\n"]
```

| | pytest | oxitest | purba |
|---|---|---|---|
| Non-blank lines | 6 | 6 | 6 |
| Imports | 1 (`loguru.logger`) | 1 | 1 |
| Names to know | `test_` prefix, `assert` | `test_` prefix, `assert`, plus a message, which strict mode requires | `test` prefix, `assert`, and the expected value must be a literal |
| Config needed | none | the port's strict `pyproject.toml` | a `pyproject.toml` that holds `[tool.purba]` |

The oxitest test is the one above with `, "the sink got a and a newline"` added to the assert. With the port's own `pyproject.toml`, purba failed the run: `no test carries the tag "smoke"`, exit 4.

## 6. Fidelity, criterion 7

**oxitest port:**
- Same: all 20 loguru items with the same checks. I confirmed that `oxi.raises(match=)` searches like `re.search`.
- More: assert messages and typed cases.
- Less: an exception in fixture teardown is only a warning.
- Different: `writer` became a `Writer` class without `clear()`, which no test used, and the parameter `format` became `fmt`.

**purba port:**
- Same: all 20 checks, as 20 separate tests.
- More: `match=r"^…$"` became `==`, and the last YMD check became `is True`.
- Less: the reset after each test is gone.
- Different: a missing raise gives a project error with exit 4, not a failure with exit 1.

## 7. Bugs and rough edges (not scored)

- PORT_R's NOTES say "ty and pyright are clean". pyright reports 2 errors in `test_internals.py:12,32`, and the port's own CHECKERS.txt shows them.
- PORT_T's NOTES quote a rule ("A name bound to a literal also works") that is not in the `rules/TESTS.md` in the folder. They also quote a message, "computes MARKUP_ERROR", that matches neither wording K nor M. The notes appear to be written against an older rules sheet.
- `oxitest -vv` prints only dots, never the test names.
- One oxitest strict violation aborts the whole suite, and a single-case parametrize aborts it too.
- purba does not capture output: loguru's stderr line appeared in the run.
- purba fails the run on a registered tag that no test carries, so a project config cannot be copied as is.

Not done: I did not read the oxitest or purba source, because it lies outside my folder, so I scored implementation complexity from the API and the workarounds. The pyright counts after my edits are from one run per copy.
