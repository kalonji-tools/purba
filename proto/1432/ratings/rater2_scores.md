All three versions ran green as shipped: 21 items each, exit 0. The original pytest file is the easiest to write and to read. PORT_R (oxitest) keeps the original tests most faithfully and has the clearest failure screen. But its strict mode refuses any assert without a message, and its fixture and case-class rules cost the most to learn. PORT_T (purba) reads as plain functions. But it refuses any expected value that is a name: both of my criterion-8 tests were blocked with exit 4, and the only fix the line points to is to inline the literal, which drops the name.

## 1. Scores (5 = best; for criteria 4 and 5, 5 = simplest)

| Criterion | ORIGINAL (pytest) | PORT_R (oxitest) | PORT_T (purba) |
|---|---|---|---|
| 1 Readability | 5 | 3 | 4 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 5 | 4 | 3 |
| 4 Complexity for the tester | 4 | 2 | 3 |
| 5 Complexity of the implementation | 2 | 2 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | (reference) | 5 | 4 |
| 8 Expected value is a name | 5 | 4 | wording K: 3 · wording M: 2 |

## 2. Per version

**ORIGINAL (pytest)**
- Strongest: it is compact. The loguru file has 67 non-blank lines, and `test_format` is a six-row table (lines 6-16).
- Adding case "g" was one tuple. My new test was 4 lines and passed first time (23 passed).
- Weakest: the parametrize ids are opaque (`test_invalid_format[format2]`), and `writer` is untyped. ty gives 9 diagnostics and pyright 11 errors on the conftest, so a type error in a case tuple is not caught.
- An arity mistake is caught at collection, with a clear message: `the number of names (3) ... must be equal to the number of values (2)`.

**PORT_R (oxitest)**
- Strongest: each case is named and typed, which makes failures the clearest of the three. A wrong "g" case printed `bang - test_format`, a `left`/`right` diff with a caret, and the assert's own message.
- ty is clean, and it caught 3 errors in a misspelled case: `mesage=`, a missing `message`, and `expected=1`.
- Weakest: there are more parts to learn and read. Lines 15-23 are a TYPE_CHECKING shim, there is one frozen dataclass per parametrized test, and the file has 142 non-blank lines.
- Strict mode aborts the whole run with a terse `bare-assert line 194` and exit 3 when one assert has no message.

**PORT_T (purba)**
- Strongest: there are no decorators and no fixtures. A test is a plain function. The minimum test passed first time; `test_format_g` is 2 lines.
- Weakest: the test names lose meaning (`test_format_a`..`f`), and every test must call `reset_logger()` by hand.
- The writer is still the untyped function-attribute trick: pyright 16 errors, ty 9.
- The rules forbid natural forms: a name as the expected value, an assert in the act, and a truthy last assert.

## 3. Criterion 8, one line each

- **ORIGINAL: 5.** Both tests PASSED (23 passed, exit 0). With a wrong `EXPECTED`, pytest still printed both values: `assert 'a\n' == 'b\n'`.
- **PORT_R: 4.** Both forms are allowed. The run first aborted for an unrelated reason: `test_expected_module_name bare-assert line 195`, exit 3.
  - "bare-assert" was just enough to guess the fix (add a message). After that: 23 passed, exit 0.
- **PORT_T, wording K: 3.** The run printed `project error: [computed-expected] line 186 compares to the name EXPECTED, and an expected value is a literal` (and the same for line 195, `expected`). It ended `2 blocked`, exit 4.
  - The line was enough to fix: I inlined `"a\n"` and got 23 passed, exit 0. But the fix drops the name the test was meant to use.
  - The line does not mention the suppression escape. After the fix, the dead `expected = ...` and the unused `EXPECTED` drew no warning.
- **PORT_T, wording M: 2.** The run printed `[computed-expected] line 186 hides its expected value in EXPECTED, and an expected value is a literal`, exit 4.
  - The same fix worked from the line alone.
  - "hides" claims intent. It does not fit a module constant bound to a literal at the top of the file. K states only the fact.

