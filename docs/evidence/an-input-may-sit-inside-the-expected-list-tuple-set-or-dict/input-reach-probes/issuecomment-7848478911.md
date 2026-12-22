## Two probes before the spec

### 1. The reach of the rated rule

The runner of each version of [the rating](https://github.com/kalonji-tools/purba/issues/1627#issuecomment-7848036768) ran one module: `run.py` and `cases.py` of `prototypes/1015-form/rating-1627/forms/<version>/` at `9826be00`, CPython 3.12.15, with `PYTHONPATH` at `prototypes/1015-form/rating-1627/probes/app`.
The rating's own probes cover `[name]`, `(name,)`, `{name}`, a nested dict, an operator and a test with no case ([`probes/output.txt`](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/probes/output.txt)).
This module adds a key of a dict, `*` and `**`.

```python
from cases import case
from library import card, join


def test_dict_key(name: str) -> None:
    got = {n: 1 for n in join(name)}
    assert got == {name: 1}


dict_key = case(test_dict_key, name="ann")


def test_star(names: list[str]) -> None:
    got = list(names)
    assert got == [*names]


star = case(test_star, names=["ann"])


def test_spread(base: dict[str, object]) -> None:
    got = dict(base)
    assert got == {**base}


spread = case(test_spread, base={"name": "ann"})
```

```text
== main
── tests/test_reach.py
 test_dict_key  (tests/test_reach.py:5)
   ! refused:
       line 7: the expected value computes `{name: 1}`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_star  (tests/test_reach.py:13)
   ! refused:
       line 15: the expected value computes `[*names]`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_spread  (tests/test_reach.py:21)
   ! refused:
       line 23: the expected value computes `{**base}`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
══ 3 cases: 0 passed · 0 failed · 3 refused · 0 blocked   (0 checks held) · seed 508471
exit 1
== containers
── tests/test_reach.py
 test_dict_key  (tests/test_reach.py:5)
   ✓ dict_key › got == {name: 1}   {'ann': 1}
 test_star  (tests/test_reach.py:13)
   ! refused:
       line 15: the expected value computes `*names`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_spread  (tests/test_reach.py:21)
   ✓ spread › got == {**base}   {'name': 'ann'}
══ 3 cases: 2 passed · 0 failed · 1 refused · 0 blocked   (2 checks held) · seed 647033 · slowest spread (tests/test_reach.py:26) 0.01 s
exit 1
```

### 2. The side of an input on the left, on `main`

A wheel of `main` at `0cc2ba39` ran this module, with `[tool.purba]` in `pyproject.toml`.

```python
from purba import case


def test_left(name: str) -> None:
    got = name.upper()
    assert name == got


left = case(test_left, name="ann")


def test_right(name: str) -> None:
    got = name.upper()
    assert got == name


right = case(test_right, name="ann")
```

```text
$ purba test_left.py   # wheel of main 0cc2ba39
test_left.py::test_left::left failed
    assert name == got
      expected  'ANN'
      reading   'ann'
test_left.py::test_right::right failed
    assert got == name
      expected  'ann'
      reading   'ANN'
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q
exit 1
```

An input on the left shows as the reading, and the value of the act shows as the expected value.
