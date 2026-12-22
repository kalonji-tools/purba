## Probe: the line of a case that unpacks, of a test that takes no input

`purba test_unpack.py` and `purba test_dropped.py`, in a folder whose `pyproject.toml` holds `[tool.purba]`, on a wheel built by `maturin build --release` from `main` at `05ba4aef`, under CPython 3.13.13.

`test_unpack.py`:

```python
from purba import case


def test_none() -> None:
    got = 1
    assert got == 1


def test_rest(**extra: int) -> None:
    got = 1
    assert got == 1


def test_args(*args: int) -> None:
    got = 1
    assert got == 1


table = {"x": 1}
values = (1,)

double = case(test_none, **table)
single = case(test_none, *values)
both = case(test_none, *values, **table)
rest_double = case(test_rest, **table)
args_single = case(test_args, *values)
```

`test_dropped.py` holds cases as they stand once the tester drops what they unpack: one case of a test that takes no input, and two cases of another:

```python
from purba import case


def test_once() -> None:
    got = 1
    assert got == 1


def test_twice() -> None:
    got = 1
    assert got == 1


alone = case(test_once)

first = case(test_twice)
second = case(test_twice)
```

Output:

```text
== purba test_unpack.py
test_unpack.py::test_none::double project error: double (line 22) unpacks its inputs with **: name each input, as case(test_none, )
test_unpack.py::test_none::single project error: single (line 23) unpacks its inputs with *: name each input, as case(test_none, )
test_unpack.py::test_none::both project error: both (line 24) unpacks its inputs with * and **: name each input, as case(test_none, )
test_unpack.py::test_rest::rest_double project error: rest_double (line 25) unpacks its inputs with **: name each input, as case(test_rest, )
test_unpack.py::test_args::args_single project error: args_single (line 26) unpacks its inputs with *: name each input, as case(test_args, )
5 cases: 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q
exit 4
== purba test_dropped.py
test_dropped.py::test_twice::second project error: [same-inputs] second gives the inputs of first (line 16): give it inputs of its own, or remove it
test_dropped.py::test_once::alone passed
test_dropped.py::test_twice::first passed
3 cases: 2 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

Each line of `test_unpack.py` ends `as case(<test>, )`: for `**`, for `*`, for both, and for a test that takes only `**kwargs` or only `*args`. One case with no input passes. A second case with no input gets the `same-inputs` line, which says to give it inputs of its own, or remove it.

Assisted-by: Claude:claude-opus-5-5
