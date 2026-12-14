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

## loguru, tests/loguru/test_activation.py

All 33 items keep the original's inputs and expected values. The run gives 53 passed (20 + 33). pyright and ty are clean.

### Differences from the original

1. **Module name.** loguru silences by the caller's `__name__`, and every name case assumes `tests.test_activation`. oxitest names this module `_oxitest_collect_<hash>`. An inline autouse fixture sets `__name__` with `Patcher` for each test. Without it, 6 items fail.
2. **`incomplete_frame_context`** has `params`; oxitest has none. Each param is an inline fixture, and one shared `oxi.parametrize` picks it through `FixtureRef`. `monkeypatch.context()` became the fixture's own `Patcher`. A mutant that skips one patch fails exactly its 3 cases.
3. The fixtures are inline because, imported from `__fixtures__.py`, oxitest reported `fixture 'simulate_no_frame_available' in tests/loguru/test_activation.py shadows definition in tests/loguru/__fixtures__.py`.
4. The original pops `__name__` from the module for good; here `Patcher` restores it after each test.
5. `writer` is a `Writer` class, as in the format port. Cases have names; asserts have messages.

### oxitest problems

- **Wrong:** test-tree-imports.md says the dotted name is used when it "resolves … back to that same file". `find_spec("tests.loguru.test_probe")` resolved to the file, but `__name__` stayed synthesized, with no notice. oxitest's editable install puts its own `tests` directory on `sys.path`; a directory named `ttt` got `ttt.loguru.test_probe`.
- **Wrong:** both checkers reject `FixtureRef[T]`: pyright says `"FunctionType" is not assignable to "_FixtureRefType"`, ty says `Non-generic class _FixtureRefType cannot be specialized`. ty also rejects `Fixture[T]`.
- **Wrong:** use-parametrize's form `-E 'name(test_disable[this_module])'` gives `parse error: unexpected character '['`.
- **Contradiction:** use-fixtures says `Fixture[T]` matches by type; fixture-declaration says by name.
- **Missing:** no user doc maps pytest fixture `params`.
- **Unclear output:** a parametrized failure is headed `no_frame_available - test_log_before_enable_incomplete_frame_context`, without `FAILED` or a path. It shows the parameter as `<function simulate_no_frame_available …>`, but the test received `None`.
