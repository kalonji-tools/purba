# Notes on the port of `test_coroutine_sink.py`

## Where the port differs

- **`capsys` is a fixture of the file, `use(Capsys)`.** The form has no `capsys`. `Capsys` swaps `sys.stdout` and `sys.stderr` for `StringIO`s ("`sys.stdout` and `sys.stderr` are free"). A probe with a raising sink showed loguru's error in `err`.
- **The autouse `reset_logger` runs at import, not through `@before`.** `from purba import before` gave `project error: [foreign-decorator] the decorator before is not purba's`. Each case forks from the reset state, as in the existing port. The reset after the test is dropped: "nothing runs after a case".
- **Two expected values are literal lists,** not `sorted("=> %d" % i for i in range(10))`. Rule: "A computed expected value is refused". Output: `[computed-expected] line 3 computes sorted("=> %d" % i for i in range(2)), and an expected value is a literal`.
- `pytest.mark.skipif` became `@skip_if(condition, "reason")`. `new_event_loop_context` is copied verbatim from the conftest. Unused imports are dropped.

## Rules missing, wrong or unclear

- **FORM.md names `before` and `skip`, but `purba` does not have them** (runtime `__all__` and `__init__.pyi`). `@skip("never")` gave the same `foreign-decorator` error.
- **"`yield` is refused before the run" is wrong or contradicts itself.** The form watches "a `@contextmanager` function of the same file", which needs a `yield`. The runner passed the conftest's generator.
- **Unclear: a coroutine that the test makes but the loop runs.** A one-way `if` in a nested `async def` given to `asyncio.run` passed. An `assert` in it was refused: `[assert-before-expectation] line 25 reaches line 22 of worker`. Both fit "who calls it decides", but FORM.md does not say that the loop is the caller.

## What surprised me

- The report has no `✓ ✗ ! ⊘` marks: one line for each case, `path::test[::case] passed|failed`. A refusal prints `project error: [code] …` and counts as blocked (`1 case: 1 blocked; 1 project error`, exit 4). FORM.md says it counts as refused.
- The count gives no seed and no slowest case.
- A failing run wrote `.purba/failed.q` and `.purba/.gitignore` into the start folder, and printed `rerun 3 failed: purba @.purba/failed.q`, not `--seed N`. I removed them.
- `purba --help` printed `invocation error: --help names no test; the nearest is tests` (exit 3).
- Each checker gives three diagnostics in this file, all from the verbatim `reset_logger` (loguru's stubs hide `_logger`). The existing port has the same three.
