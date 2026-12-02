# Skip a test

A skip switches a test off where it cannot run, such as on a platform or a version of Python that lacks what it needs.

```python
import sys

import purba


@purba.skip_if(sys.platform == "win32", "needs a POSIX pipe")
def test_pipe():
    assert 3 * 3 == 9
```

- Write `@purba.skip_if(<condition>, <reason>)` on the `def`, with `import purba` at the top of the file. It takes its two arguments by position.
- The condition and the reason run once, when the file loads. When the condition is `True`, the case does not run, and its line is `tests/test_x.py::test_pipe skipped: needs a POSIX pipe`.
- The condition is a `bool`. Any other value, such as `None` or a string, fails the load of the file, and each test of that file is blocked.
- A condition that is a literal, such as `True`, is a project error of the test, since it switches the test off everywhere.
- The reason is a `str` with text. It may come from a name or an f-string. Any other value, or a `str` that is empty, fails the load of the file, and each test of that file is blocked.
- A test may carry more than one `skip_if`. The top one whose condition is `True` gives the reason.
- A skip never fails a run, and counts as `skipped`: `3 cases: 2 passed, 1 skipped`. A run whose every case was skipped exits 2, since no case ran.
