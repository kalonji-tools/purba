## Task

**Make every test that runs have an id that a query can name, when the test's name holds a character that Python takes and no id can hold.**
Make the id of a blocked test in a class such a query too, when the class's name holds such a character.
The way is decided on [Which way keeps each id in .purba/failed.q typeable, for a test's name and a class?](https://github.com/kalonji-tools/purba/issues/1324#issuecomment-7277543944): `is_word` widens to the characters that Python takes in a name.

**Done when** a test of the wheel puts a failing `def test_a·b():` beside a failing test in `test_ok.py`, and `purba @.purba/failed.q` then runs the test of `test_ok.py`.
A second test of the wheel puts a test in the class `TestA·B` beside a failing test in `test_ok.py`, and `purba @.purba/failed.q` then runs the test of `test_ok.py`.

## The claim that is false

[The record of selection, L120](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L120):

> purba differs from them in the form: its record is a query, which the tester can also type.

## What it actually does

A wheel built from [`5b656606`](https://github.com/kalonji-tools/purba/commit/5b656606), CPython 3.12.14 on linux. A project of git with `[tool.purba]`, and two files at the root, each with one failing test: `test_dot.py` holds `def test_a·b():` (U+00B7), and `test_ok.py` holds `def test_x():`.

```text
$ python -c 'compile(open("test_dot.py").read(), "x", "exec"); print("valid")'
valid
$ purba
test_dot.py::test_a·b failed
    assert 1 == 2
      expected  2
      reading   1
test_ok.py::test_x failed
    assert 1 == 2
      expected  2
      reading   1
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q
exit 1
$ cat .purba/failed.q
test_dot.py::test_a·b | test_ok.py::test_x
$ purba @.purba/failed.q
purba: invocation error: .purba/failed.q: column 20: expected &, | or the end of the query
exit 3
```

The rerun runs no test, so the failure of `test_ok.py` does not rerun either.
A space cannot stand in a name: Python refuses `def test a():` with `SyntaxError: expected '('`.

**Why.** An id holds only the characters of [`is_word`, query lib.rs L192-L195](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/query/src/lib.rs#L192-L195), and `·` is no letter or digit there. Python takes `·` in a name, as the run above shows.

## The spec must decide

- The words of the bullet in the selection record, and of its rows of Context. [Which way keeps each id in .purba/failed.q typeable, for a test's name and a class?](https://github.com/kalonji-tools/purba/issues/1324#issuecomment-7277543944) decides the record, the line of L124 that counts crates, and the row of a case.

## Where it came from

A probe while the person reviewed the pull request of [A test file whose path holds a space runs, and purba @.purba/failed.q then refuses every failure](https://github.com/kalonji-tools/purba/issues/1308), in [Wayfinder: selection runs a query whole, and command decides each stop](https://github.com/kalonji-tools/purba/issues/1310).

Assisted-by: Claude:claude-opus-5-5

