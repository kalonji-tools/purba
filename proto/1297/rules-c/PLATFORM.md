# How a test file runs on one system only

`[tool.purba.platform]` in the `pyproject.toml` of the root holds a query for each system, under the key `linux` or `macos`. On Linux, purba reads `linux`; on macOS, `macos`. A run selects only the test files that both its own query and the query of its system name. A system with no key leaves no file out.

The query of a system names test files: by a path from the root, such as `tests/unix` or `tests/test_epoll.py`, or by `path(<glob>)`, with `!`, `&`, `|` and parentheses, as `TESTS.md` says:

```toml
[tool.purba.platform]
linux = "!path(tests/mac/**)"
macos = "!path(tests/linux/**)"
```

purba does not read a file that the query of its system leaves out, and its tests do not count. When the query of the run reaches such files, a line above the first case counts them:

```text
[tool.purba.platform] leaves out 1 file on linux
tests/test_a.py::test_add passed
tests/unix/test_u.py::test_unix passed
2 cases: 2 passed
```

A run whose query is a path to files that the system leaves out prints the line, then `0 cases`, and exits 2. A `name(…)` that names only tests of such files names nothing, and purba exits 3.

purba reads only the key of the system it runs on. When that query does not parse, purba refuses it as a typed query, and exits 3:

```text
purba: invocation error: column 19: expected )
```