## 4. Overall ranking

I weighted every criterion a version is scored on equally. ORIGINAL is scored on 7 criteria, since fidelity does not apply to it. The ports are scored on 8, and PORT_T's criterion 8 is the mean of K and M (2.5).

| Rank | Version | Mean |
|---|---|---|
| 1 | ORIGINAL | 30/7 = 4.29 |
| 2 | PORT_R | 29/8 = 3.63 |
| 3 | PORT_T | 28.5/8 = 3.56 |

PORT_R and PORT_T are nearly tied. Without fidelity, PORT_T leads (3.50 against 3.43). Fidelity and failure clarity are what put PORT_R ahead.

## 5. Minimum working test

The test body is the same in all three:

```python
from loguru import logger


def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert out == ["a\n"]
```

| Version | Non-blank lines | Imports | Names to know | First run |
|---|---|---|---|---|
| ORIGINAL | 6 | 1 | `test_` prefix, `logger` | 1 passed |
| PORT_R | 6 (with `, "the sink got the message"`) | 1 | the same, plus the rule that every assert carries a message | exit 3 (`bare-assert line 8`), then 1 passed |
| PORT_T | 6 | 1 | `test_` prefix, `logger`, and the rule "a literal on one side" | 1 passed (needs a `[tool.purba]` table) |

## 6. Ease of use and fidelity details

- **Adding case "g":**
  - ORIGINAL: 1 line.
  - PORT_R: 1 line (`bang=FormatCase(...)`).
  - PORT_T: a new 2-line function.
- **Adding a new test** (an extra field: `{extra[user]} {message}` gives `"bob hi\n"`):
  - ORIGINAL: worked first time.
  - PORT_R: needed an assert message after the strict abort.
  - PORT_T: needed `reset_logger()` and `make_writer()` by hand.
- **Rerun of failed tests** worked in both ports (`--lf`; `purba @.purba/failed.q`).
- **PORT_R fidelity:** every check is kept, and there are more of them (an assert message on each). It is looser in one place. I verified that a fixture teardown which raises gives `21 passed, 21 warnings`, exit 0, where pytest would report an error.
- **PORT_T fidelity:**
  - Every check is kept in equivalent form: `str(error) == ...` stands for the `^...$` match, and a substring test stands for `.* most likely`.
  - The reset after each test is dropped.
  - The last assert of `test_YMD_could_be_day` is stricter: `is True`.
  - The parametrized cases are split into 21 named tests.

## 7. Bugs and rough edges (not scored)

- **PORT_T's NOTES do not match the rules or the runner.** They quote a rule "A name bound to a literal also works" and a wording "computes MARKUP_ERROR". Neither text is in `rules/TESTS.md` (line 25 says a name is refused), and neither wording K nor M prints it.
- **purba fails a run on a registered tag that no test carries.** I copied PORT_T's pyproject (it registers `smoke`) into the folder for the minimum test. The test passed, but the run gave exit 4: `pyproject.toml project error: no test carries the tag "smoke"`.
- **oxitest's strict report is terse.** It gives only the rule code (`bare-assert`) and an absolute path, with no words on what to do.
- **oxitest aborts at collection over stub-only types.** The port says `get_type_hints()` fails on names that exist only in loguru's stubs, which forced the shim at lines 15-23. I took this from the port's code comment and did not re-probe it.
- **purba writes a `.purba/` folder** (`.gitignore`, `failed.q`) into the project. No rule says so.
- **I scored criterion 5 from each runner's API and run output only.** No runner code is inside the folder. What I measured: pytest has 97 options, `oxitest run` has 28, and purba has none but 187 lines of rules.

Scratch work is under `/tmp/claude-1431/eval/blind/rater2/_review/`:
- the minimum tests: `min/`
- the criterion-8 copies: `c8/O`, `c8/R`, `c8/TK`, `c8/TM`
- the failure probes: `fail/`
- the teardown probe: `probeR/`

I did not probe PORT_T's `[second-path]` or `swallowed-raise` checks, and I did not read either runner's source code.
