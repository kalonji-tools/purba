# Notes of the three ports

Each file had its own porter. The flaskr port imports `tests.flaskr.auth_actions`, since the files now sit in one project. The notes of `tests/flaskr/test_factory.py` are the last section.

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

## flaskr, `tests/flaskr/`


The port runs all 12 items of the original and all 12 pass under `strict = "abort"`.
The three fixtures that `test_blog.py` uses are `@oxi.fixture(lifetime="function")` declarations in `tests/__fixtures__.py`.
Every test asks for them as `Fixture[T]` parameters with the same names as in the original.
oxitest forced three changes: a message on each assert, frozen-dataclass cases with word IDs, and a type-checker cost.
`ty` and pyright both reject every `Fixture[T]` annotation.

### Map

| Original (pytest) | Port (oxitest) | Cases |
|---|---|---|
| `conftest.py` `_data_sql` | `tests/__fixtures__.py` `_data_sql`, read from `tests/data.sql` (a copy) | — |
| fixture `app` (`tempfile.mkstemp`, yield, close + unlink) | fixture `app(tmp: TempDir) -> Flask`, `lifetime="function"`, no yield | — |
| fixture `client(app)` | fixture `client(app: Fixture[Flask]) -> FlaskClient`, `lifetime="function"` | — |
| fixture `runner(app)` | not ported | — |
| class `AuthActions` | `tests/auth_actions.py` `AuthActions`, a plain class | — |
| fixture `auth(client)` | fixture `auth(client: Fixture[FlaskClient]) -> AuthActions`, `lifetime="function"` | — |
| `test_index` | `test_index` | 1 |
| `test_login_required[/create, /1/update, /1/delete]` | `test_login_required[create, update, delete]` | 3 |
| `test_author_required` | `test_author_required` | 1 |
| `test_exists_required[/2/update, /2/delete]` | `test_exists_required[update, delete]` | 2 |
| `test_create` | `test_create` | 1 |
| `test_update` | `test_update` | 1 |
| `test_create_update_validate[/create, /1/update]` | `test_create_update_validate[create, update]` | 2 |
| `test_delete` | `test_delete` | 1 |
| | | **12** |

All three parametrized tests share one case type, `Route(path: str)`, a frozen dataclass in `test_blog.py`.
The tests take `path` in expanded mode, as the original does.

### Changes that oxitest forced

- **A message on every assert.** Strict mode refuses a bare `assert`. Each of the 18 asserts now carries a short message. The compared values are unchanged.
- **Cases are frozen dataclasses with word IDs.** Strict mode refuses dict cases. A case ID is a Python keyword argument, so `/create` cannot be an ID. The IDs name the route instead: `create`, `update`, `delete`. In `test_exists_required` the IDs `update` and `delete` stand for `/2/update` and `/2/delete`.
- **Fixtures are annotated and injected by annotation.** Every fixture declares a return type, and every injected parameter is `Fixture[T]`. A fixture asks for another fixture the same way.

### Changes made by choice

- **`AuthActions` lives in its own module, `tests/auth_actions.py`.** The test module imports it to annotate `auth: Fixture[AuthActions]`. This keeps the test module from importing `__fixtures__.py`.
- **`runner` is not ported.** No blog test uses it, and the task ports only the fixtures that `test_blog.py` uses.

### Changes made to follow oxitest's documentation

- **The database file lives in the built-in `TempDir`.** The original makes a file with `tempfile.mkstemp`, then closes and unlinks it after the yield. The port asks for `tmp: TempDir` inside the `app` fixture and puts `flaskr.sqlite` in it. oxitest removes the directory at the `app` fixture's boundary, which is the end of the test. `app` therefore returns its value and has no teardown code of its own.
- **`data.sql` is read with `Path.read_text`** instead of `open(...).read().decode()`. The text is the same.

### Type checkers

`CHECKERS.txt` holds the real output: `ty` reports 21 diagnostics, and pyright reports 26 errors.
Every one of them comes from a `Fixture[T]` annotation. No other error is reported.

- `ty` rejects each `Fixture[T]` annotation: `Non-generic class _FixtureType cannot be specialized in a type expression` (21 annotations).
- pyright accepts the annotation, but types the parameter as the class `Fixture`, not as `T`. Each use of the value is then an error. `client.get` is an example: `Cannot access attribute "get" for class "Fixture"` (25 errors). `AuthActions(client)` in `__fixtures__.py` is `reportArgumentType` (1 error).
- oxitest's documentation says that `T` flows through to the type checker. With ty 0.0.99 and pyright 1.1.411 it does not.
- The other documented route, the `fx: Fixtures` proxy, types every value as `Any`. The documentation says so. It would silence both checkers, but no checker would then see the fixture types. The port keeps `Fixture[T]` and leaves the errors visible. It adds no suppression comment.

### oxitest problems hit

- The `Fixture[T]` type-checker failure above.
- The strict-mode documentation lists an "unused fixture" check. A probe added a typed `runner` fixture to `__fixtures__.py` that no test asks for. With `strict = "abort"`, and again with `--strict=enforce`, the run reported no violation and passed all 12 items.
- The documentation's code examples are `--8<--` include markers. The included files are not in `docs/user/`, so the examples were not readable. The port follows the prose and the installed package's docstrings.
- Nothing in the original was impossible to express.

### Where the port checks differently

- **Checks the same.** Each original assert is present, with the same operands and operator, in the same order.
- **Isolation is the same.** Each test gets its own app, client, `AuthActions` and database file. A probe on a copy of the port confirmed that the run can fail: changing `count == 2` to `count == 3` failed `test_create` (exit 1). Removing that assert's message made the run abort with exit 3 before any test ran.
- **Teardown differs.** The original closes the descriptor and unlinks the file. The port relies on `TempDir` to delete the directory that holds the file.
- **Test IDs differ.** `test_login_required[/create]` is now `test_login_required[create]`, and so on, as listed in the map.

## flaskr, `tests/flaskr/test_factory.py`

Both tests pass: `2 passed`. The port uses the fixtures of `tests/flaskr/__fixtures__.py`.

1. `client: Fixture[FlaskClient]`, because oxitest injects only annotated parameters.
2. Each assert has a message. Without them, strict mode aborted with `bare-assert` (exit 3).
