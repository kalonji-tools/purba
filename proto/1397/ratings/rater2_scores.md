I ran all three versions and modified copies of each under `_review/`. The pytest original is still the easiest to read and change. The oxitest port (PORT_R) is the most faithful port and has the clearest failure output: it passes both type checkers with 0 errors. Its costs are a heavy rule set, one awkward typing workaround, and a vague known-failure signal. The purba port (PORT_T) is the plainest Python and gives the best fault lines. But it has no parametrize and no fixtures, which made `test_add_option_format.py` grow to 245 lines of copied boilerplate, and it refuses a known failure placed next to a skip.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | Original pytest | PORT_R oxitest | PORT_T purba |
|---|---|---|---|
| 1 Readability | 4 | 4 | 3 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 4 | 4 | 3 |
| 4 Complexity for the tester | 4 | 2 | 3 |
| 5 Complexity of the implementation | 2 | 1 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | n/a | 5 | 4 |
| 8 Known failure + skip that holds | 4 | 3 | 3 |
| 9 Known failure + skip that does not hold | 3 | 2 | 4 |

Evidence for each row:
- **Readability:**
  - The original is 87 lines, but its parametrize cases are positional tuples.
  - PORT_R is 186 lines with named cases (`exclaim=FormatCase(message="g", ...)`). It also carries a `TYPE_CHECKING` block (lines 15-23) and two-checker ignore comments (line 137).
  - PORT_T is 245 lines: 20 near-identical functions. 9 of them repeat a 7-line `error = None; try/except` pattern.
- **Clarity:** I mutated case g to expect `"g?\n"`.
  - PORT_R printed `exclaim - test_format`, the parameters, left/right with a caret, and `format '{message}!' should render 'g' as 'g?\n'`.
  - pytest printed a diff under the id `test_format[g-{message}!-g?\n]`.
  - purba printed `expected 'g?\n' / reading 'g!\n'`. When nothing was raised, it printed `the try at line 123 expects TypeError, and the statement did not raise it`.
- **Ease of use:**
  - **Adding the case:** one line in the original and in PORT_R. In PORT_T it is a new 7-line function.
  - **Adding the new test** (level threshold: `level="INFO"`, debug "x", info "y", expect `"y\n"`):
    - pytest and purba ran it on the first try.
    - oxitest aborted with `bare-assert line 195` and `strict violations found — aborting (exit 3)`. That line was enough to fix it.
  - **Type checkers:**
    - PORT_R stays at 0 errors in ty and pyright. ty caught a misspelled dataclass field (`unknown-argument`). At run time the same typo gives a raw traceback through `_loader.py`.
    - The original keeps 9 ty errors, all in conftest. They are noise.
    - PORT_T went from 39 to 41 pyright errors (one per new `writer.read()`), so its checkers are not usable.
  - **Framework errors:**
    - pytest's parametrize count mismatch message is clear.
    - purba's is plain English: `the parameter writer has no default, and purba cannot see which fixture builds it`.
- **Complexity for the tester:**
  - **pytest:** parametrize, fixtures matched by name through conftest, autouse, `raises(match=)`, `skipif`.
  - **oxitest:**
    - frozen-dataclass cases
    - the special file `__fixtures__.py`
    - `lifetime`/`autouse`
    - injection by type (`tmp: TempDir`)
    - `mark.skip(when=)`
    - the strict rules (assert messages, no single-case parametrize, no stray helpers, ...)
    - a runtime alias needed because of `get_type_hints`
  - **purba:** only 2 special names (`purba.skip_if` and `# purba: known_failure[...]`). But there are about 10 rules on assert form and placement (TESTS.md L21-30).
- **Complexity of the implementation:** no runner code is in the folder, so I judged from the APIs.
  - oxitest has a Rust scheduler, workers, AST-rewritten loading, type-based dependency injection, a strict linter, a query DSL, a TUI and a debugger. The notes list 3 cases where its docs and its behaviour disagree.
  - pytest is large: assertion rewriting, plugins, injection by name.
  - purba has no fixtures, parametrize or options, but it does static analysis of expectations, tracks helper paths ("second-path"), and has a query language.
- **Fidelity:** see section 7 of this report.

**2. Per version**

- **Original pytest:**
  - Strongest: the shortest, densest form. A case is one tuple line (`test_add_option_format.py:15`).
  - Weakest: the fixtures are invisible in the test. The conftest gives 9 ty errors and 9 pyright errors.
  - In criterion 9, a stale xfail passes with exit 0.
