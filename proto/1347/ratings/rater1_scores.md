# Rater 1

The rater's report, word for word. [`KEY.txt`](KEY.txt): K = oxitest, M = purba with a tag on the decorator, W = purba with a tag in a comment.

The original pytest files are still the easiest to read, change and tag. All three ports keep every check. K (oxitest) is the most faithful port, and its named, typed cases state intent best. But it adds the most for a tester to learn, and it handles tags worst at run time: one bad mark stops the whole run, and an empty or misspelled query exits 0. M and W (both on purba, which has no fixtures or parametrize) turn each case into its own flat test. purba reports a bad tag better than the others: it blocks only that test and names the fix. M and W differ only in the tag form. M's decorator tag is the only tag a type checker reads, but a missing `import purba` or a misspelled `tag` blocks the whole file. W's comment tag gives the clearest errors at run time, but type checkers never see it, and a misspelled `purba` prefix drops the tag without any message.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**
```
Criterion              ORIG  K(oxitest)  M(purba decorator)  W(purba comment)
1 Readability            4      3            3                   4
2 Clarity                4      5            3                   4
3 Ease of use            5      4            3                   3
4 Complexity, tester     3      2            3                   3
5 Complexity, impl       2      1            3                   3
6 Minimum test           5      4            4                   4
7 Fidelity              ref     5            4                   4
8 Add a tag              5      4            3                   4
9 Two tags               5      3            4                   4
10 Misspelled word       3      3            5                   5
11 Misspelled form       3      3            4                   5
12 Type checker          3      3            4                   1
```

**2. Per version**
- **ORIG**
  - Strongest: it is compact. The loguru file is 67 non-blank lines. A new case was 1 line, and my new test passed on the first run.
  - Weakest: tag safety. `@pytest.mark.smkoe` ran with only a `PytestUnknownMarkWarning`, exit 0, and `-m smoke` then printed "21 deselected".
  - The checkers see nothing through the untyped `writer`. conftest alone gives 9 ty and 11 pyright diagnostics.
- **K**
  - Strongest: clarity and fidelity. Cases are named and typed (`message_field=FormatCase(...)`). A failure prints "format 'Message: {message}' should render 'a' as 'Message: b\n'". ty and pyright both caught my `mesage=` typo at line 65.
  - Weakest: tester load. Strict rules (pyproject.toml:3-5). A `TYPE_CHECKING`/`else` stand-in (test_add_option_format.py:15-23), because oxitest calls `get_type_hints()` at collection. Two suppression comments on one line (:137).
  - Passing tests are never named, even with `--verbose=full`.
- **M**
  - Strongest: errors per test. "[tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?" blocks only that test. A failure prints "the try at line 124 expects TypeError, and the statement did not raise it".
  - Weakest: 189 non-blank lines of near-copies: 20 reset/make_writer preambles and 9 try/except blocks. Names run `test_format_a`..`_f`. Five lines over 99 characters, all `re.search(...) is not None`.
  - A missing `import purba` blocked 19 other tests through a NameError.
- **W**
  - Strongest: the clearest tag errors. `tga` printed the correct form ("a tag reads # purba: tag[<word>]") and blocked one test. Names say what each test does. It checks `str(error) == "…"` instead of a regex.
  - Weakest: checkers never see the tag: with `tag[1]`, ty printed "All checks passed!". `# pubra: tag[smoke]` and `# Purba: tag[smoke]` drop the tag without a message: 24 passed, and `tag(smoke)` picked 3 of 4. A blank line under a tag comment blocks the whole file.

**3. Criteria 8–12, one line per version**

8, add `slow`:
- ORIG 5: decorator plus a markers entry (the entry is optional). `-m slow` showed "test_progressive_format PASSED, 1 passed, 20 deselected".
- K 4: decorator plus a markers entry (required). Before I registered it, the hint printed the exact TOML. The run then printed only "." and "1 passed", with no test name.
- M 3: three lines, because `import purba` is also required. Before registering, the query said `did you mean "smoke"?` for a new tag, with no word on how to register it.
- W 4: a comment plus a table entry, no import. The run named the test.

