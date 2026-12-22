## Task

**Make an assert whose test is a tuple reach the tester as more than `passed`.**
File: `crates/assertion/src/lib.rs`

**Done when** purba runs `test_tup.py` below, and the run either prints CPython's `SyntaxWarning` for line 2 or does not print `test_tuple passed`.

## The claim that is false

`LANDSCAPE.md:18` says:

> **Honest outcome.** Green means a behaviour was checked, …

## What it actually does

Against `main` at `78232b7`, on the wheel that `mise run test:wheel` builds.

`test_tup.py`:

```python
def test_tuple():
    assert (1 == 2, "msg")
```

CPython itself warns that this assert checks nothing:

```
$ python -W always -c 'compile(open("test_tup.py").read(), "test_tup.py", "exec")'
test_tup.py:2: SyntaxWarning: assertion is always true, perhaps remove parentheses?
  assert (1 == 2, "msg")
```

purba prints no warning:

```
$ purba test_tup.py
test_tup.py::test_tuple passed
1 test: 1 passed
exit 0
```

Assertion rewrites `assert x` as `assert _purba_ran(i, x)` (`crates/assertion/src/lib.rs:63-64`).
CPython warns only when the test of an assert is a tuple, and the rewrite makes it a call, so the warning never fires.
purba keeps CPython's other compile warnings: an invalid escape and `is` with a literal still print.
`assert True` also prints `passed`. What differs here is that CPython warns the tester, and purba removes that warning.

## Where it came from

The `/improve` of 2026-11-06 found it, and reproduced it on `78232b7`.

Assisted-by: Claude:claude-opus-5-5
