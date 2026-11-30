The original pytest file comes out on top overall. Between the two ports it is close: PORT_T beats PORT_R narrowly. PORT_R is the clearest and the most faithful. Its assert messages read like a spec and its typed cases catch typos. But it costs the most ceremony, and its tag checks are the weakest. PORT_T has the best tag registry by a wide margin. It has no way to expect an exception, though, so a real loguru regression in 6 of its 9 "raises" tests shows up as a project error, not as a failure. I ran every claim below. Scratch work is in `<eval>/blind/rater2/_review/`.

**1. Scores (5 = best; for both complexity rows 5 = simplest)**

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 5 | 3 |
| 3 Ease of use | 5 | 4 | 3 |
| 4 Complexity for the tester | 4 | 2 | 3 |
| 5 Complexity of the implementation | 2 | 1 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | ref | 5 | 4 |
| 8 Registering a tag | 5 | 4 | 4 |
| 9 Unregistered tag | 3 | 2 | K: 4 / M: 5 |
| 10 Tag with no meaning | 1 | 2 | 5 |

**2. Per version**

- **ORIGINAL**
  - Strongest: it is the shortest, at 111 non-blank lines against 193 for PORT_R and 171 for PORT_T. Adding the case was one tuple line. A tuple with the wrong shape gives a clear collection error (`number of names (3) ... must be equal to the number of values (2)`).
  - Weakest: tag rules. `slwo` is only a warning, the test still runs, and the exit code is 0. An empty meaning prints nothing at all. Fixtures are hidden in `conftest.py`, and the checkers report ty 9 / pyright 11 errors there.
- **PORT_R**
  - Strongest: intent is explicit. Each assert carries a message (for example `"a format function that omits {exception} must not get the traceback appended"`, test_add_option_format.py:103). ty is clean. A typo in a case field is caught by ty (`unknown-argument`) and again at collection.
  - Weakest: ceremony and blast radius:
    - The `TYPE_CHECKING`/`else` shim (lines 15-23) and the two-checker ignore comments (line 137, 132 characters wide) add noise.
    - One bare assert aborts the whole run (`bare-assert line 189`, exit 3, nothing runs).
- **PORT_T**
  - Strongest: the tag registry. A typo and an empty meaning are both caught with exact, actionable lines. A typo blocks only the one test. On a failure it prints `expected '…' / reading '…'`.
  - Weakest, the raises workaround: a "raises" test whose `logger.add` stops raising prints `project error: [second-path] line 193 reaches line 34 of add_error, which did not run` and exits 4. That looks like a test-authoring error, not a product bug.
  - Weakest, repetition: the five near-identical markup tests repeat a 110-character regex line.
  - Weakest, names: `test_format_a`..`f` say nothing about the input.

**3. Criteria 8-10, the deciding evidence**

- **Criterion 8, registering `slow`**
  - ORIGINAL 5: two edits, `-m slow` showed `1 selected / 22 deselected`, and the failure gave a clear diff.
  - PORT_R 4: it works, and the failure box shows left/right with a caret. But at `-vv` it prints only `.`, so the output never names the test that ran.
  - PORT_T 4: the file lacked `import purba`, and `purba 'tag(slow)'` printed only `0 cases` with exit 2 and no reason. After adding the import it is clean: `test_progressive_format failed` with expected and reading.
- **Criterion 9, misspelled `slwo`**
  - ORIGINAL 3: `PytestUnknownMarkWarning: Unknown pytest.mark.slwo - is this a typo?` at line 24. The test ran, the exit code was 0, and the line was enough to fix it.
  - PORT_R 2: `unknown marker 'slwo' … Hint: register it … markers = ["slwo: <description>"]`. 0 tests ran (exit 3), and the hint invites registering the typo.
  - PORT_T, wording K, 4: `the tag "slwo" is not in [tool.purba.tags]; the nearest is "slow"`. 26 passed, 1 blocked, exit 4. Enough to fix, but it states a fact without naming the action.
  - PORT_T, wording M, 5: `[tool.purba.tags] holds no tag "slwo"; did you mean "slow"?`. Same run result. "did you mean" names the fix directly. The gap between K and M is small.