9, two tags:
- ORIG 5: two stacked decorators. "smoke and not slow" printed "21 deselected", exit 5.
- K 3: `mark(smoke) & !mark(slow)` printed "no tests ran", exit 0. That is the same output as the misspelled query `mark(smkoe)`.
- M 4: 4 lines, because the original test is now 4 tests. The run named all 4. `& !tag(slow)` printed "0 cases", exit 2.
- W 4: the same as M, with stacked comments.

10, `smkoe`:
- ORIG 3: the test ran, with an "is this a typo?" warning and exit 0. The printed lines were enough to fix it.
- K 3: "collected 0 items", exit 3. The hint says `markers = ["smkoe: <description>"]`, which points to the wrong fix. The location alone was enough.
- M 5: only that test was blocked; 23 passed. The "did you mean smoke" line was enough.
- W 5: the same as M.

11, misspelled form:
- ORIG 3: `mrak` gave an AttributeError and stopped the whole run, exit 2. The line was enough.
- K 3: the same, exit 3, with the traceback passing through oxitest's loader.
- M 4: "[foreign-decorator] … purba.tga is not purba's" plus an AttributeError. The 4 tests in that file were blocked. The lines were enough.
- W 5: only that test was blocked, and the error printed the correct form.

12, type checkers:
- ORIG 3: both checkers were silent on the tag. `@pytest.mark.1` is a syntax error. They catch `mrak` but never a misspelled word.
- K 3: identical to ORIG.
- M 4: `@purba.tag(1)` gave ty "Argument to function `tag` is incorrect" (`word: str`) and pyright `"Literal[1]" … "str"`.
- W 1: both checkers were silent in both runs. Only the runner caught it ("holds no tag "1"").

**4. Ranking**

Weights: Readability 10, Clarity 10, Ease of use 15, Complexity for the tester 10, Complexity of the implementation 5, Minimum test 5, Fidelity 15 (the original gets 5 as the reference), and criteria 8–12 at 6 each (30 in all).
1. ORIG: 81.8
2. W: 72.8
3. K: 71.2
4. M: 70.0

The three ports are within 3 points of each other. Moving 5 points of weight from the tag criteria to clarity would put K ahead of W.

**5. Minimum working tests**
- ORIG: 5 non-blank lines and 1 import. Names to know: `logger`, the conftest fixture `writer` (injected by its parameter name), and the `test_` prefix.
- K: 6 lines and 1 import, with a list as the sink. Names: `logger` and `test_`. The first try was refused ("bare-assert line 8", exit 3) and needed an assert message.
- M and W: 6 lines and 1 import. Each passed on the first try, but loguru's default handler printed "… | DEBUG | test_min:test_min:7 - a" into the run. A quiet version needs `logger.remove()`, which makes 7 lines.

**6. Bugs and rough edges (not scored)**
- **oxitest:**
  - A query with an unknown mark exits 0 with "no tests ran".
  - A failed raises check points first at its own `_raises.py:40`.
  - A raising teardown prints 21 notices and still exits 0 with "21 passed". This confirms the K notes.
- **purba:**
  - The file-wide block lines say "did not load" even when the cause is a tag rule ("line 4 tags above no test").
  - W's error mentions `# purba: suppress[<check>]`, which no rules sheet documents.
  - `@.purba/failed.q` after a run where everything passed exits 3 with "cannot read". This confirms the M notes.
  - `--help` gives "names no test; the nearest is tests".
  - An empty selection exits 2. pytest exits 5 and oxitest exits 0.
- **Ports M and W:** the `writer` helper is a function with attributes, which adds one pyright error per test (30 at the start, 32 after I added 2 tests). That is the porter's choice, not the runner's.

Everything I wrote is under `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/37fe391f-8ebe-4ac2-986a-46430b143f33/scratchpad/eval/blind/rater1/_review/`: `c3_*` (ease of use), `min_*` (minimum tests), `t8_*`–`t12_*` (tags), `fail_*` (failure output), and `probe*` and `ck/` (extra probes).

I did not read the oxitest or purba source, because it is outside the folder, so both complexity-of-implementation scores come from the rules sheets, the CLI help and tracebacks. I did not check K's claim that `oxi.raises(match=)` uses `re.search`. The ease-of-use results are counts of edits and runs, not stopwatch times.
