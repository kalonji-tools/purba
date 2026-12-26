# Notes of the ports


## loguru, `tests/loguru/`


All 8 tests and every case are ported with the same checks. oxitest ran 20 items, all passed under `strict = "abort"`; pytest also runs 20. ty and pyright are clean. Two oxitest problems forced workarounds; one behaviour is looser than pytest.

### Test map

| Original | Port | Cases |
|---|---|---|
| `test_format` (6) | `test_format`, `FormatCase` | `message_field`, `no_fields`, `level_twice`, `level_attributes`, `function_constant`, `function_reads_record` |
| `test_progressive_format` | same name | — |
| `test_function_format_without_exception` | same name | — |
| `test_function_format_with_exception` | same name | — |
| `test_invalid_format` (3) | `test_invalid_format`, `InvalidFormatCase` | `negative_int`, `float`, `plain_object` |
| `test_invalid_markups` (5) | `test_invalid_markups`, `MarkupCase` | `unclosed_tag`, `close_without_open`, `close_before_open`, `bare_close`, `unknown_tag` |
| `test_markup_in_field` (2) | `test_markup_in_field`, `ColorizeCase` | `colorized`, `plain` |
| `test_invalid_format_builtin` | same name | — |
| conftest `reset_logger` | autouse fixture in `tests/__fixtures__.py` | |
| conftest `writer` | plain `Writer` class | |

### Forced changes and workarounds

1. **Stub-only types fail at collection.** oxitest calls `get_type_hints()` on every parametrize case class. `loguru.FormatFunction` exists only in loguru's `.pyi`, so importing it under `TYPE_CHECKING` raises `NameError`. Fix: a runtime stand-in in an `else:` branch; checkers still see the real alias.
2. **`oxi.Yields[None]` fails both checkers.** ty reports `invalid-type-form` and pyright reports `reportInvalidTypeForm`. Fix: `Iterator[None]`, which oxitest's own how-to examples use.
3. **ty skips mypy-style `# type: ignore[code]` comments.** The two deliberate type errors (private constructor, `format=<object>`) carry per-checker suppressions; pyright needs two rules there.

### Choices that are not forced

- **No `Fixture[T]` injection.** oxitest's use-fixtures guide says to skip a fixture unless one of four conditions holds. `writer` meets none of them, so each test builds a `Writer()`.
- The parameter `format` is renamed `fmt`. The last test needs the builtin `format`, and the new name avoids shadowing it.
- `1 / 0  # noqa: B018` became `_ = 1 / 0`, because pyright flags an unused expression. It raises the same error.
- `import loguru._logger` is explicit, because both checkers reject the implicit submodule access.

### Stricter or looser than the original

- **Stricter:** strict mode aborts the run on any assert without a message. Every assert now has one (probe: exit 3). Case fields are typed, and both type checkers pass.
- **Same:** `oxi.raises(match=...)` uses `re.search`, as pytest does.
- **Looser:** an exception in `reset_logger`'s teardown is only a printed notice. All tests still pass and the run exits 0. pytest would report an error (probed).

Probes on copies: a raising autouse setup errors all 20 tests; a teardown marker is written 20 times; a wrong expected value and a wrong regex give 2 failed, 18 passed.


## loguru, tests/loguru/test_coroutine_sink.py

All 7 tests keep their inputs and expected values. oxitest ran 27 items (4 async), all passed under `strict = "abort"`. pyright and ty are clean.

### Async and sync

- **`async def`:** `test_coroutine_function`, `test_async_callable_sink`, `test_concurrent_execution`, `test_recursive_coroutine`. Each awaits its coroutine on oxitest's loop.
- **Sync:** `test_using_another_event_loop` adds a sink for a loop that is not running, then runs it. `test_run_multiple_different_loops` runs two loops in turn. `test_run_multiple_same_loop` stops and restarts one loop. Inside an async test, probes gave `RuntimeError: Cannot run the event loop while another loop is running` and `asyncio.run() cannot be called from a running event loop`.

### What the async tests check differently

- **Less:** `logger.add` runs while a loop runs. The original added the sink before `asyncio.run` made a loop; `test_run_multiple_different_loops` still checks that.
- **Another way:** the output is read while the loop runs, not after `asyncio.run` closed it. Both forms fail when `complete()` does not wait: with `await logger.complete()` deleted, tests 1-3 fail (probe).
- **More:** nothing.

### Other differences

- `reset_logger` runs before and after each test, unchanged. Probe: with its body emptied, 6 of 7 fail.
- `capsys` became `StdCapture`, `async_writer` became `_async_writer` (strict refuses a public helper), `new_event_loop_context` became `contextlib.closing(...)`, and `skipif` became `mark.skip(when=...)`. Every assert has a message.

### Missing, wrong or unclear

1. **`CaptureResult` does not unpack.** The how-to writes "`CaptureResult(out, err)`", and migrate-from-pytest has no `capsys` row. Output: `TypeError: cannot unpack non-iterable CaptureResult object`.
2. That `TypeError` was `ERROR`, not `FAILED`; no page says why.
3. use-async-tests says an async test that arranges nothing async is unaffected. It does not say if an autouse sync fixture counts. Probe: `reset_logger` ran with no loop.
4. `-vv` prints no test names. cli.md does not say what `full` shows.
5. `oxitest --color=never -rs` reports `unexpected argument '--color'`.
