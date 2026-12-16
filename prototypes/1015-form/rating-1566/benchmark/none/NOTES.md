# Notes on the port

The port keeps every input and expected value. All 34 cases pass (`OUTPUT.txt`). `tests/flaskr/test_factory.py` had a porter of its own; its notes are the last section.

## Where the port differs, and why

- **conftest.py:** the form has no conftest, so each test file holds its fixtures. The autouse `reset_logger` becomes `@before(reset_logger)`, without its teardown, because nothing runs after a case. `app` becomes a stock, `App(Samples, Fingerprints)`, with its teardown in `discard` (Stocks). `runner` is dropped, because `test_blog.py` does not use it. `data.sql` is copied.
- **parametrize:** one `case` for each item. Each case also names `writer=use(writer)` or `client=use(client)`: a test with cases has no default.
- **test_invalid_format:** `match=` is added, because a raise is not checked by its type alone. `format: object` passes a wrong type on purpose.
- **flaskr:** each request between or inside checks moves into the act: the act ends at the first check, and a reading does not act.
- **`import flaskr.auth, flaskr.blog`** and **`writer` with no annotation:** see findings 2 and 1.

## Rules missing, wrong or unclear

1. **The input type check fails on `Any`.** With `writer: Any = use(writer)`, each case gave `✗ … › runner … TypeError: typing.Any cannot be used with isinstance()`. That counts as failed (the code's fault), but the fault is the runner's. On a case-given input, the same annotation passed.
2. **The tree watch counts the bytecode cache.** The first case that called `create_app` failed: `the case made or changed app/flaskr/__pycache__/auth.cpython-312.pyc`. A second run passed. No rule says this. The `app/instance` directory that the case made is not reported.
3. **"A reading does not act" is enforced only by the alone-versus-in-order comparison.** In a probe, the original `assert client.post(path).status_code == 404` and the three acting checks of `test_author_required` gave `✓`.
4. **Does `raises` alone count as a check?** "A check is one comparison", and a case with no check is refused. But `test_invalid_markups` has only a `raises`, and it passes.
5. **Where do shared fixtures live?** No rule says.
6. **An input declared `object`** type-checks on the case line. But the act's call then fails both checkers (pyright `reportArgumentType`, ty `no-matching-overload`).

## Runner output that surprised me

- Each `in` check on bytes prints the page as its reading, even when it holds.
- "43 checks held" counts each `raises` line.
- Pyright gives 11 errors and 2 warnings; 9 errors come from loguru's conftest code, as in the originals. ty gives 10.

## `tests/flaskr/test_factory.py`

Both tests pass: `2 cases: 2 passed`, on the first run in a clean tree.

Where the port differs, and why:

1. In `test_config`, both `create_app` calls moved into the act, because a reading does not act. The runner accepts them inside the asserts too.
2. `assert create_app({"TESTING": True}).testing` became `assert configured.testing is True`. The runner refused the bare assert.
3. The `app` fixture returns the app, and does not yield it and then close and remove the database. The runner refused the yield. The runner removes the case's temporary directory, which holds the database, and the descriptor closes when the case's process ends.
4. Fixtures became `use(…)` defaults. `runner`, `auth` and `AuthActions` are not ported, because this file uses none of them.
5. `import flaskr.auth` and `import flaskr.blog` were added. Without them, the first run in a clean tree failed `test_config` with `[file-left-in-tree]` for their `.pyc` files, and a second run passed.

Rules missing, wrong or unclear:

1. The rule of a file left in the tree says nothing of bytecode, so the verdict depends on the history of runs. It does not say that folders are ignored: `create_app()` makes `app/instance`, and no line reports it.
2. The runner accepted `assert not create_app().testing`, a reading that calls the code under test. It is unclear whether "a reading does not act" is enforced.
3. No rule says how to check that a reading is true: `is True` or `== True`.
4. The sheet does not say whether a database in the case's temporary directory must be a stock.
