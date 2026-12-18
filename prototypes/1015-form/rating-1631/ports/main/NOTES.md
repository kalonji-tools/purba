# Changes from the original

- **Dropped `import pytest`, and the marker `@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")` on both tests.**
  FORM.md refuses before the run "a decorator other than `@before`, `@skip` and `@skip_if`", and the task says the tests take no `pytest`.
  The port needs no replacement: "**The run keeps Python's default warning filters,** so a `DeprecationWarning` that the code under test gives does not show."
  The act cannot set a filter of its own: "**The act may not replace a hook that the runner sees a fault through:** … the warning filters (`warnings.simplefilter`, `filterwarnings`, a `catch_warnings` with a filter of its own, …)".

- **Dropped the run setting `filterwarnings = ["error"]` of `ORIGINAL/pyproject.toml`.**
  The same two rules apply: the run keeps Python's default filters, and the act may not replace them.
  Loss: in the original, any other warning during the test failed the test.
  In the port, "Python prints a warning that the test does not expect on stderr, above the lines of its case, and the case keeps its outcome."

- **The `runner` fixture moved from `conftest.py` into the test module, as the plain function `runner()`. The tests take it as `runner=use(runner)`.**
  FORM.md: "**Share a setup through a fixture: the default of an input, `use(factory)`.** The runner calls each factory once in each case."
  One call in each case is what `scope="function"` gave. `@pytest.fixture` goes by the decorator rule of the first bullet.
  The test module now imports `use` from `cases`, and `CliRunner` from `click.testing`, which `conftest.py` imported before.

- **The fixture's parameter `request` is dropped.**
  FORM.md: "each parameter of a factory has a default", and the runner refuses before the run "a factory parameter with no default".
  The original fixture never read `request`.

- **pytest's built-in fixture `tmp_path` became a fixture of the module: `def tmp_path(): return Path(tempfile.mkdtemp())`.**
  The form has no built-in fixture for a temporary path. FORM.md: "**Each case has a temporary directory of its own.** `TMPDIR` and `tempfile` point into it, and the runner removes it after the case."
  `mkdtemp()` makes a new, empty directory inside the case's directory, as `tmp_path` gives each test a new, empty directory. The value stays a `pathlib.Path`, as in pytest.

- **Each `assert os.path.exists(d)` became `assert os.path.exists(d) is True`** (in `test_isolated_runner`, `assert existed is True`: see the next bullet).
  FORM.md: "Any other assert is refused: a bare `assert x`, a chained comparison (`0 < x < 9`), and any other call (`assert any(…)`)."
  The runner refused the earlier text: `line 19: a check compares a reading with the value you expect, with one operator: …`.
  `os.path.exists` returns a `bool`, so `is True` holds when the bare assert held, and only then.
  `assert not os.path.exists(d)` is kept as it was: "`assert not reading` holds when the reading is empty or false."

- **`test_isolated_runner`: the check under the `with` moved out of it.** The act reads `existed = os.path.exists(d)` under the `with`, and `assert existed is True` follows the `with`.
  FORM.md allows a check under a `with` ("Checks at its end read under it; checks after it read once it is undone"), but the runner failed that text:

  ```
  ✗ test_isolated_runner › act   tests/click/test_testing.py:20
      what      the act raised FileNotFoundError: [Errno 2] No such file or directory
                at tests/click/test_testing.py:22  assert os.path.exists(d) is True
  ⊘ test_isolated_runner › not os.path.exists(d)   blocked: the act did not end as the test says
  ```

  The cause is the rule "each check after the first is also read alone". run.py reads a later check alone in a fork: "Each fork runs the rest of the test and reads only its own check".
  The fork for the second check runs the undo of the `with`, and click's undo calls `shutil.rmtree(d)`. The fork shares the filesystem, so `d` is gone before the first check reads in place.
  With `FORM_ALONE=off` (run.py: "off only to measure"), the same text passed, and both checks held.
  The fix follows FORM.md: "Call the code in the act, `wrapped = should_wrap(stream)`, and check `wrapped`."
  Finding about the form: when the undo of a `with` changes files, a check under the `with` and a later check after it cannot both stand. The fork that reads the later check alone breaks "Checks at its end read under it".
  `test_isolated_runner_custom_tempdir` keeps its check under the `with`: with `temp_dir=`, click's undo removes nothing.

- **`test_isolated_runner_custom_tempdir`: the last line, `os.rmdir(d)`, is dropped.**
  FORM.md: "**The act ends at the first check**, and only checks follow it."
  With the line kept, the runner refused the case (from a scratch copy): `an assert ran in the act at …:28: the act ends at the first check, and a function handed to the code may swallow an assert; …`, the same for line 30, and `no check ran: …`.
  The cleanup is not needed: `d` is inside the case's temporary directory, and "the runner removes it after the case."
  Loss: `os.rmdir(d)` raised when `d` was not an empty directory, so the original failed in that event. The port does not.

# Checker findings

None remain. `uvx pyright -p .` gives `0 errors, 0 warnings, 0 informations`, and `uvx ty check … tests` gives `All checks passed!`.
The port has no type annotations, like the original. The checkers take each input's type from its `use(…)` default.
