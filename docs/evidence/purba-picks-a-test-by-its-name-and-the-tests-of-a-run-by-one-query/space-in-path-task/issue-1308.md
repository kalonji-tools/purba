## Task

**Make stage one refuse a test file whose path holds a character that no id can hold, so that every test that runs has an id that a query can name.**
Files: `crates/selection/src/stage_one.rs`, `crates/selection/tests/stage_one.rs`, `tests/failed_q.bats`, `docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md`.

**Done when** a test of the wheel puts a failing test in `test_a b.py` beside a failing test in `test_ok.py`, the run prints [How do raters who know nothing of the design score the line that refuses a test file whose path no query can name?](https://github.com/kalonji-tools/purba/issues/1306)'s line for `test_a b.py` as a project error, and `purba @.purba/failed.q` then runs the test of `test_ok.py`.

## The claim that is false

[The record of selection, L120](https://github.com/kalonji-tools/purba/blob/7c940b24/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L120):

> purba differs from them in the form: its record is a query, which the tester can also type.

## What it actually does

A wheel built at `7c940b24` by the design-pattern review. Two files at the root, each with one failing test, `test_ok.py` and `test_a b.py`:

```
$ purba
…
rerun 2 failed: purba @.purba/failed.q
$ echo $?
1
$ cat .purba/failed.q
test_a b.py::test_x | test_ok.py::test_x
$ purba @.purba/failed.q
purba: invocation error: .purba/failed.q: column 8: expected &, | or the end of the query
$ echo $?
3
```

The rerun runs no test, so the failure of `test_ok.py` does not rerun either. Control: with `test_ok.py` alone, the rerun runs its test and exits 1.

`purba_query::parse` at `7c940b24` on the text of one id:

```
OK      tests/test_a.py::test_x
REFUSED tests/test_a b.py::test_x     column 14: expected &, | or the end of the query
REFUSED tests/test_a+b.py::test_x     column 13
REFUSED tests/test_a(1).py::test_x    column 16
REFUSED tests/test_a,b.py::test_x     column 13
REFUSED tests/test_a@b.py::test_x     column 13
REFUSED my tests/test_a.py::test_x    column 4
```

**Why.** An id holds only letters, digits, `_`, `-`, `.`, `/`, `:`, `[` and `]` ([`is_word`, query lib.rs L184-L187](https://github.com/kalonji-tools/purba/blob/7c940b24/crates/query/src/lib.rs#L184-L187)), and a term takes no quotes. Stage one takes any `.py` file whose name starts `test_` ([pattern.rs L42-L45](https://github.com/kalonji-tools/purba/blob/7c940b24/crates/selection/src/pattern.rs#L42-L45)). The same paths cannot be typed as an id either.

## The spec must decide

- Whether a folder whose name holds such a character gives one error, or one for each test file under it.

## Out of scope

- Quotes in the grammar. The person chose the refusal, and the grammar does not change. (round 1)
- The words of the line: [How do raters who know nothing of the design score the line that refuses a test file whose path no query can name?](https://github.com/kalonji-tools/purba/issues/1306).

## Where it came from

[Wayfinder: selection runs a query whole, and command decides each stop](https://github.com/kalonji-tools/purba/issues/1310).

Assisted-by: Claude:claude-opus-5-5
