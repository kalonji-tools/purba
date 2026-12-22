## Probe: the second refusal, and the text of an unpack, at `824b2866`

The post pass found that [the record of a case, L168 at `824b2866`](https://github.com/kalonji-tools/purba/blob/824b2866/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L168) links a probe of the prototype runner for a claim about purba. This probe runs purba. It also measures "as the case writes it" at L140 for a value in parentheses, and for a space after the star.

On a wheel built at head `824b2866`, in a clone at that head, under CPython 3.13.13, in a directory whose `pyproject.toml` holds only `[tool.purba]`:

```sh
git checkout -q -f 824b2866
CARGO_TARGET_DIR=/tmp/claude-1568/target mise exec -- maturin build --quiet -o /tmp/claude-1568/wheel-824
uv venv -q --clear -p 3.13 /tmp/claude-1568/venv-824
uv pip install -q -p /tmp/claude-1568/venv-824/bin/python /tmp/claude-1568/wheel-824/*.whl
cd /tmp/claude-1568/probe-824 && /tmp/claude-1568/venv-824/bin/purba test_probe.py
```

```text
$ cat test_probe.py
from purba import case


def test_config(TESTING: bool) -> None:
    got = TESTING
    assert got is True


settings = {"TESTING": True}
values = (1,)

testing_on = case(test_config, **settings)


def test_none() -> None:
    got = 1
    assert got == 1


wrapped = case(test_none, *(values))
spaced = case(test_none, * values)
$ purba test_probe.py
test_probe.py::testing_on project error: [name-without-def] line 12 binds testing_on with no def, and purba cannot see what the name holds
test_probe.py::test_config::testing_on project error: testing_on (line 12) unpacks its inputs with **: name each input, as case(test_config, TESTING=…)
test_probe.py::test_none::wrapped project error: wrapped (line 20) unpacks its inputs with *: add each input to test_none, or drop *values from wrapped
test_probe.py::test_none::spaced project error: [same-inputs] spaced gives the inputs of wrapped (line 20): give it inputs of its own, or remove it; spaced (line 21) unpacks its inputs with *: add each input to test_none, or drop *values from spaced
4 cases: 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q
exit 4
```

- `testing_on` unpacks into a test that takes an input, as after "add each input". Its refusal names each input to write: `name each input, as case(test_config, TESTING=…)`.
- `*(values)` and `* values` each print `*values`. The line drops the parentheses around a value, and the space after its star, because it prints the text of the value that the parse gives. So "as the case writes it" holds only for a value with no parentheses around it and no space after its star.
- `testing_on`, the name of the case in the seeds of the rating, starts with `test`, so it also gets `[name-without-def]`. Its line of an unpack is the one that the record shows.

Assisted-by: Claude:claude-opus-5-5
