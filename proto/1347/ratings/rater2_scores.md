# Rater 2

The rater's report, word for word. [`KEY.txt`](KEY.txt): K = purba with a tag in a comment, M = oxitest, W = purba with a tag on the decorator.

**Rater 2: scores for the four versions (ORIGINAL_pytest, PORT_K, PORT_M, PORT_W)**

The original pytest version ranks first. It is the shortest, it was the easiest to change, and tagging is cheap. PORT_K (purba, `# purba: tag[...]` comments) ranks second. Its error messages were the best I saw, but type checkers cannot see its tags at all. PORT_W (purba, `@purba.tag("...")`) is K with a tag that checkers can see. The cost is a required `import purba`, and when that import is missing the runner is silent or blocks the whole file. PORT_M (oxitest) is the most faithful port and its tests state their intent most clearly. It loses points because the runner's own errors are weak and the tester has the most to learn. All runs, edits and probes are under `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/37fe391f-8ebe-4ac2-986a-46430b143f33/scratchpad/eval/blind/rater2/_review/`.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| | Read | Clar | Ease | CxTester | CxImpl | MinTest | Fidelity | 8 Tag | 9 Two tags | 10 Word typo | 11 Form typo | 12 Checkers |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 5 | 4 | 2 | 5 | — | 5 | 5 | 3 | 3 | 3 |
| K | 4 | 5 | 3 | 3 | 3 | 5 | 4 | 4 | 4 | 5 | 4 | 1 |
| M | 3 | 5 | 3 | 2 | 1 | 4 | 5 | 4 | 4 | 2 | 3 | 3 |
| W | 3 | 4 | 3 | 3 | 3 | 5 | 4 | 3 | 4 | 5 | 4 | 4 |

**2. Each version: strongest and weakest point**

- **ORIGINAL:**
  - Strongest: it is compact (87+30 lines, 8 test functions).
  - Adding case "g" took one tuple line and passed on the first run.
  - Weakest: `writer` and the autouse `reset_logger` are invisible from the test file; they come from `conftest.py`.
  - A misspelled mark still runs, with only `PytestUnknownMarkWarning: Unknown pytest.mark.smkoe - is this a typo?`. Then `-m smoke` drops that test without a word ("21 deselected", exit 5).
- **K:**
  - Strongest: the runner's messages say what is wrong and how to fix it. Examples: `the try at line 123 expects TypeError, and the statement did not raise it`, `holds no tag "smkoe"; did you mean "smoke"?`, and `line 4 is a purba comment that reads as no tag…; a tag reads # purba: tag[<word>]`.
  - Weakest: the tag is invisible to ty and pyright, which printed "All checks passed!" for `tag[1]` and for `tga[smoke]`.
  - `# pruba: tag[smoke]` is ignored without a message: 24 passed, and the tag is lost.
  - The file is 245 lines, with `reset_logger()` called 20 times.
- **M:**
  - Strongest: every assert has a message (17 of them, for example "1999 is not a leap year"). Each case is a typed `FormatCase`, and ty caught a misspelled field: `unknown-argument: Argument expect`.
  - The port keeps the same 21 items and the setup and teardown fixture.
  - Weakest: the runner's errors.
    - A bare assert prints only `bare-assert line 193` and aborts the whole run; `--tips` added nothing.
    - An unknown fixture gives a raw `TypeError: … missing 1 required positional argument: 'writer'` from `_bridge/_runners.py:160`.
    - The workaround at lines 15–23 is needed because a name that exists only in a stub fails collection. I confirmed this: `NameError: name 'FormatFunction' is not defined`.
- **W:**
  - Strongest: it is the only version where a checker checks the tag itself. Pyright said `Argument of type "Literal[1]" cannot be assigned to parameter "word" of type "str" in function "tag"`.
  - Weakest: without `import purba`, `purba 'tag(slow)'` printed only `0 cases` (exit 2). A full run blocked all 20 tests in the file.
  - Names like `test_format_a` say nothing about the case.
  - `re.search(...) is not None` fails with `expected is not None (NoneType) / reading None (NoneType)`, which does not say what was expected.

**3. Criteria 8 to 12: the deciding evidence**

8. **Put a tag on a test**
   - ORIGINAL 5: 2 lines (`@pytest.mark.slow` and `markers = ["smoke", "slow"]`). The test ran even before I registered the mark, with a warning. Output: "1 passed, 20 deselected".
   - K 4: 2 lines (the comment and the TOML entry). Before I registered it, the run stopped with `holds no tag "slow"; did you mean "smoke"?`. That hint is misleading for a new tag and does not say to register it.
   - M 4: 2 lines. The hint gives the exact TOML to add (`markers = ["slow: <description>"]`). But the whole run aborts first, and even `-vv` printed only "." with no test name.
   - W 3: 3 lines, because `import purba` is also needed. Without the import the run said nothing useful (see section 2).
