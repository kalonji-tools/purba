# Port notes

## Where the port differs

1. The conftest fixtures sit in each test file. The autouse `reset_logger` is `@before(reset_logger)` on each test, with no reset after ("nothing runs after a case").
2. `writer` is the class `Writer`, as `use(Writer)`: inputs are typed, and pyright rejects the original function's attributes. Unused `clear` is dropped.
3. `test_invalid_format` adds `match="Invalid format"` ("not checked by its type alone"). Probe: ``line 103: `with raises(TypeError):` checks the type alone``.
4. flaskr's `app` is the stock `FlaskrApp(Samples, Fingerprints)`: "a stock is an input whose state lives outside the process, such as a database file". Its teardown is `discard`.
5. Asserts in the middle of an act moved to the end, their responses named ("the act ends at the first check").
6. The requests in the checks of `test_author_required` and `test_exists_required` moved into the act ("a reading reads; it does not act").
7. `flaskr.auth` and `flaskr.blog` are imported at module level. Without that, the first case failed (Files): `the case made or changed app/flaskr/__pycache__/auth.cpython-312.pyc, which is kept`.
8. `data.sql` is copied beside the test. `import loguru._logger` and two `# type: ignore` clear checker errors.

## Rules missing, wrong or unclear

- **"A reading reads; it does not act"**: the runner accepted `client.post("/1/update").status_code == 403` as a check; it refuses only a change a later check sees.
- **When a stock is required**: a plain `app()` fixture passed, and a probe check that deleted a row was still refused (`it holds when read alone, and fails after the checks before it`). Is a file in the case's own `TMPDIR` "outside the process"?
- **Files**: bytecode is not mentioned. Only the first case fails, as the `.pyc` is kept, so the result depends on the tree. A directory made there (`app/instance`) was not reported.
- **"when it can read the annotation"**: a `TYPE_CHECKING` type (`loguru.Record`) turns the check off silently: `format=5` passed, but with `Callable[[int], str]` it was refused.
- **"declare the input `object`"** fixes the case line only; both checkers still reject the call in the test.

## Surprises in the output

- The count line has no `skipped` field, unlike FORM.md.
- A `raises` counts as a check (`43 checks held`), so a test with no assert passes. No rule says so.
- In the examples, stages `ann` and `bob` count twice (13 cases): in their module and its importer.
