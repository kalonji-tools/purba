# Mark a known failure

A known failure marks a test that shows a known gap in the code under test: a bug not yet fixed, or a feature not yet built.

```python
# purba: known_failure[parser #487]
def test_ambiguous():
    assert parse("1237 PM") == "12:37"
```

- Write `# purba: known_failure[<reason>]` on a line of its own, right above the `def`, or above its first decorator. No blank line separates them. The file imports nothing for it.
- The reason is the text between the brackets. A known failure with no reason is a project error of the test, and the test does not run.
- A test carries one known failure. Two are a project error of the test.
- A test takes one switch: a known failure or a skip (`SKIP_IF.md`). A test that carries both is a project error of the test, and it does not run.

## What a known failure shows

| the case | the line | exit |
|---|---|---|
| an expectation does not hold | `tests/test_x.py::test_ambiguous known failure: parser #487` | 0 |
| each expectation holds | `tests/test_x.py::test_ambiguous failed: a known failure passed, so remove its mark` | 1 |
| the test raises | `tests/test_x.py::test_ambiguous raised: ValueError: …` | 4 |

A known failure is strict. Once the bug is fixed, the case fails until the tester removes the mark. A case that raises stays `raised`.
A known failure never fails a run, and counts as a case that ran: `3 cases: 2 passed, 1 known failure`.
