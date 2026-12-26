# Notes on the port of `test_coroutine_sink.py`

All 7 cases pass, one for each pytest item. Bodies and expected values are the original's, except below.

## Where the port differs, and why

- **`capsys` is a fixture class, `use(Capsys)`.** It points `sys.stdout` and `sys.stderr` at `StringIO` buffers; `readouterr()` returns their text. Rules: "Share a setup through a fixture"; "`sys.stdout` and `sys.stderr` are free".
- **The autouse `reset_logger` runs once at module level**, as in `test_add_option_format.py`; each case forks from that state. FORM's `@before` does not exist (below). Its teardown is dropped: "nothing runs after a case, as its process ends".
- **`new_event_loop_context` is copied from the conftest.** The unused `set_event_loop_context` and unused imports are dropped.
- **`pytest.mark.skipif(cond, reason=…)` becomes `@skip_if(cond, "…")`.**
- **Two expected values are literal lists.** The original's `sorted("=> %d" % i for i in range(10))` gave `[computed-expected] line 36 computes sorted("=> %d" % i for i in range(10)), and an expected value is a literal`. Rule: "A computed expected value is refused".

## Rules that are missing, wrong or unclear

- **`before` and `skip` do not exist.** `from purba import before` gives `ImportError: cannot import name 'before' from 'purba'`; `skip` too. `purba.__all__` has only `skip_if, use, case, raises, warns, Caught, Samples, Checkpoints, Fingerprints`.
- **No `--seed`.** `purba --seed 3 tests/…` gives `purba: invocation error: usage: purba [<query>]`. The count line has no seed and no slowest case.
- **FORM omits the config.** Without it: `purba: invocation error: no pyproject.toml holds [tool.purba]; add one with it to .`. No rule covers `# purba: tag[…]` or `[tool.purba.tags]`.
- **The `try` rule is unclear.** "Any other `try` must take both ways in a case." `new_event_loop_context`'s `try/finally` never raises and the test's `with` enters it, so it is watched; it passed. A one-way `try/finally` in a plain helper passed too.
- **The report differs from FORM.** No `✓ ✗ ! ⊘` marks; a refused case counts as blocked: `4 cases: 1 failed, 3 blocked; 3 project errors`, its line `project error: [second-path] …`. Exit code is 1 with a failure, 4 with refusals only; FORM names only 0.

## What surprised me

- A failing run writes `.purba/failed.q` into the start folder, which FORM says the runner watches.
- The type checkers flag only the verbatim `reset_logger` lines in my file, as in `test_add_option_format.py`.
