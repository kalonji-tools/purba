## Resolved

**A test module keeps its asserts under `-O`, so `-O` hides no refusal, and a run under `-O` warns that the asserts of every other module do not run.**
purba compiles the test module with `optimize=0`. A module that the test imports follows the tester's interpreter, as [purba runs inside the tester's interpreter](https://github.com/kalonji-tools/purba/blob/f0c787f/docs/decisions/purba-runs-inside-the-testers-interpreter.md#decision-outcome) holds.

```text
 UNDER -O                         main today        decided
 test module: expectation         reading           reading
 test module: any other assert    gone              kept, refused as in a plain run
 test module: __debug__           False             True
 a module that the test imports   asserts gone      asserts gone
 the screen                       no line           purba: warning: Python runs with -O, …
 the exit code                    0 for a refusal   as a plain run gives it
```

### Decide

1. **A run under `-O` has no failure of its own.** The test module runs as in a plain run, so each refusal and each check of an assert in it holds. The run prints one warning before the line of its first case: `purba: warning: Python runs with -O, so an assert outside a test module does not run`. A warning is not an error, so it has no kind, and the exit code stays as the cases set it.
2. **purba passes `optimize=0` to `compile()`.** The landscape says that no switch turns strictness off, and `-O` on `main` is one. The code of the test module under `-O` is then the code of a plain run, so execution's scan of its branches sees what it sees today.
3. **[Keep the asserts of a test module under -O, and warn that the others do not run](https://github.com/kalonji-tools/purba/issues/1027) builds both.** It blocks [Which cases does a test of the installed purba send to show its strictness, and what does the tester see for each?](https://github.com/kalonji-tools/purba/issues/1017).

### Measured

[The prototype](https://github.com/kalonji-tools/purba/tree/161ba655281518d182827c950b3c466b6a9ccd8f/prototypes/683-optimize) built two wheels in one worktree, from `main` at f0c787f and with the change, and ran each probe on CPython 3.12.14, plainly and under `PYTHONOPTIMIZE=1`.

| probe | plain | `main`, `-O` | `optimize=0`, `-O` |
|---|---|---|---|
| a helper in the test module asserts | refused | passed | refused |
| a `@contextmanager` in the test module asserts | refused | passed | refused |
| an expectation fails | failed | failed | failed |
| a bare `assert got` | refused | refused | refused |
| the code under test asserts | raised | passed | passed |
| a helper in another module asserts | raised | passed | passed |
| `got = __debug__` against `True` | passed | failed | passed |
| the test hands `__debug__` to the code under test | failed | passed | failed |
| a docstring of the test module, under `PYTHONOPTIMIZE=2` | passed | failed | passed |

`mise run test:wheel` passed 107 of 107 tests with the change, both plainly and under `PYTHONOPTIMIZE=1`. `main` under `PYTHONOPTIMIZE=1` failed 9, six of them tests of a refusal. Under `-O`, `optimize=0` compiled each probe to the same bytecode as a plain run, and the interpreter's own level did not.

pytest 9.2.0 under `-O` keeps the asserts of a test module and warns: `PytestConfigWarning: assertions not in test modules or plugins will be ignored because assert statements are not executed by the underlying Python interpreter (are you using python -O?)`. Its test module reads `__debug__` as `False`.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| the asserts of a test module under `-O` | follow the interpreter (`main`), and `optimize=0` | `optimize=0` | this issue's Decide item 2, and the code of `main` |
| what a run under `-O` prints | no line (`main`), and a warning | a warning, with the exit code unchanged | this issue's Decide item 1, and the code of `main` |

### What it leaves

- **`__debug__` reads `True` in the test module under `-O`, and `False` in the code under test.** A test that hands `__debug__` to the code under test fails where the code passes, and a test that reads `__debug__` itself passes against `True`. No test file named `test_*.py` or `*_test.py` in the 9 pinned suites of [the cost of the rules](https://github.com/kalonji-tools/purba/tree/8e712dbffa95985777551b4d9d5c743083c8ba29/prototypes/1015-rules-cost) reads `__debug__`: 0 of 189.
- **A helper in another module loses its asserts under `-O`.** Its assert gives `raised` in a plain run, and the case passes under `-O`. The warning names it, and no rule refuses it.

Assisted-by: Claude:claude-opus-5-5
