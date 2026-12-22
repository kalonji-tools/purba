**Probe of purba at `9da11873`: the example line of the record of a case, and the note twice on one line.** The wheel is built from the clean tree at `9da11873` and installed into a fresh venv; `purba` below is that venv's.

The line of the example in the record prints word for word. The run also refuses `testing_on` with `[name-without-def]`, since its name starts with `test` ([`crates/selection/src/lib.rs` L776 at `9da11873`](https://github.com/kalonji-tools/purba/blob/9da11873/crates/selection/src/lib.rs#L776)).

```text
$ git rev-parse --short HEAD
9da11873
$ python --version
Python 3.12.14
$ cat pyproject.toml
[tool.purba]
$ grep -n . tests/flaskr/test_factory.py
1:from purba import case
4:def test_config(**config: bool) -> None:
5:    got = 1
6:    assert got == 1
52:testing_on = case(test_config, TESTING=True)
$ purba tests/flaskr/test_factory.py; echo "exit $?"
tests/flaskr/test_factory.py::testing_on project error: [name-without-def] line 52 binds testing_on with no def, and purba cannot see what the name holds
tests/flaskr/test_factory.py::test_config::testing_on project error: testing_on (line 52) gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on; **config takes no key of a case
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q
exit 4
```

Two faults of one case each carry the note: two keys of `test_rest`, and a key beside an unpack by `*` of `test_args`.

```text
$ git show 9da11873:tests/case_refused/test_cannot.py > test_cannot.py; git show 9da11873:tests/case_refused/pyproject.toml > pyproject.toml
$ grep -nE "^(two_keys|star_key|values) " test_cannot.py
69:values = (1,)
90:two_keys = case(test_rest, x=1, y=2)
91:star_key = case(test_args, *values, x=1)
$ purba test_cannot.py | grep -E "::(two_keys|star_key) "; echo "exit ${PIPESTATUS[0]}"
test_cannot.py::test_rest::two_keys project error: two_keys (line 90) gives x, which is no input of test_rest: add the input x to test_rest, or drop x from two_keys; **extra takes no key of a case; two_keys (line 90) gives y, which is no input of test_rest: add the input y to test_rest, or drop y from two_keys; **extra takes no key of a case
test_cannot.py::test_args::star_key project error: star_key (line 91) unpacks its inputs with *: add each input to test_args, or drop *values from star_key; *args takes no key of a case; star_key (line 91) gives x, which is no input of test_args: add the input x to test_args, or drop x from star_key; *args takes no key of a case
exit 4
```