- **Criterion 10, empty meaning**
  - ORIGINAL 1: `"slow:"` printed nothing, 23 passed.
  - PORT_R 2: `"slow:"` and `"slow: "` are accepted silently. Only `"slow"` with no colon gives `markers["slow"] no description` and aborts. That line was enough to fix that one form.
  - PORT_T 5: both `""` and `" "` give `pyproject.toml project error: the tag "slow" in [tool.purba.tags] has no meaning`. 0 cases ran, exit 4, and the line was enough.

**4. Overall ranking**

Weights: Clarity 15, Ease 15, Fidelity 15 (the original counts as 5), Readability 10, Tester complexity 10, Registering 10, Unregistered tag 10 (PORT_T scored as the mean of K and M, 4.5), Implementation complexity 5, Minimum test 5, Empty meaning 5.

1. ORIGINAL: 4.10
2. PORT_T: 3.70
3. PORT_R: 3.55

Without fidelity the order is the same: ORIGINAL 3.94, PORT_T 3.65, PORT_R 3.29.

**5. Minimum working test** (each file is `_review/min_*/tests/test_min.py`; all pass)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 | `test_` prefix, `logger`, the `writer` fixture injected from conftest |
| PORT_R | 6 | 1 | `test_` prefix, `logger`, the rule that every assert carries a message (without one, strict mode aborts) |
| PORT_T | 6 | 1 | `test` prefix, `logger`, the expectation rule (last line, one comparison against a literal); it was met without effort |

**Criterion 3 details.** Each version got case "g" plus a new test that expects an exception (`level="NOPE"` → ValueError).

- **ORIGINAL:** 1 line plus 4 lines, and nothing went wrong. ty added no new diagnostic.
- **PORT_R:** the case needed a name I had to invent. My first new test, written without a message, aborted the whole suite. After adding the message: 24 passed and ty is clean.
- **PORT_T:** the case is a new 5-line function. The exception test needed a hand-written `try/except`, because the rules give no way to expect an exception. ty and pyright still flag every `@purba.tag` (`Module purba has no member tag`), although `purba.tag` exists at runtime.

**Criterion 7, fidelity**

- **PORT_R:** the same checks. It adds 6 assert messages, renames `format` to `fmt`, names its cases, and drops the unused `writer.clear`.
- **PORT_T, checks less:**
  - The logger is no longer reset after each test.
  - 6 of the 9 raising tests report a regression as a blocked project error (exit 4), not a failure. I verified this on `<red>` and on the builtin-format test.
- **PORT_T, checks more:** `is True` on 6 asserts.
- **PORT_T, checks differently:** the dateutil test is split into 4 tests, so `smoke` now selects 4 cases.

**6. Bugs and rough edges (not scored)**

- PORT_T: `tag(...)` against a file that fails to load prints `0 cases` with exit 2 and no message. QUERY.md promises exit 3 and the nearest name.
- PORT_T: the full run on that same file exits 3, but the exit-code table gives 4 for a project error.
- PORT_T: loguru's default stderr line leaked into purba's output in the minimum test, because purba does not capture output.
- PORT_R: an `oxi.raises` failure points first at oxitest's internal `_bridge/_raises.py:40`.
- PORT_R NOTES.md says "8 tests / 20 items / pyright clean". The real run shows 9 functions and 21 items. Pyright reports 2 errors in `test_internals.py:12,32`, the same `_ymd` str-argument error the original has.
- PORT_T NOTES.md cites `run-tests.txt` and `run-tag-smoke.txt`, which are not in the folder.

Not checked: PORT_R's claim that an exception in fixture teardown is only a printed notice. I could not read either framework's source, because it lives outside the folder. So criterion 5 rests on the public API (`dir(purba)` shows only `tag`; oxitest exposes about 60 names) and on the output each runner printed.
