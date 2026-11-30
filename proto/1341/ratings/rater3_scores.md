All three versions pass as delivered: pytest 21 passed, PORT_R (purba) 24 cases passed, PORT_T (oxitest) 21 passed. They split most sharply on the tag checks (criteria 8–11). PORT_R was the only version to name every tag fault I made. It ran the rest of the suite and printed a line I could fix from directly every time. PORT_T lost the tag with no message in three of the cases I tried: `from oxitest import mark`, `getattr(oxi.mark, SMOKE)`, and the misspelled query `mark(smkoe)`. Each run ended "no tests ran" with exit 0. PORT_T reads best test by test (named cases, assert messages, clean type checks) and is the most faithful port. PORT_R costs the tester the most writing: 244 lines, with `reset_logger()` 21 times and `error = None` + try/except 9 times. Overall: original first, PORT_R second, PORT_T third.

**1. Scores** (1–5, 5 = best; for 4 and 5, 5 = simplest)

| # | Criterion | ORIGINAL_pytest | PORT_R (purba, one function per case) | PORT_T (oxitest, typed case tables) |
|---|---|---|---|---|
| 1 | Readability | 4 | 3 | 3 |
| 2 | Clarity | 4 | 4 | 5 |
| 3 | Ease of use | 5 | 3 | 4 |
| 4 | Complexity for the tester | 3 | 3 | 2 |
| 5 | Complexity of the implementation | 2 | 3 | 1 |
| 6 | Minimum working test | 5 | 5 | 4 |
| 7 | Fidelity | — (reference) | 4 | 5 |
| 8 | Tag whose import is gone | 3 | 5 | 2 |
| 9 | Tag from a name | 5 | 3 | 1 |
| 10 | Same tag twice | 4 | 4 | 4 |
| 11 | Misspelled tag query | 2 | K: 5 · M: 4 | 1 |

**2. Per version**

- **ORIGINAL_pytest**
  - Strongest: the most compact. `test_add_option_format.py` is 87 lines, and adding the "g" case took 1 line with no error.
  - Strongest: the most forgiving with tags. `@getattr(pytest.mark, SMOKE)` worked, and `-m smoke` picked the test.
  - Weakest: `writer` and the autouse reset come from `conftest.py` and are invisible in the test file. ty reports 9 and pyright 11 existing errors in that conftest.
  - Weakest: `-m smkoe` gave only "21 deselected / 0 selected" (exit 5), with no hint at the typo.
- **PORT_R**
  - Strongest: precise errors. A test that should raise but did not printed "the try at line 165 expects ValueError, and the statement did not raise it". A tag fault blocks only the tests that carry it; the other 20 still ran.
  - Weakest: 244 lines of near-copies. The test names `test_format_a`…`_f` carry no meaning.
  - Weakest: ty and pyright both report `purba.tag` as missing ("Module `purba` has no member `tag`", 4 times).
  - Weakest: `writer.read` on the helper adds one pyright error per new test (34 → 36).
- **PORT_T**
  - Strongest: named cases (`level_twice`, `function_constant`) and assert messages ("1999 is not a leap year"). ty is clean and pyright shows only the 2 `_ymd` errors the original also has.
  - Weakest: tags fail silently (criteria 8b, 9, 11).
  - Weakest: one collection error, or one bare assert under `strict = "abort"`, stops all 21 items ("collected 0 items", exit 3).
  - Weakest: the port needed a `TYPE_CHECKING`/`else` workaround, because oxitest calls `get_type_hints()` on case classes. Removing it gives `NameError: name 'FormatFunction' is not defined`.

**3. Criteria 8–11, one line each**

- **Criterion 8**
  - ORIGINAL 3: `NameError: name 'pytest' is not defined` (and `'mark'` for `from pytest import mark`). Collection was interrupted, 0 of 21 ran, exit 2. The line was enough, but the `mark` form does not say which module.
  - PORT_R 5: `[foreign-decorator] the decorator purba.tag is not purba's; the file does not import purba` (and "…does not import it from purba" for `from purba import tag`). 20 passed and 4 were blocked, exit 4. The line was enough in both forms.
  - PORT_T 2:
    - Plain import removed: `NameError: name 'oxi' is not defined`, "collected 0 items", exit 3. The fix needs the alias `oxi`, which the error does not give.
    - `from oxitest import mark` form: after the fix all 21 pass, but `-E 'mark(smoke)'` finds 0 items and exits 0, and `oxitest query tests` shows `"mark":""`.
