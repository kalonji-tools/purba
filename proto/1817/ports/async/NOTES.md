# Notes on the port of `test_coroutine_sink.py`

## Which tests are `async def`

Four tests are `async def` and `await` the coroutine that the original gave to `asyncio.run`: `test_coroutine_function`, `test_async_callable_sink`, `test_concurrent_execution`, `test_recursive_coroutine`. Other lines are unchanged.

Three stay sync, because each must run a loop of its own:

- `test_using_another_event_loop` makes a loop, gives it as `loop=loop`, and runs it with `run_until_complete`. In an async test, a probe raised `Cannot run the event loop while another loop is running`. To give the case's loop would change the input.
- `test_run_multiple_different_loops` needs two loops in turn. In an async test, `asyncio.run` raised `asyncio.run() cannot be called from a running event loop`.
- `test_run_multiple_same_loop` runs its own loop twice. The case's loop runs once.

## What the async tests check differently

- **Another way:** the worker runs in the case's task, on the runner's current `_UnixSelectorEventLoop`. `logger.add` now runs inside a loop. With `loop=None`, loguru gets the loop at each write, so the inputs do not change.
- **Less:** `capsys.readouterr()` reads before the loop closes. The original's `err == ""` also covered the shutdown of `asyncio.run`.
- **More:** the runner now watches the nested coroutines, because the test awaits them. A one-way `if` in an awaited worker was refused: `[second-path] line 18 reaches line 14 of worker, which went one way only`. Under `asyncio.run`, it was free. The `if i == 0` in `test_recursive_coroutine` goes both ways.

## Kept from the first port

`capsys` is `use(Capsys)`. `reset_logger` runs at import, because there is no `before`. Two expected values are literal lists ("A computed expected value is refused").

## Rules missing, wrong or unclear

- **Unclear:** "runs on a loop of its own" does not say which loop, if the test runs in a task, or what happens to a pending task. A probe left a 10 s sleep pending and passed at once.
- **Unclear:** FORM.md does not say that `await` makes a coroutine "called by the test" and `asyncio.run` does not.
- **Still open:** `before` and `skip` are missing. The runner accepts the `yield` of a watched `@contextmanager`, but the rules refuse a `yield`.

## Surprises

- A raise in the act gives a result that FORM.md does not list: `2 cases: 2 raised`.
- The report has no `✓` marks and no seed, and writes `.purba/failed.q`.
- All three diagnostics from each checker come from the unchanged `reset_logger`.
