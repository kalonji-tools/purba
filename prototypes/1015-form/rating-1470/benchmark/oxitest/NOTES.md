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

## openfisca, tests/openfisca/

Both tests keep their inputs and expected values. The run has 22 items and exits 0. Its summary reads `21 passed · 1 warning`: the library emits a pandas `FutureWarning`, so oxitest counts `test_set_table_in_survey_parquet` as warned; `--json` counts 22 passed. Both checkers are clean. Probe with wrong expected values: `2 failed · 20 passed`.

### Differences

1. **The write is a fixture.** oxitest has no `pytest-order` equivalent, so `parquet_collection` (`lifetime="package"`) writes both files once per run. `TestWriteParquet` checks the read-back; `test_set_table_in_survey_parquet` starts from `household.parquet`. oxitest warns that the fixture "co-locates 2 modules onto one worker"; neither suggested fix fits a shared value.
2. The files go where the original writes them, into the installed package. They stay after the run, as in the original. A second run passes too. Importing the library also creates an empty `~/.config/openfisca-survey-manager` outside pytest (`paths.py` calls `xdg.BaseDirectory.save_config_path`). That write is outside this folder.
3. The `unittest.TestCase` base is dropped; the node id is unchanged.
4. Two `pyright: ignore` comments: the untyped library makes pyright infer `str` for a `Path` argument.

### oxitest docs: wrong or unclear

- **`Fixture[T]` fails both checkers**, but its docstring says checkers "resolve `Fixture[list[int]]` as `list[int]`". ty: `Non-generic class _FixtureType cannot be specialized`; pyright: `Cannot access attribute "location" for class "Fixture"`. The tests use `fx.openfisca.parquet_collection` instead.
- **Matching contradicts itself.** use-fixtures.md: "Matching is type-based"; fixture-declaration.md: "matched … by the parameter's name". use-fixtures.md says `Fixture[T]` cannot reach a yield fixture; a probe did.
- **`FrozenProxy` does not forward operators**, though "the value behaves as itself". A package-lifetime `Path` gives `TypeError: unsupported operand type(s) for /: 'FrozenProxy' and 'str'`, so the fixture yields a dataclass.
- No doc says a Python warning makes a test "warned".
- use-class-based-tests.md still names the scopes `each`/`shared`.

