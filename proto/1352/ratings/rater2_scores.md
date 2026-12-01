# Rater 2

The final report of rater 2, word for word. PORT_R is oxitest, PORT_T is purba; wording K is `PURBA_WORDS=1`, wording M is `PURBA_WORDS=2` ([`KEY.txt`](KEY.txt)).

The original pytest version still ranks first. It is the easiest of the three to write, change and read, and its failure output is the clearest. PORT_T (purba, one function per case) comes second. It is long and repetitive, but its runner names each fault with a line and a fix, and it is the only version that reports a registered tag that no test carries. PORT_R (oxitest, typed dataclass cases) is the most faithful port and the best typed. It also asks the most of a tester, and its `mark(smoke)` run hid a broken file and exited 0. Both purba wordings scored the same. Wording M's tag-prefix line is a little more direct.

**1. Scores** (5 = best; for criteria 4 and 5, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_R | PORT_T, wording K | PORT_T, wording M |
|---|---|---|---|---|
| 1 Readability | 4 | 3 | 3 | 3 |
| 2 Clarity | 4 | 4 | 3 | 3 |
| 3 Ease of use | 5 | 4 | 3 | 3 |
| 4 Complexity for the tester | 3 | 2 | 3 | 3 |
| 5 Complexity of the implementation | 2 | 1 | 3 | 3 |
| 6 Minimum working test | 5 | 4 | 4 | 4 |
| 7 Fidelity | reference | 5 | 4 | 4 |
| 8 Misspelled tag prefix | 4 | 2 | 3 | 3 |
| 9 Registered tag no test carries | 2 | 1 | 5 | 5 |

**2. Per version**

**ORIGINAL_pytest**
- **Strongest, writing:** the new case was one line, `("g", "{message}!", "g!\n"),`. The new test (unknown level raises ValueError) was 3 lines. Both passed on the first run (23 passed).
- **Errors are helpful:** a wrong fixture name prints `fixture 'writr' not found` and lists the available fixtures.
- **Failure output is the clearest:** `assert not True / where True = could_be_day(28)`, and `DID NOT RAISE TypeError`.
- **Weakest, type checking:** `writer` comes from conftest.py by name and has no type, so a typo inside a case tuple goes unseen. Both checkers flag only conftest.py: ty 9 diagnostics, pyright 11 errors.

**PORT_R**
- **Strongest, fidelity and types:** it keeps all 8 tests and all 20 items. My two injected faults gave `2 failed · 19 passed`, the same result as pytest. ty printed "All checks passed!". A field typo `expectd=` was caught by ty (`unknown-argument`) and again at collection.
- **Intent is explicit:** named cases such as `no_fields=FormatCase(...)`, and messages such as "1999 is not a leap year".
- **Weakest, tester load:** a TYPE_CHECKING/else stand-in (test_add_option_format.py:15-23), a two-checker ignore comment (line 137), and strict rules. An assert without a message gives `bare-assert line 10` and exit 3.
- **Failure display:** an `oxi.raises` failure frames `oxitest/_bridge/_raises.py:40`, not the test line. A failed `not x` shows only `value: False`.

**PORT_T**
- **Strongest, runner messages:** each refusal names a rule and a line, for example `[computed-expected] line 10 computes message + "\n", and an expected value is a literal`.
- **Readability:** each function is easy to follow, but the file is 256 lines. The 5 markup tests (lines 159-216) differ in one string. The names `test_format_a` to `test_format_f` carry no intent.
- **Weakest, ease of use:** the new case is a 6-line function. pyright adds `Cannot access attribute "read" for class "FunctionType"` on it. An exception check needs a 6-line try/except with a sentinel.
- **Fidelity losses:**
  - The reset after each test is gone; each test resets only at the start.
  - The dateutil test became 4 tests, so `tag(smoke)` picks 4 cases instead of 1.
  - `is True` is stricter than the original truthiness checks.

**3. Criteria 8 and 9, one line each**

C8, misspelled tag prefix:
- **ORIGINAL 4:** both runs print `NameError: name 'pytset' is not defined` at test_internals.py:6 and exit 2. The test did not run, and neither did the other 20. The line was enough to fix it.
- **PORT_R 2:** the full run printed `NameError: name 'oix' is not defined`, exit 3. But `-E 'mark(smoke)'` printed `collected 0 items … no tests ran`, exit 0, and named no fault.
- **PORT_T K 3:** the full run printed `line 7 starts # pubra:, and a tag reads # purba: tag[<word>]`, exit 4. Only that test was blocked; 23 ran. The line was enough. The smoke run printed `3 cases: 3 passed`, exit 0, and the test was silently not picked.
- **PORT_T M 3:** the full-run line was `line 7 starts # pubra:; did you mean # purba: tag[smoke]?`, which gives the exact fix. The smoke run was the same silent exit 0.

C9, registered tag no test carries:
- **ORIGINAL 2:** nothing printed. Full run 21 passed, exit 0; file run 20 passed, exit 0. (A later `-m smoke` run would exit 5.)
- **PORT_R 1:** the same silence (21 passed and 20 passed, both exit 0). After that, `-E 'mark(smoke)'` prints "no tests ran" with exit 0.
- **PORT_T K 5:** the full run printed `pyproject.toml project error: smoke under [tool.purba.tags] is a tag that no test carries`, then `24 cases: 24 passed; 1 project error`, exit 4. The file run gave 20 passed, exit 0, as TAGS.md:19 says it should. Deleting the line fixed it (24 passed, exit 0). The line was enough.
- **PORT_T M 5:** `pyproject.toml project error: no test carries the tag "smoke" of [tool.purba.tags]`, with the same exits. The same fix worked.

**4. Ranking and weights**

Weights: Readability 10%, Clarity 15%, Ease of use 15%, Tester complexity 10%, Implementation complexity 5%, Minimum test 5%, Fidelity 15%, C8 12.5%, C9 12.5%. The original has no fidelity score, so its total is spread over the other 85%.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | ORIGINAL_pytest | 3.71 |
| 2 | PORT_T (K and M equal) | 3.45 |
| 3 | PORT_R | 3.08 |

**5. Minimum working test**

All three versions need the same 6 non-blank lines and 1 import (`from loguru import logger`). The names a tester must know are `logger.add`, `logger.debug`, the `test_` prefix and `assert`. The differences are around it:
- **PORT_R:** the project's strict mode needs an assert message (`, "writes a"`). With no `[tool.oxitest]` table, oxitest collects 0 items, even for a named file, and exits 0.
- **PORT_T:** it needs a `[tool.purba]` table. Without one: `purba: invocation error: no pyproject.toml holds [tool.purba]; add one with it to .`, exit 3. With the port's own pyproject copied in, the unused `smoke` tag turned a passing run into exit 4.

**6. Bugs and rough edges (not scored)**

oxitest:
- `-E 'mark(…)'` skips a file that fails to import, and then reports "no tests ran", exit 0.
- `mark()` matches substrings: `mark(smok)` and `mark(moke)` both select the smoke test. An unknown `mark(zzz)` exits 0.
- A `@pytest.mark.parametrize` is silently ignored, which ends in "missing 1 required positional argument: 'message'".
- An exception in fixture teardown is only a notice, and the run exits 0. I confirmed the NOTES claim.
- In both pytest and oxitest, one file's collection error stops the whole suite.
- `-vv` printed only dots.

PORT_R NOTES: it says "ty and pyright are clean", but pyright reports 2 errors in tests/test_internals.py (CHECKERS.txt:7-16).

purba:
- QUERY.md says a query that names nothing exits 3. `tag(smoke)` with no carrier exits 4.
- A failed regex check prints `expected  is not None (NoneType)`.
- A failed assert shows no line number.
- `--help` is read as a query: "--help names no test", exit 3.
- It writes a `.purba/` folder into the project.

Everything I wrote is in /tmp/claude-1000/-home-snregales-Projects-kalonji-tools/04d2e2a2-9944-4f84-85b2-30a9ef949fb5/scratchpad/eval/blind/rater2/_review/: the edited copies are in the `ease_*`, `min_*`, `c8_*`, `c9_*` and `fail_*` folders, the probe files are in `probes/`, and `run.sh` is the run script.

I did not read either runner's source, because it is not in my folder, so criterion 5 is judged from each runner's API, help output and the port's workarounds. The time spent on each criterion 3 edit is my estimate.
