## Task

**A test module keeps its asserts under `-O`, and each run under `-O` warns, as its first line, that the asserts of every other module do not run.**
Files: `crates/assertion/src/lib.rs`, `crates/purba/src/lib.rs`, `tests/optimize.bats`

[What does purba print when Python strips every assert?](https://github.com/kalonji-tools/purba/issues/683#issuecomment-6915316724) decides it.

- **`load` compiles the test module with `optimize=0`.** Under `python -O`, `-OO` or `PYTHONOPTIMIZE`, the test module keeps each assert, each docstring and `__debug__` as `True`, and its code is the code of a plain run. A module that the test imports follows the interpreter.
- **`_main` writes the warning to stderr before command runs, when `sys.flags.optimize` is above 0:** `purba: warning: Python runs with -O, so an assert outside a test module does not run`. It writes it on each run under `-O`, so it comes before a usage error, a module that purba cannot read, and a run with no test, as well as before the line of the first case.
- **A warning is not an error, so it has no kind, and the exit code stays as the run sets it.**
- **`tests/optimize.bats` tests the change on the installed wheel.** It runs under `PYTHONOPTIMIZE=1` a helper of the test module that asserts, a test that reads `__debug__` and a helper of another module that asserts, and under `PYTHONOPTIMIZE=2` a test that reads a docstring of its module. Each case matches the exit code, stdout and stderr. A plain run checks that stderr stays empty. The other bats files stay as they are.

`test_helper.py`:

```python
def check(x):
    assert x == 2
    return x

def test_helper():
    got = check(1 + 2)
    assert got == 3
```

Today, with the wheel built from `main` at `680e274`, stderr and stdout as written:

```text
$ PYTHONOPTIMIZE=1 purba test_helper.py; echo "exit $?"
test_helper.py::test_helper passed
1 case: 1 passed
exit 0

$ PYTHONOPTIMIZE=1 purba missing.py; echo "exit $?"
purba: invocation error: cannot read missing.py: No such file or directory (os error 2)
exit 3
```

After, as [the prototype](https://github.com/kalonji-tools/purba/tree/0064f4fb8cf61b97d5814ea96b7d74ed777c7642/prototypes/1027-optimize) printed it:

```text
$ PYTHONOPTIMIZE=1 purba test_helper.py; echo "exit $?"
purba: warning: Python runs with -O, so an assert outside a test module does not run
test_helper.py::test_helper project error: line 6 reaches line 2 of check, which asserts before the first expectation, and only an expectation asserts
1 case: 1 blocked; 1 project error
exit 4

$ PYTHONOPTIMIZE=1 purba missing.py; echo "exit $?"
purba: warning: Python runs with -O, so an assert outside a test module does not run
purba: invocation error: cannot read missing.py: No such file or directory (os error 2)
exit 3
```

### Measured

[The prototype](https://github.com/kalonji-tools/purba/tree/0064f4fb8cf61b97d5814ea96b7d74ed777c7642/prototypes/1027-optimize) built one wheel from `main` at `680e274` with the change, and ran it on CPython 3.12.14.

- **pytest 9.2.0 under `-O` warns on each run, also for a path that does not exist and a module that does not parse.** It prints the warning in its summary at the end.
- **`tests/optimize.bats` goes red when `optimize=0` is reverted (3 of 5) and when the warning is dropped (4 of 5).** It runs in 1 s.
- **With the warning dropped, the other 110 bats tests pass under `PYTHONOPTIMIZE=1`,** so `optimize=0` breaks no other test. With the warning written, 82 of the 114 are red under `-O`, because they match stderr whole or as empty.

### What it leaves

- **The warning prints above an error that stops the run, and above a run with no test.** No assert runs there.
- **An integrator that runs purba under `-O` and reads stderr as empty sees one line more.**

## Records

The pull request writes the record that it makes true, and rewrites each older record where the two meet, at least these:

| file | change |
|---|---|
| a new record, such as `a-test-module-keeps-its-asserts-under-o` | `optimize=0` for the test module; the warning, with no kind and no change to the exit code |
| `a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test` | under `-O`, the warning comes before the line of an invocation error on stderr |
| `purba-runs-inside-the-testers-interpreter` | one line that links the new record: the test module does not follow the interpreter's `-O` |

**Done when** `purba` under `PYTHONOPTIMIZE=1` runs `test_helper.py` and `missing.py` above, prints the lines After shows, and exits 4 and 3; and `mise run test` exits zero.

## Where it came from

[What does purba print when Python strips every assert?](https://github.com/kalonji-tools/purba/issues/683#issuecomment-6915316724) on 2026-11-16, and one round of its spec on the same day, which [the prototype](https://github.com/kalonji-tools/purba/tree/0064f4fb8cf61b97d5814ea96b7d74ed777c7642/prototypes/1027-optimize) measured.

Assisted-by: Claude:claude-opus-5-5
