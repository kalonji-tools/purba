# Notes on the port

The earlier port runs on this build unchanged: its 20 cases pass. The copy whose name holds a space does not run, so the suite exits 4. One rule in `RERUN.md` is wrong, and four rules are unclear. Outputs are in `../scratch/out/`.

## Where the port differs from the original

- Each parametrize row is a test of its own: 20 tests for pytest's 20 cases. Rule: "no fixtures and no parametrize".
- The fixtures `writer` and `reset_logger` are helpers that `make_writer()` calls. The reset after the test is dropped: each test runs in its own process.
- `pytest.raises(E)` becomes `raised(...)` and `assert isinstance(error, E)`. Rule: `[foreign-framework]`.
- `match=` becomes `assert re.search(pattern, str(error)) is not None`. Rule: one operator, literal expected value.
- A call that does not raise fails in pytest. purba blocks it (out/13): `[second-path] line 12 reaches line 7 of raised, which did not run`, exit 4, not 1.

## Rules missing, wrong or unclear

1. Wrong: `RERUN.md` says `@<file>` "does not combine with other terms". It does (out/12): `purba '@.purba/failed.q | tests'` ran 20 cases; `purba 'tests & @.purba/failed.q'` ran 1.
2. Unclear: exit codes 0 and 4 both match "every case passed, and a file has a project error". purba exits 4 (out/01): `20 cases: 20 passed; 1 project error`. This suite cannot exit 0 while the copy keeps its name.
3. Missing: `RERUN.md` does not say what a file's project error does to `.purba/failed.q`. The run prints no rerun line and removes the old file (out/11, last run).
4. Unclear: "letters" includes non-ASCII letters. `tests/test_add_option_formaté.py` ran its 20 cases (out/10).
5. Unclear: whether "one path" holds a function that the test defines and a library calls. An `if` in a loguru format callback that went one way only passed (out/13).

Held as written: reruns from the root and `tests/`, `.purba/.gitignore`, removal after a passing run, exit 3 for a missing `@` file or unwritable `.purba/`.

## Surprises

- A seeded failure in the space-named copy never shows (out/11 last run, out/15).
- `purba '@.purba/failed.q & !tests'` says `tests/test_add_option_format.py::test_format_message_field names no test; the query reaches 0 of 1 test files`. That id names a test, and there are two test files.
- `TESTS.md` names only a blocked case; a file's error counts as `1 project error`, and a blocked case counts twice: `1 blocked; 1 project error`.
