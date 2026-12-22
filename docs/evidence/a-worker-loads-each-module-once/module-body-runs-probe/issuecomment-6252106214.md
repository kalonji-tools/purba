## Probe: how often pytest runs a test module's body

pytest runs the body of a test module once for all of its tests. A loader that runs the body again for each test can give a different outcome.

The module counts each run of its body in `builtins`, and its third test passes only when the body ran once:

```python
import builtins
builtins.__dict__.setdefault("_n", 0)
builtins._n += 1
print("BODY", builtins._n)
def test_one(): assert 1 == 1
def test_two(): assert 1 == 1
def test_three(): assert builtins._n == 1
```

| run | result |
|---|---|
| `pytest -q -s -p no:cacheprovider -c /dev/null test_once.py`, pytest 9.0.3 | `BODY 1` printed once, and `3 passed` |

Assisted-by: Claude:claude-opus-5-5
