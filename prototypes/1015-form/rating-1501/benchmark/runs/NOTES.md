# Notes on the port of dogpile.cache's test_dbm_backend.py

## Where the port differs, and why

- **Each test class is a stock.** The dbm file is "a database file" (Stocks): `Backend` subclasses `Samples` and `Fingerprints`. A stock's inputs cannot be set, so each class's `config_args` sits on its own subclass. Each suite test has one case per class: 8 cases for pytest's 8 items.
- `_backend()` is `sample()`; `teardown_method` is `discard()`, without its `_region_inst` branch (the region was cut).
- `setup_class` is `@skip_if(not installed(…), "Backend dogpile.cache.dbm not installed")`, read at import, with its file in a throwaway directory.
- `test_fname` is joined to the case's temporary directory (Files: a file made in the run's folder fails the case). So the 8 items no longer share one file. The runner's removal of that directory replaces the module's `teardown()`.
- `eq_` is a plain `assert` (The checks).
- `== NO_VALUE` is `isinstance(…, NoValue)`: an expected value is a literal. `NoValue` is an enum whose single member is `NO_VALUE`.
- `_backend_loader` comes from `dogpile.cache.backends`: pyright flags `region`.

## Rules missing, wrong or unclear

1. **The refusal's hint leads to a second refusal.** It says `write a literal, or take it as an input of the case`. Then `expected=NO_VALUE` gives `gives expected=…, an expected value, which computes NO_VALUE`.
2. **No skip for one case.** `skip_if` skips a whole test; the original skips one class. Here all four classes use one backend, so the condition is the same.
3. **A case under a statement.** FORM.md says only "at module level". The runner took `DBMBackendTest` and its cases under `if has_fcntl:`. But it reads a case's call from the top-level statement, so two cases of one test under one `if` both get the first call. In a probe, the second case's computed expected value ran (`✗ second … expected '<object object at 0x…>'`); the same line at top level gives `! top_second refused`.
4. **`before` is offered and contradicted.** FORM.md leaves it out and makes a reset for some tests a fixture, but `cases.py` and `run.py`'s docstring offer `@before(fn)`.

## Surprises

- pytest 9.2 never calls the original's module `teardown()` (nose-style, removed in pytest 8). A run of the original left `test_51122160.db.db` and `.rw.lock` in `ORIGINAL_pytest/`; I removed them.
- The count line leaves out `skipped` when none is skipped, unlike FORM.md's `… skipped`.