9. **Two tags on one test**
   - ORIGINAL 5: 1 stacked decorator. "smoke and slow": 1 passed. "smoke and not slow": "21 deselected".
   - M 4: 1 line. The both-tags run printed "1 passed" with no names. The `& !` query printed "no tests ran" and **exit 0**.
   - K 4 and W 4: 4 lines each, because the original test became 4 tests. Both list all 4 by name. The `& !` query printed `0 cases` (exit 2).
10. **Misspelled tag word**
    - K 5 and W 5: only that test is blocked; the other 23 ran. The printed did-you-mean line was enough to fix it.
    - ORIGINAL 3: the test still ran, with only a warning.
    - M 2: the whole run aborted, 0 of 21 ran. The hint says to register the typo (`markers = ["smkoe: <description>"]`). Also, `-E 'mark(smoke)'` then printed "no tests ran" with exit 0.
11. **Misspelled tag form**
    - K 4: only that test was blocked, and the message shows the correct form. But a typo in the `purba` prefix is silent (see section 2).
    - W 4: an `AttributeError` blocked that file's 4 tests; 20 ran. Both checkers also flagged `tga`.
    - ORIGINAL 3 and M 3: a collection `AttributeError` stopped the whole run, with 0 tests run. The printed lines were enough to fix it.
12. **What a type checker sees**
    - W 4: a number as the tag word is flagged by both checkers.
    - ORIGINAL 3 and M 3: a number cannot stand there; it is a syntax error. Neither checker sees a misspelled word.
    - K 1: nothing reaches either checker.

**4. Overall ranking**

Weights: Readability 10%, Clarity 15%, Ease 15%, Complexity for the tester 10%, Complexity of the implementation 5%, Minimum test 5%, Fidelity 15%, and criteria 8–12 at 5% each. Without a fidelity score, the original's total is divided by 0.85.

1. ORIGINAL: 4.06
2. K: 3.80
3. W: 3.65
4. M: 3.50

**5. Minimum working test**

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 | `logger`, plus `writer` and `.read()` from `conftest.py` |
| K | 6 | 1 | `logger` only, with a list's `append` as the sink |
| W | 6 | 1 | `logger` only, with a list's `append` as the sink |
| M | 6 | 1 | `logger`, plus the rule that every assert needs a message under strict mode |

- In K and W, loguru's default stderr handler printed into the run output (`… | DEBUG | test_min:test_min:7 - a`). One more line, `logger.remove()`, stops it.
- In M, a test without an assert message aborts with exit 3.

**Fidelity detail (criterion 7)**

- **K and W check less:** the teardown reset is dropped. The original test_YMD_could_be_day became 4 tests, each repeating its setup; the same 11 checks remain.
- **K and W check more:** 6 checks use `is True` where the original checked truthiness. K turns the `^…$` regex into `==`, which is slightly stricter. W keeps `re.search`, so it keeps the same meaning.
- **K and W run more items:** 24, against the original's 21.
- **M:** the same checks and steps. I confirmed that `oxi.raises(match=…)` works like pytest's: it prints "Pattern '^color' not found" and "Expected TypeError to be raised". Changes: `format` is renamed `fmt`, 17 assert messages are added, and `Writer` has no `clear` (it was never used).

**6. Bugs and rough edges (not scored)**

- **purba:**
  - Output is not captured (the loguru stderr line above).
  - `tag(smoke)` with a misspelled tag ran 3 of 4 tests, exit 0, and printed no error.
  - A blank line after a tag comment blocks the whole file: `line 4 tags above no test`, 4 tests blocked.
  - The installed purba accepts both tag forms, so K and W differ only in their rules sheets.
- **oxitest:**
  - `mark(zzz)` in a query is accepted without a message.
  - A run where no test ran exits 0.
- **Notes files:**
  - K and W name result files that are not in their folders (`purba_tests.txt`, `run_tests.txt`).
  - M's notes say "ty and pyright are clean", but its own `CHECKERS.txt` shows 2 pyright errors in `test_internals.py`. The original has the same 2 errors.
- **Checker noise in K and W:** pyright reports 30 errors at baseline. Each new test that uses `make_writer` adds 1 more (`Cannot access attribute "read" for class "FunctionType"`), so a real error would be lost in the list.

I did not verify M's claim that a failing teardown only prints a notice, or K's claim about an empty tag meaning. I did not read either runner's source, because it is outside my folder, so the implementation-complexity scores come from the rules sheets and from what I saw when running.
