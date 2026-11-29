# Port notes

`purba` from `port/`: `22 cases: 22 passed`, exit 0. `test_add_option_format.py` is unchanged.

## Where the port differs

- **Classes and `skipif`** become functions (TESTS.md, "A test"). The `skipif` by system becomes `[tool.purba.platform]` (PLATFORM.md).
- **The `skipif` on a `/sys` path** is dropped. purba has no skip for each test.
- **`cpu_online`**: the `if "-" in value` goes, and `[1]` becomes `[-1]` ([second-path]). With one CPU (`0`), the port checks `cpu_count() == 1`, and the original checked nothing.
- **Expected values** become literals ([computed-expected]): `a == b` becomes `a - b == 0`, `a <= b` becomes `b - a >= 0`. A failure prints only the difference.
- **`test_osx.py`** holds `sh` and `sysctl`, and `__init__.py` is gone. The import failed: `ImportError: attempted relative import with no known parent package`. The helper's branches were refused: `line 42 reaches line 25 of sh, which did not run`. So `check=True` replaces the returncode check (stderr is lost), `removesuffix` replaces `endswith`, and `int()` replaces the `try`. A run on Linux with a fake `sysctl` passed these checks.

## Rules missing, wrong or unclear

1. TESTS.md does not say how a test file is imported. It has no package, and `sys.path` holds neither the root nor `tests/`.
2. TESTS.md says an `if` "is refused, whichever way it goes". Wrong: an `if` that went both ways in a loop passed. A comprehension filter or an `or` that goes one way is refused (`line 5 went one way only`), so `cpu_num` depends on the data.
3. A private name in a helper gives no warning. In a test body: `⚠ line 9 reads the private name _logger`.
4. PLATFORM.md promises `0 cases`, exit 2, for a query of left-out files. A path does that. `name(total)` gives `names no test; the nearest name is test_format_level_twice`, exit 3.
5. On Linux, a `macos` query that does not parse is not refused (exit 0). Nothing here checks the port's `macos` key.
6. An assert as the last line of an `if` gives `an assert ran in the act`, but no code follows it.
7. An unwritable `.purba/` exits 3 (RERUN.md), which TESTS.md defines as "the command was wrong". The failure's exit 1 is lost.

The other RERUN.md rules held, from the root and from `tests/`.

## Surprises

- Static project errors print first, not in file order.
- The installed psutil has no `memory_physical`.