- **PORT_R (oxitest):**
  - Strongest: it is type-clean (0/0), every case has a name and every assert has a message. Its failure panel is the most informative of the three.
  - Weakest: the tester has to learn many rules, and strict mode aborts the whole run on one bare assert. It needs a workaround for `FormatFunction`, which loguru defines only in its `.pyi` stubs (lines 15-23).
  - In criterion 9, the XPASS exits 1 but shows only `X`. No test is named.
- **PORT_T (purba):**
  - Strongest: plain functions with no magic, and the clearest fault lines (`a known failure passed, so remove its mark`).
  - Weakest: the parametrized tests were unrolled into copies. `reset_logger` is copied into 3 files.
  - The type checkers report 41 errors after my edits.
  - The reset in `test_add_option_format.py` runs only before each test, not after (lines 6-11), unlike the original.

**3. Criteria 8 and 9, one line each**

C8 (known failure on `test_template_string`, skip condition true on 3.12):
- **Original 4:** `SKIPPED (Templa...)`, exit 0, the test did not run, and the xfail was accepted silently.
- **PORT_R 3:** only `.....................s`, exit 0, the test did not run, and the skip reason is not shown even at `-vv`.
- **PORT_T 3:** `project error: skip_if stands beside a known failure on the test; a test takes one switch`, exit 4, the test did not run.
  - The line was enough to know what to remove, but not which switch.
  - Dropping the known-failure tag gave skipped and exit 0.
  - Dropping the skip gave `raised: NameError: name 'Template' is not defined` and exit 4.
  - The task's "keep its skip" cannot be met in purba's form.

C9 (known failure on `test_file_deleted_before_write_without_delay`, skip condition false):
- **Original 3:** `XPASS`, `20 passed, 1 skipped, 1 xpassed`, exit 0, the test ran. The stale mark passes unnoticed.
- **PORT_R 2:** `....................Xs` and `1 xpassed · 20 passed · 1 skipped`, exit 1, the test ran.
  - No test name and no reason appear on screen.
  - `--lf` reran all 22.
  - The JSON gives `"status": "failed"` with no message.
  - The line was not enough to fix it.
- **PORT_T 4:** a project error (the same one-switch line), exit 4, the test did not run.
  - After I dropped the skip, it printed `failed: a known failure passed, so remove its mark` and exited 1.
  - Each line was enough to act on.

**4. Ranking**

Weights: Clarity 20%, Readability 15%, Ease 15%, Fidelity 15%, Tester complexity 10%, Implementation complexity 5%, Minimum test 5%, C8 7.5%, C9 7.5%. The original's score is renormalised without Fidelity.
1. Original pytest: 3.85
2. PORT_R (oxitest): 3.78
3. PORT_T (purba): 3.53

Between the two ports, PORT_R wins on fidelity, clarity and type-checking. PORT_T wins on fault-line quality and tester complexity.

**5. Minimum working test** (files in `_review/min/*/tests/test_min.py`, each passed with exit 0)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| Original | 6 | 1 (`from loguru import logger`) | `test_` prefix, `logger` |
| PORT_R | 6 | 1 | the same, plus the assert-message rule (first try aborted: `bare-assert line 8`, exit 3) |
| PORT_T | 6 | 1 | the same (the assert is last and compares to a literal, so it passed on the first try) |

All three use a list as the sink: `logger.add(out.append, format="{message}")` and `assert out == ["a\n"]`.

**6. Bugs and rough edges (not scored)**

- Both NOTES.md files describe an older 2-test run: PORT_R says `1 passed · 1 skipped` and PORT_T says `2 cases: 1 passed, 1 skipped`, while OUTPUT shows 21 passed.
  - PORT_R's notes name a `run-output.txt` that does not exist.
  - `__fixtures__.py:27` says "see NOTES.md" about `Yields`, but NOTES.md does not cover it.
- oxitest:
  - `oxitest query fixtures` does not list the user's `reset_logger`, but a probe showed that it runs.
  - The `oxi.raises` failure panel points first at `oxitest/_bridge/_raises.py:40`, not at the test.
  - `query marks` lists only `skip`.
  - A misspelled mark (`xfial`) is caught, but only as a bare `1 collection error`.
- purba:
  - It does not capture stderr: loguru's default handler line appeared in the run output.
  - It writes `.purba/` into the project.
- pytest: the original's `-rs` summary does not list XPASS; I needed `-rX`.

I did not read the oxitest or purba source, because it is outside my folder, so the implementation-complexity scores are inferred from the APIs and the behaviour I saw. I did not test PORT_T's skip on Windows.
