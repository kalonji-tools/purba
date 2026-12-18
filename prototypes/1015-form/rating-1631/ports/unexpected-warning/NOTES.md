# Changes from the original

- **`import pytest` and both `@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")` marks are gone. Each test now has `# purba: suppress[unexpected-warning] <reason>` above its `def`.**
  FORM.md L228: "Every warning shows, a `DeprecationWarning` too. A warning that the test does not expect is a project error of its case, `[unexpected-warning]`". FORM.md L236 refuses "a decorator other than `@before`, `@skip` and `@skip_if`", and L230 forbids the act to replace "the warning filters". FORM.md L218 gives the form: "A suppression is one comment: `# purba: suppress[<name>] <reason>`".
  The runner's line for the draft without it: ``project error: [unexpected-warning] line 24 gave DeprecationWarning: 'isolated_filesystem' is deprecated … and a test expects a warning by `warns` `` / `a test can suppress it above its def:`.
  Why not `warns`: the warning comes when the `with runner.isolated_filesystem()` starts, so a `warns` must hold that `with`. The runner refused that: ``line 16 holds a `with` inside a loop or another block: a setup wraps statements of the act itself``. A `warns` also adds a check of the warning, and the original does not check it.
  Scope difference: the suppression covers every warning of the test. The original ignores only messages that start with `'isolated_filesystem'`, and click's `filterwarnings = ["error"]` fails the test on any other warning. The report still names each suppressed warning on a `⚠ suppressed` line. Also, FORM.md L221: "A suppression that suppresses nothing is a project error". So the port needs the warning to come, but the original passes without it.

- **The conftest fixture `runner(request)` is now the default `runner=use(CliRunner)`.**
  FORM.md L125: "Share a setup through a fixture: the default of an input, `use(factory)`." `CliRunner` is the factory itself, because each parameter of its `__init__` has a default (FORM.md L126: "each parameter of a factory has a default"). The unused `request` parameter is gone.

- **pytest's built-in `tmp_path` is now a fixture of the test module, `tmp_path()`, which returns `Path(tempfile.mkdtemp())`. The test takes it as `tmp_path=use(tmp_path)`.**
  FORM.md L125, as above, and L199: "Each case has a temporary directory of its own. `TMPDIR` and `tempfile` point into it, and the runner removes it after the case." So the directory is new and empty for each case, as pytest's is for each test.

- **Each bare `assert os.path.exists(d)` now compares with `is True`: both checks of `test_isolated_runner_custom_tempdir`, and the first check of `test_isolated_runner` (the next bullet moves that one).**
  FORM.md L28: "Any other assert is refused: a bare `assert x`, a chained comparison (`0 < x < 9`), and any other call (`assert any(…)`)." The runner's line, for the first draft's line 16 in `test_isolated_runner`: `line 16: a check compares a reading with the value you expect, with one operator: …`. `assert not os.path.exists(d)` is a legal shape (FORM.md L25), so it did not change.

- **In `test_isolated_runner`, the check inside the `with` is now a reading in the act, `existed = os.path.exists(d)`, and the check `assert existed is True` comes after the `with`.**
  The runner's line for `assert os.path.exists(d) is True` inside the `with`: `the act raised FileNotFoundError: [Errno 2] No such file or directory` / `at tests/click/test_testing.py:16  assert os.path.exists(d) is True`.
  The rule that applies is FORM.md L32: "each check after the first is also read alone". Before the first check reads, the runner forks to read the second check alone. That fork runs the rest of the test, so the `with` ends and `isolated_filesystem` deletes `d` on the disk that both processes share. Then the first check reads in the parent, and `d` is gone. With `FORM_ALONE=off` the same text passed. FORM.md L82 says "Checks at its end read under it", so no rule of the form forbids the original layout; the change works around the runner.
  `test_isolated_runner_custom_tempdir` keeps its check inside the `with`, because with `temp_dir` set, click does not delete `d` at the end.

- **In `test_isolated_runner_custom_tempdir`, the last line `os.rmdir(d)` is gone.**
  FORM.md L10: "The act ends at the first check, and only checks follow it." The runner's line for the draft with it: `an assert ran in the act at tests/click/test_testing.py:25: the act ends at the first check, …` (and the same for line 27), then `no check ran`. The runner removes `d` with the case's temporary directory (FORM.md L199). Lost: the original's `os.rmdir(d)` raises if `d` is not an empty directory; the port does not check that.

# Checker findings

- `uvx pyright -p .`: 0 errors, 0 warnings, 0 informations.
- `uvx ty check --python /tmp/claude-rating-1631-68dc11/.venv/bin/python tests`: All checks passed.
- No findings remain.
