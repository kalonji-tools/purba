# How purba finds and runs a test

purba is a test runner for Python. It reads each test file as text first, then runs each test in a process of its own.

## The root

purba walks up from the working folder to the first `pyproject.toml` that holds `[tool.purba]`. The folder of that file is the root. An empty table is enough. Each test's id starts at the root, such as `tests/test_a.py::test_add`.

## A test file

A file whose name matches `test_*.py`, anywhere under the root. purba skips a file or folder whose name starts with `.`, and each file or folder that a `.gitignore` of the project ignores.

An id holds the letters and digits of any alphabet, `_`, `-`, `.`, `/`, `:`, `[` and `]`. A test file whose path from the root holds any other character, such as a space, does not run. purba reports the file as a project error, and the other files run:

```text
tests/test_a b.py project error: [unnamed-path] the path holds " ", which an id cannot hold; rename the file
```

purba imports a test file with no parent package, so a relative import fails, and blocks each test of the file: "tests/test_a.py project error: ImportError: attempted relative import with no known parent package". Keep a helper in the test file that uses it.

## A test

A function at the top level of a test file whose name starts with `test`, such as `test_format` or `testformat`. purba calls it with no arguments.

- A function with a parameter that has no default is not called. purba reports it as a project error: "the parameter writer has no default, and purba cannot see which fixture builds it". purba has no fixtures and no parametrize, so build each value inside the test, or in a helper that the test calls.
- A method of a class is not called: "purba cannot call a method of a class".
- A decorator is refused: "[foreign-decorator] the decorator functools.cache is not purba's, and purba cannot see what it does".
- A test file that imports another test framework, such as pytest, is refused, and each of its tests gets: "[foreign-framework] line 2 imports pytest, and a test module imports no other test framework".
- Each test is one case, under its own name.
- A function whose name does not start with `test` is a helper. purba never calls it as a test.
- A function whose first word is one edit from `test`, such as `tset_sub`, is a project error: "tests/test_a.py::tset_sub project error: [name-near] tset_sub is not a test, and its name is near the prefix test".

## An expectation

purba gives a case its outcome from the asserts at the end of the test's body. Those asserts are its expectations.

- The expectations come last. Only other expectations may follow one. An assert followed by more code, also one inside a loop, is refused: "[assert-before-expectation] line 24: an assert ran in the act; one test checks one state; check this state in a test of its own".
- An expectation may also close the body of a `with` that comes just before the last asserts.
- An expectation compares two values by one operator, and its expected value is a literal: `assert writer.read() == "a\n"`, `assert len(lines) > 1`. An expected value that is a name or a call is refused: `assert type(error) is TypeError` gives "[computed-expected] line 10 computes TypeError, and an expected value is a literal". Write `assert isinstance(error, TypeError)`.
- Or it takes one of four forms: `assert not x`, `assert isinstance(x, T)`, `assert x.startswith(y)`, `assert x.endswith(y)`.
- Or it checks each item of an `all()` or an `any()` by one of these.
- Anything else is refused: "[not-one-comparison] line 37 is not one comparison, and an expectation compares a reading by one operator, or reads not x, isinstance(x, T), x.startswith(y) or x.endswith(y)". Write `assert ready is True`, not `assert ready`.
- The lines before the first expectation take one path. An `if` there that goes one way only is refused, even when its body runs: "[second-path] line 8 went one way only, and the lines before the first expectation take one path". An `if` in a loop that goes both ways passes. A helper that they call is held to the same rule while the test runs: an `if` in it, or a line of it that did not run, is refused: "[second-path] line 8 reaches line 4 of helper, which did not run, and the lines before the first expectation take one path".
- A test with no expectation is refused: "[no-expectation] no expectation stated".

## A process that purba forks

purba runs each test in a process that it forks from a process that loaded the test's module. When the test reaches its first expectation, purba forks one more process for each later expectation, which reads that expectation alone. A reading alone that differs from the reading in order is a project error: "[readings-differ] assert seen == [1] holds after the expectations before it, and not when read alone".

purba waits for each process that it forks. A test or a module that waits for any child, such as `os.waitpid(-1, 0)` in a hook of `os.register_at_fork`, can take one of them first. The case then has no outcome, and purba reports a project error:

```text
tests/test_a.py::test_sum project error: [reaped] a wait in the test or its module took the process that purba forked to read assert total == 6 alone; leave purba's children unwaited
tests/test_b.py::test_join project error: [reaped] a wait in the test or its module took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
```

## A run

```sh
purba [<query>]
```

With no query, purba runs every test file under the root, from any folder under it. A query names the tests of the run in one argument; quote it in the shell:

| term | names |
|---|---|
| `tests` | each test under the folder `tests` |
| `tests/test_a.py` | each test of that file |
| `tests/test_a.py::test_add` | that test |
| `name(add)` | each test whose name holds `add` |
| `path(tests/**/test_db_*.py)` | each test of a file that the glob matches |

`!` negates a term, `&` takes both, `|` takes either, and parentheses group: `purba 'tests & !name(slow)'`. A path starts at the root, not at the working folder: from `tests/`, write `purba tests/deep`, not `purba deep`. A term that names nothing is refused, and the error names the nearest test or folder. purba takes no option: `purba --help` is read as a query, which names nothing. Two arguments are refused: "usage: purba [<query>]".

Each case prints one line: `passed`, `failed`, `raised: <exception>`, or `project error: <why>`. A failed case prints the assert, the expected value and the reading. A line near the end counts the cases. It calls a case with a project error "blocked", since it has no outcome.

A test whose body reads a private name gets a line under its outcome; a helper that reads one gets none: `⚠ line 5 reads the private name _CONSTANTS`. It changes no count and no exit code.

| exit code | meaning |
|---|---|
| 0 | at least one case ran, every case passed, and purba found no project error |
| 1 | a case failed |
| 2 | no case ran |
| 3 | the command was wrong, such as a term that names nothing |
| 4 | a case raised, or purba found a project error, and no case failed |

A line on stderr that starts with `purba:` is a message from purba itself, such as `purba: invocation error: --help names no test; the nearest is tests`.

`RERUN.md` says how to run the failures again.
