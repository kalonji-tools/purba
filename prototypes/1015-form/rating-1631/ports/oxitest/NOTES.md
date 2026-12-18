# Port notes: click `test_isolated_runner*` to oxitest 4.0.0

Each test checks the same things as the original: the same calls, the same
asserts, and the same `os.rmdir(d)`. The changes below are all of the changes.

## Changes from the original

- **The fixture moved from `conftest.py` to `tests/click/__fixtures__.py`.**
  `@pytest.fixture(scope="function")` became `@oxi.fixture(lifetime="function")`.
  Cited: `docs/how-to/migrate-from-pytest.md`, "Use fixtures with oxitest" and the
  table in "Translate `scope=` to `lifetime=`".
- **The fixture lost its `request` parameter.** The original does not use it, and
  oxitest has no `request` built-in. Also, oxitest does not inject a parameter that
  has no annotation. Cited: `docs/how-to/migrate-from-pytest.md` ("An unannotated
  parameter is never injected") and `docs/reference/python-api/builtins.md`, which
  lists the built-ins.
- **The fixture has the return annotation `-> CliRunner`.** Cited:
  `docs/explanation/strict-mode.md`, "Missing return annotation". `pyproject.toml`
  sets `strict = "abort"`.
- **The tests get `runner` from `fx: Fixtures` (`runner = fx.click.runner`), not
  from a parameter named `runner`.** oxitest injects only annotated parameters.
  Cited: `docs/how-to/migrate-from-pytest.md` and `docs/how-to/use-fixtures.md`,
  "Access a fixture". My first port used `runner: Fixture[CliRunner]`. oxitest
  passed it, but both checkers refused it:
  - pyright: `error: Cannot access attribute "isolated_filesystem" for class "Fixture"` (reportAttributeAccessIssue), on both tests.
  - ty: ``error[invalid-type-form]: Non-generic class `_FixtureType` cannot be specialized in a type expression``, on both tests.

  The `fx` proxy gives the checkers `Any`. `reveal_type(fx.click.runner)` in a probe
  file gives `Any` in pyright and in ty. No page of `docs/` says this. So the
  checkers do not check the `runner` value. The original's `runner` parameter had no annotation, so
  the checkers did not check it there either. `docs/index.md` says "your type
  checker works end-to-end" with typed fixtures. That was not true here with
  `Fixture[T]`.
- **`tmp_path` became `tmp: TempDir`, and `temp_dir=tmp_path` became
  `temp_dir=tmp.path`.** Cited: `docs/how-to/use-builtin-fixtures.md`, "TempDir —
  temporary directories" (`tmp.path` is a `pathlib.Path`). oxitest deletes the
  directory after the test. pytest keeps the latest `tmp_path` directories. The
  test's own `os.rmdir(d)` is unchanged.
- **The `@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")`
  mark and click's `filterwarnings = ["error"]` setting became one file-local
  decorator, `_ignore_isolated_filesystem_deprecation()`.** It runs the test inside
  `warnings.catch_warnings()` with `simplefilter("error")`, and then
  `filterwarnings("ignore", "'isolated_filesystem'", DeprecationWarning)`. Cited:
  `docs/reference/python-api/marks.md` has no filterwarnings mark, and the keys
  table in `docs/reference/configuration.md` has no warnings key. Without the
  decorator, oxitest reported both tests under `2 warnings`, not `2 passed`. A
  probe test under the decorator that emits a `UserWarning` gives `ERROR ...
  UserWarning: other` and exit 1. The decorator name starts with `_` because of
  `docs/explanation/strict-mode.md`, "Module-level definition". There are three
  differences from pytest:
  - The filters cover only the test body. pytest also covers fixture setup and
    teardown (`CliRunner()` and the `TempDir`).
  - The "error" half applies only to these two tests, not to the project. I must
    not edit `pyproject.toml`, and oxitest has no setting for it.
  - When another warning occurs, oxitest reports the test as `ERROR`. pytest
    reports it as `FAILED`.
- **Each `assert` has a message.** Cited: `docs/explanation/strict-mode.md`, "Bare
  assert", with `strict = "abort"`.
- **The tests do not import `pytest`.** oxitest and the standard library supply
  everything above.

## Type checker findings

None remain. `uvx pyright -p .` gives `0 errors, 0 warnings, 0 informations`, and
`uvx ty check` gives `All checks passed!`. I fixed these findings while I worked:

- The two `Fixture[CliRunner]` findings for each checker. See the `fx` bullet above.
- ty: ``warning[deprecated]: The overload of `contextmanager` is deprecated`` (the
  helper was `-> Iterator[None]`). The helper is now `-> Generator[None]`.
