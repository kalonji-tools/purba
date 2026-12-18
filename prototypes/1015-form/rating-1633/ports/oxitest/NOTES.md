# Notes of the ports

Each file had its own porter.

24 tests pass: the 2 cases of each new test, and the 20 of test_add_option_format.py.
pyright and ty report no errors.

## tests/loguru/test_formatting.py

- The autouse `reset_logger` of `__fixtures__.py` applies here unchanged, as
  loguru's conftest one did. I added nothing to `__fixtures__.py`.
- `writer` became `lambda _: None`. The test never reads the sink. It only needs
  a handler, because `Logger._log` returns early without one. loguru formats the
  message in `Logger._log`, before any handler's `emit`, so the kind of sink does
  not change the check. A fixture is not needed: none of the four questions in
  docs/how-to/use-fixtures.md applies. I did not import `Writer` from
  test_add_option_format.py, because that is a test module, not a helper module.
- `@pytest.mark.parametrize("colors", [True, False])` became two frozen
  dataclass cases. The IDs are `colors` and `no_colors`, not `True` and `False`.
- `pytest.raises` became `oxi.raises`, with the same regex and `.value`.
- The assert has a message, because strict mode refuses an assert without one.
- Left for the type checkers: one ignore comment on `.info(123, baz=456)`. Both
  checkers reject an `int` message with keyword arguments. The call is
  ill-typed on purpose, because the test proves that loguru rejects it at runtime.

## tests/click/test_termui.py

- `runner` is gone. The original test takes it but never uses it, and
  `CliRunner()` only stores its settings. So tests/click/ needs no
  `__fixtures__.py`.
- `_create_progress` stays a file-local helper, which strict mode allows. Its
  `length` parameter is gone, because this test uses only the default, 10. It
  keeps `setattr`, because the `"test"` case puts a `str` item on a bar of
  `int`s. Passed as typed arguments instead, both checkers reject the
  `str` `item_show_func` on a bar of `int`s.
- `@pytest.mark.parametrize("test_item", ["test", None])` became two frozen
  dataclass cases. The IDs are `item` and `no_item`, not `test` and `None`.
- Both asserts have a message. The `if`/`else` stays as in the original.
- Left for the type checkers: nothing.

## tests/loguru/test_add_option_format.py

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
