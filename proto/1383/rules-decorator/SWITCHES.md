# A known failure, and a skip

A known failure marks a test that shows a known gap in the code under test: a bug not yet fixed, or a feature not yet built. A skip switches a test off where it cannot run.

## Mark a known failure

```python
import purba


@purba.known_failure("parser #487")
def test_ambiguous():
    assert parse("1237 PM") == "12:37"
```

- Write `@purba.known_failure("<reason>")` on the `def`, with `import purba` at the top of the file.
- The reason is text that is not empty. A known failure with no reason is a project error of the test, and the test does not run.
- The reason is a string literal: a name or an f-string is a project error.
- A test carries one known failure.

## What a known failure shows

| the case | the line | exit |
|---|---|---|
| an expectation does not hold | `tests/test_x.py::test_ambiguous known failure: parser #487` | 0 |
| each expectation holds | `tests/test_x.py::test_ambiguous failed: a known failure passed, so remove its mark` | 1 |
| the test raises | `tests/test_x.py::test_ambiguous raised: ValueError: …` | 4 |

A known failure is strict. Once the bug is fixed, the case fails until the tester removes the mark. A case that raises stays `raised`: a known failure covers an expectation that does not hold, not a raise.
A known failure never fails a run, and counts as a case that ran: `3 cases: 2 passed, 1 known failure`.

## Skip a test

```python
import sys

import purba


@purba.skip_if(sys.platform == "win32", "needs a POSIX pipe")
def test_pipe():
    assert 3 * 3 == 9
```

- `@purba.skip_if(<condition>, "<reason>")` sits on the `def`. The condition runs once, when the file loads. When it is true, the case does not run, and its line is `skipped: needs a POSIX pipe`.
- The reason is a string literal that is not empty. A condition that is a literal, such as `True`, is a project error, since it switches the test off everywhere.
- A skip never fails a run. A run whose every case was skipped exits 2, since no case ran.

## One switch on a test

A test takes one switch: a known failure or a skip. A test that carries both is a project error of the test, and it does not run.
