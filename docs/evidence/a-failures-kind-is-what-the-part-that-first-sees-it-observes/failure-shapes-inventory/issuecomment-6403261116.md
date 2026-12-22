## The inventory of failure shapes on `main` at `efb4c9c`

A subagent read every error path in `crates/`, built the wheel from `efb4c9c`, installed it in a new venv as `mise run test:wheel` does, and ran each shape below.
I ran rows 6b, 7b, 7c, 7g, 17c, 26 and 31 again with the same wheel, and each one held.
Row 26 needs one correction: plain CPython also passes `assert (1 == 2, "message")`, so purba loses only CPython's `SyntaxWarning`.

Three rows break a promise purba already makes, and are filed:
[A bare assert gives a NameError, where CPython gives a SyntaxError](https://github.com/kalonji-tools/purba/issues/649) (row 7c),
[A deeply nested expression crashes purba with no output, where CPython gives a MemoryError](https://github.com/kalonji-tools/purba/issues/650) (row 7g), and
[A run with stdout closed prints nothing and exits 0](https://github.com/kalonji-tools/purba/issues/651) (row 17c).

The kind column is a judgment, made before this map defines any kind: **O** a test's outcome, including an error that the test's own code caused; **D** a diagnostic about the tester's project, request or environment; **P** an error inside purba.

### Where two kinds share one exit code or one printed form

```
 exit   what the tester sees              what it hides
 ────   ───────────────────────────       ──────────────────────────────────────────────
  0     passed, or nothing at all         a clean run; a closed stdout (17c); posix._exit
                                          after a failure (14b); a thread's exception (35)
  1     failed: assert …                  a failed assert; a purba defect (6b)
  2     unknown, or "0 tests"             a test that checked nothing; a syntax error that
                                          hid every test (7b); async and generator tests
  3     purba: …                          a usage error; a file CPython reads (6); a panic
  4     <test> error: <Type>: <msg>       a test that raised; a module that raised on
                                          import; a syntax error at load; a purba defect
                                          (7c, 31)
 139    nothing                           a test that segfaults (20); purba's own stack
                                          overflow (7g)
```

### Error paths in the code

| path | file:line | becomes |
|---|---|---|
| `command::Error::Usage` | `crates/command/src/lib.rs:15`, raised :56 | stderr `purba: usage: purba <path to one .py file>`, exit 3 |
| `command::Error::Read(PathBuf, io::Error)` | `crates/command/src/lib.rs:17`, raised :65 | stderr `purba: cannot read <path>: <io error>`, exit 3 |
| `command::Error::Write(io::Error)` | `crates/command/src/lib.rs:19`, raised :43 | stderr `purba: cannot write to stdout: <io error>`, exit 3 |
| syntax errors kept in the tree | `crates/parsing/src/lib.rs:51` | no error here; CPython's `compile()` raises at load |
| `sys.argv` cannot be read | `crates/purba/src/lib.rs:25-31` | stderr `purba: <PyErr>`, exit 3 |
| a panic | `crates/purba/src/lib.rs:33`, :37 | the panic hook's text on stderr, exit 3 |
| `execution::Error(String)` | `crates/execution/src/lib.rs:75` | `<test> error: <text>`, exit 4 when no test failed |
| a module that failed to load, for each later test | `crates/execution/src/lib.rs:199-201` | `<path> did not load` |
| a call that raised | `crates/execution/src/lib.rs:217` | `str(PyErr)`, for any `BaseException` |
| a call to `os._exit` | `crates/execution/src/lib.rs:184-186` | `ExitInsideATest: os._exit(<n>)` |
| the exit code from the tally | `crates/reporting/src/lib.rs:63-73` | 1 before 4 before 2 before 0 |

### Each shape

| # | shape | stdout or stderr (exact) | exit | kind | a repo test covers it |
|---|---|---|---|---|---|
| 1 | no argument | `purba: usage: purba <path to one .py file>` | 3 | D | bats, and `any_other_arguments_are_the_usage_error` |
| 2 | two arguments, a path not ending in `.py`, `--help` | the usage line | 3 | D | `any_other_arguments_are_the_usage_error` |
| 4 | a path that does not exist | `purba: cannot read missing.py: No such file or directory (os error 2)` | 3 | D | `a_module_that_cannot_be_read_is_the_read_error` |
| 5 | a directory `adir` | the usage line, not "is a directory" | 3 | D | none |
| 5b | a directory `adir_named.py` | `purba: cannot read adir_named.py: Is a directory (os error 21)` | 3 | D | none |
| 5c | no read permission | `purba: cannot read test_noperm.py: Permission denied (os error 13)` | 3 | D | none |
| 6 | `coding: latin-1` and a Latin-1 byte | `purba: cannot read test_latin1.py: stream did not contain valid UTF-8` | 3 | P: CPython reads it | none |
| 6b | `coding: latin-1`, and the bytes are UTF-8 `é` | `…::test_x failed: assert len(s) == 2` | 1 | P as O: CPython passes it | none |
| 7 | a syntax error, a test still selected | `…::test_one error: SyntaxError: invalid syntax (test_syntax.py, line 1)` and `…::test_two error: test_syntax.py did not load` | 4 | D | none end to end |
| 7b | a syntax error, no test selected (`x = (`) | `0 tests: 0 passed, 0 failed, 0 unknown, 0 errors` | 2 | D, lost | none |
| 7c | a bare `assert` | `…::test_a error: NameError: name 'assert_purba_ran' is not defined` | 4 | P | none |
| 7d | a NUL byte; a U+FEFF mid-file; 10,000 nested unary minus | `SyntaxError: source code string cannot contain null bytes`; `SyntaxError: invalid non-printable character U+FEFF …`; `MemoryError: Parser stack overflowed …` | 4 | D | none |
| 7g | 100,000 nested unary minus | nothing; the shell prints `Segmentation fault` | 139 | P | none |
| 8 | a module that raises on import | `…::test_one error: ValueError: x` and `…::test_two error: … did not load` | 4 | D | `a_module_that_fails_to_load_runs_its_body_once` |
| 9 | `sys.exit(3)` at import | `…::test_one error: SystemExit: 3` | 4 | D | none |
| 10 | `os._exit(5)` at import | `…::test_one error: ExitInsideATest: os._exit(5)` | 4 | D | none |
| 11 | a test raises `ValueError` | `…::test_x error: ValueError: boom` | 4 | O | `another_exception_is_an_error` |
| 12 | a test raises `AssertionError` by hand | `…::test_x error: AssertionError: direct` | 4 | O | `an_assertion_error_before_any_assert_is_an_error` |
| 12c | a failed assert caught, then `raise AssertionError` | `…::test_x failed: assert 1 == 2` | 1 | O, and the assert it names did not end the test | none |
| 13 | a test calls `sys.exit(0)`, or raises `SystemExit` | `…::test_x error: SystemExit: 0` | 4 | O | none |
| 14 | `os._exit(0)` after a failed test | `…::test_x error: ExitInsideATest: os._exit(0)` | 1 | O | `a_call_to_os_exit_gives_an_error_however_the_test_makes_it` |
| 14b | `posix._exit(0)` after a failed test | nothing | 0 | O, lost; the exit-code record names it under Downside | none |
| 15 | a test raises `KeyboardInterrupt` | `…::test_x error: KeyboardInterrupt:` | 4 | O | none |
| 17 | stdout full, or a closed pipe | `purba: cannot write to stdout: No space left on device (os error 28)` / `… Broken pipe (os error 32)` | 3 | D | `a_writer_that_refuses_is_the_write_error` |
| 17c | stdout closed, `>&-` | nothing | 0 | D, lost | none |
| 17d | a test closes file descriptor 1, then fails | nothing | 1 | D or P, lost | none |
| 17e | stderr closed, and a usage error | nothing | 3 | D, silent | none |
| 18 | Ctrl-C during a test | `…::test_sleep error: KeyboardInterrupt:`, and the next test runs | 4 | D, printed as row 15 | none |
| 18b | SIGINT while the report is written | the report, then a Python traceback that ends in `KeyboardInterrupt` | 130 | D | none |
| 19 | SIGTERM | nothing | 143 | D | none |
| 20 | a test segfaults after a failed test | nothing; the earlier line is lost | 139 | O, never reported | none |
| 21 | `def test_x(value)` | `…::test_x error: TypeError: test_x() missing 1 required positional argument: 'value'` | 4 | D or P: no fixtures yet | none |
| 22 | an `async def` or generator test | `…::test_x unknown: no assert ran`, and for async a `RuntimeWarning` on stderr | 2 | D, printed as an outcome | none |
| 24 | `test_x = 5`, or `del test_x` | `TypeError: 'int' object is not callable` / `AttributeError: module … has no attribute 'test_x'` | 4 | D | none |
| 25 | an empty module, or tests only in a class | `0 tests: 0 passed, 0 failed, 0 unknown, 0 errors` | 2 | D | `a_module_with_no_test_exits_2` |
| 26 | `assert (1 == 2, "message")` | `…::test_x passed` | 0 | D: CPython passes it too, and warns | none |
| 27 | an exception whose `__str__` raises | `…::test_x error: Bad: <exception str() failed>` | 4 | O, the reason lost | none |
| 29 | a test calls `_purba_ran(0, True)` with no assert | `…::test_x passed` | 0 | P: a forged pass | none |
| 29b | `_purba_ran(7, True)` | `…::test_x error: IndexError: _purba_ran(7): the module has 1 asserts` | 4 | P | `a_mark_with_no_assert_raises` |
| 30 | infinite recursion | `…::test_x error: RecursionError: maximum recursion depth exceeded` | 4 | O | none |
| 31 | a module named `builtins.py` | `builtins.py::test_x error: AttributeError: module 'builtins' has no attribute 'compile'` | 4 | P: [the loaded-module record](https://github.com/kalonji-tools/purba/blob/efb4c9c/docs/decisions/a-loaded-module-joins-sys-modules-under-its-files-name.md#decision-outcome) puts it in `sys.modules["builtins"]` | none |
| 33 | a `sitecustomize.py` that deletes `os._exit` | `thread '<unnamed>' … panicked at crates/execution/src/lib.rs:168:30:`, with no `purba:` | 3 | P | none |
| 34 | a path that is not UTF-8 | `purba: UnicodeEncodeError: 'utf-8' codec can't encode character '\udcff' …` | 3 | P: a limit | none |
| 35 | a thread inside the test raises | `…::test_x passed`, and Python's traceback on stderr | 0 | D or O | none |
| 36 | a test prints, with stdout a pipe | the report first, then the test's output | 0 | not a failure; the order is wrong | none |

Read, not run: a test that hangs (no timeout), a thread that calls `os._exit` after its test returned, SIGINT while Rust parses, and a panic from the slicing in assertion's rewrite.

Assisted-by: Claude:claude-opus-5-5
