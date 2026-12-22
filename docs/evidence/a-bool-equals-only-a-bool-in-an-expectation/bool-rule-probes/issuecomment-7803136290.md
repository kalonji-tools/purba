**Probe: where the rule reaches, on the wheel of `e4b8122d`.**

The wheel is the one that `mise run test:wheel` built at `e4b8122d`, on a clean tree, in [the gates of step 6](https://github.com/kalonji-tools/purba/pull/1613#issuecomment-7802686667). `purba` runs from its venv, in a new folder that holds the module and a `pyproject.toml` with `[tool.purba]`.

- **A dict's keys are not compared by the rule.** `{True: "a"} == {1: "a"}` holds, as in Python.
- **The rule reaches any class that is not a bool.** An object whose `__eq__` holds for each value fails against `True`, with `why  an Anything is not a bool`.
- **A set and a mapping that is not a dict are not reached.** `{True} == {1}` holds, and so does a `MappingProxyType` that holds `True` against `{"a": 1}`.

```text
$ git log --oneline -1
e4b8122d refactor(assertion): meet clippy in the why and its tests (#1598)
$ cat test_reach.py
import types


class Anything:
    def __eq__(self, other):
        return True


def test_dict_keys():
    got = {True: "a"}
    assert got == {1: "a"}


def test_anything():
    got = Anything()
    assert got == True


def test_set():
    got = {True}
    assert got == {1}


def test_mapping():
    got = types.MappingProxyType({"a": True})
    assert got == {"a": 1}
$ purba test_reach.py; echo "exit $?"
test_reach.py::test_dict_keys passed
test_reach.py::test_anything failed
    assert got == True
      expected  True
      reading   <test_reach.Anything object at 0x78fdcddfd250>
      why       an Anything is not a bool
test_reach.py::test_set passed
test_reach.py::test_mapping passed
4 cases: 3 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
```

Assisted-by: Claude:claude-opus-5-5
