## Question

Which decorators may a test carry, and which part refuses the rest?

## What it does today

With the wheel built from `main` at `b82e8b6`:

```python
import functools


def keep(f):
    @functools.wraps(f)
    def wrapper():
        return f()
    return wrapper


@keep
def test_false():
    assert True
    return False


def test_rebound():
    assert True


test_rebound = keep(lambda: "x")
```

```
test_shapes.py::test_false passed
test_shapes.py::test_rebound unknown: no assert ran
```

Selection judges only a `def` with no decorator, and execution calls whatever the module binds to the name of the test.
In the 1,228 module-level tests of click and loguru, each decorator on a test belongs to the test runner, or is a name that the tester gave to one of its decorators.

## Where it came from

[A decorated test whose call returns a value prints passed](https://github.com/kalonji-tools/purba/issues/696), which asked execution to judge what a decorator's wrapper returns. This question replaces it.

Assisted-by: Claude:claude-opus-5-5