- **Criterion 9**
  - ORIGINAL 5: `@getattr(pytest.mark, SMOKE)` worked: "1 passed, 20 deselected", then 21 passed.
  - PORT_R 3: the smoke-only run printed only "0 cases" (exit 2, no reason). The full run printed `purba cannot read the tag SMOKE; a tag is one string, such as @purba.tag("slow")` (4 blocked, exit 4). The line was enough to fix it, but the test did not run in either run.
  - PORT_T 1: `@getattr(oxi.mark, SMOKE)` gives "no tests ran" with exit 0 on the smoke run. The full run reports 21 passed with the tag silently gone, and no line names the fault.
- **Criterion 10**
  - ORIGINAL 4: silent; the test ran and `-m smoke` still picked it.
  - PORT_R 4: `the tag "smoke" stands twice on the test`; the 4 tests were blocked (exit 4). The line was enough, but it costs a run for a harmless repeat.
  - PORT_T 4: silent; the test ran and the mark query still picked it.
- **Criterion 11**
  - ORIGINAL 2: "collected 21 items / 21 deselected / 0 selected", exit 5. Not enough to fix.
  - PORT_R, wording K (`PURBA_WORDS=2`), 5: `[tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?`, exit 3, 0 ran. Enough to fix.
  - PORT_R, wording M (`PURBA_WORDS=1`), 4: `tag(smkoe) names no tag of [tool.purba.tags]; the nearest is smoke`, exit 3, 0 ran. Enough to fix. It echoes the typed term, but "nearest" is a fact rather than a proposed fix, and the word is not quoted.
  - PORT_T 1: "collected 0 items … no tests ran", exit 0. Not enough to fix.

**4. Ranking**

Weights: readability 10, clarity 10, ease of use 15, tester complexity 10, implementation complexity 5, minimum test 5, fidelity 15, criteria 8–11 at 7.5 each. The original's fidelity is N/A, so its score is renormalised over 85. PORT_R's criterion 11 uses the mean of K and M (4.5).

1. ORIGINAL_pytest: 3.82
2. PORT_R: 3.69
3. PORT_T: 3.20

Between the ports, PORT_R wins on tag diagnostics. PORT_T wins on readability per test, fidelity and type checks, but silently dropping tags is the most costly fault I found.

**5. Minimum working test**

The test, saved as `_review/min_<version>/tests/test_min.py` (PORT_T's version adds `, "writes a"` to the assert):
```python
from loguru import logger

def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert out == ["a\n"]
```

| Version | Non-blank lines | Imports | Runner imports | Names to know | First run |
|---|---|---|---|---|---|
| ORIGINAL_pytest | 6 | 1 | 0 | `test_` prefix | Passed |
| PORT_R | 6 | 1 | 0 | `test` prefix; `[tool.purba]` in pyproject; asserts last, with a literal on one side | Passed |
| PORT_T | 6 | 1 | 0 | `test_` prefix; an assert message is required by `strict = "abort"` | Aborted (`bare-assert line 8`, exit 3); passed after adding a message |

**Fidelity detail (criterion 7)**

- **PORT_R checks less:** the reset after each test is gone, so the last test leaves a handler on the global logger.
- **PORT_R checks more:** `assert x` became `assert x is True` (needs a real bool).
- **PORT_R checks differently:**
  - The dateutil test is split into 4 tests that repeat the earlier `append` calls. All 11 checks are kept.
  - `pytest.raises` became try/except. I confirmed it still fails when nothing is raised.
- **PORT_T:** same tests, cases and checks, plus messages. `oxi.raises(match=)` uses search semantics like pytest (probed with a mid-string pattern).
- **PORT_T, looser:** an exception in the reset's teardown is only a printed notice (the port's own claim; I did not probe it).

**6. Bugs and rough edges (not scored)**

- **oxitest:**
  - The mark is lost for `from oxitest import mark` and for `getattr(oxi.mark, …)`, while `import oxitest` / `oxitest.mark.smoke` works.
  - `-E 'mark(<unknown>)'` exits 0.
  - A failed `oxi.raises` points first at `oxitest/_bridge/_raises.py:40`, not the test.
  - `-vv` prints only dots, no test names.
- **purba:**
  - No type information for `tag`.
  - A tag-only run whose tagged tests are refused says only "0 cases".
  - The wording "the decorator purba.tag is not purba's" contradicts itself.
- **Output capture:** neither purba nor oxitest captured stderr; loguru's default handler line showed in the minimum-test run. pytest captured it.
- **The brief's count:** `test_add_option_format.py` has 8 test functions, not 9 (`grep -c '^def test'`).

I did not read either runner's source; neither is in the folder, so criterion 5 is judged from the API and the workarounds. I did not probe PORT_T's teardown claim or PORT_R's failed.q-deletion claim. Criterion 10's scores depend on whether a harmless repeated tag should block a test; I scored that as a tie. All my edited copies are under `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/107b1a96-82c2-4dec-8585-6448384186db/scratchpad/eval/blind/rater3/_review/`.
