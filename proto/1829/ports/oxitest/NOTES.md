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


## cashews, tests/cashews/test_add_prefix.py


All 8 tests run on both backends: 16 items with pytest's ids, calls and expected values. All 36 items pass under `strict = "abort"`; ty and pyright are clean. Probes: a wrong key fails 2 items; no `_add_prefix` on `get_many` fails 2; the backend closes 16 times, also after a failure.

### Differences

1. **No fixture params.** `raw_backend` reads `TestIdentity.param_id`. Each test carries `@_backends` and an unused `backend` parameter: without it, `TypeError: test_get() got an unexpected keyword argument 'backend'`. `FixtureRef` cannot do it: `target` and `cache` still resolve `raw_backend` by name. An unknown case id raises `LookupError`.
2. **`target` is async.** Sync, it gives `sync fixture 'target' cannot depend on async fixture 'raw_backend'`.
3. **`_add_prefix` is arranged on each test, not autouse.** It must be async to depend on `cache`, and async autouse at function lifetime is refused, even in an all-async module. The hint's `lifetime="module"` gives `cannot depend on async fixture 'cache' — lifetime mismatch`.
4. **No `backend_factory`.** It only called `backend_cls(*args, **kwargs)`.
5. **A checker-only alias** `type Fixture[T] = T` (second docs item).

### Docs missing, wrong or unclear

- **Missing:** migrate-from-pytest has no route for `params=`/`request.param`. use-fixtures says `TestContext` carries "params"; `TestContext.param` is "Always None".
- **Wrong:** `Fixture`'s docstring and index.md say checkers read `Fixture[T]` as `T`. pyright: `Cannot access attribute "get" for class "Fixture"`; ty: `Non-generic class _FixtureType cannot be specialized`.
- **Wrong:** use-fixtures and migrate-from-pytest say `Fixture[T]` matches by type. Renamed to `tgt`: `fixture 'tgt' not found`.
- **Unclear:** the sync-on-async refusal comes at run time, with the generic "check the fixture function body" hint and `RuntimeWarning: coroutine 'FixtureInstantiator._build_async' was never awaited`. errors.md's fix, "Match the lifetimes", does not fit: both are `function`.
- **Wrong:** cli.md gives `query tests` a `--verbose`; `oxitest query tests --verbose=full` gives `no such path query`.
