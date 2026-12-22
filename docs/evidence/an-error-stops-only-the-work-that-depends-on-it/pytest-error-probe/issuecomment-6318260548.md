## The probe of pytest

pytest 9.0.3, in a fresh venv, on Linux. Each run passes `-q -p no:cacheprovider`.

`test_run.py`:

```python
def test_one():
    assert 1 == 1

def test_two():
    raise ValueError("boom")

def test_three():
    raise AssertionError("by hand")

def test_four():
    assert 1 == 2
```

`test_load.py`:

```python
raise ValueError("at import")

def test_x():
    assert True
```

| command | pytest prints | exit |
|---|---|---|
| `pytest test_run.py` | `FAILED test_run.py::test_two - ValueError: boom`, then `3 failed, 1 passed` | 1 |
| `pytest test_load.py test_run.py` | `ERROR test_load.py - ValueError: at import`, then `Interrupted: 1 error during collection` and `1 error`. No test of `test_run.py` runs | 2 |

Assisted-by: Claude:claude-opus-5-5
