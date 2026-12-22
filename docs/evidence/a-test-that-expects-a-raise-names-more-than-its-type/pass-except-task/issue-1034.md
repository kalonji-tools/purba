## Task

**Selection refuses a test whose `try` has an `except` that only passes, as `type-alone`, a strict check of the practice tier. A `try` of one path admits `except SomeError as e:`, so the fix that the line names passes.**
Files, at least: `crates/selection/src/lib.rs`, `crates/selection/src/suppression.rs`, `crates/selection/tests/select.rs`, `crates/assertion/src/lib.rs`, `crates/assertion/tests/rewrite.rs`, `tests/rules.bats`, `tests/expect_raise.bats`

[Must a test that expects a raise name its message as well as its type?](https://github.com/kalonji-tools/purba/issues/1021#issuecomment-6919967513) decides the rule and its name. [Report a private name, admit three more shapes of a check and a try of one statement, guard the warning filters, and free a callback](https://github.com/kalonji-tools/purba/issues/1022) built the `try` of one path. Two rounds of this spec on 2026-11-17 decided the shape.

- **`with raises(...)` is the form that expects a raise, and it waits for a milestone.** [The 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a66bcd/prototypes/1015-form/FORM.md?plain=1#L84) holds it, and [a name that a test uses joins with a milestone](https://github.com/kalonji-tools/purba/blob/ee8ac272/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L37). The `try` of one path stays after `raises` joins, so this rule stays too. Only its words change then.
- **Selection reads each `try` in the test's body, in a block at any depth.** A `try` of any shape counts: one statement or more, a tuple of types, a bare `except:`, an `as`, an `else`, a `finally` and an `except*`. Selection does not read a nested `def`, `lambda` or `class`, nor a helper.
- **An `except` only passes when its body holds only `pass`, `...` or a string.** A comment is not a statement.
- **Each such `except` gives one reason, at its own line, in line order beside the test's other reasons.** The line reads `[type-alone] line 17 expects Closed by its type alone; bind except Closed as e: and check str(e)`. A tuple is named as written: `line 35 expects (Closed, KeyError) by its type alone; bind except (Closed, KeyError) as e: and check str(e)`. A bare `except:` reads `line 44 expects any raise; bind except SomeError as e: and check str(e)`. An `except Closed as e:` that only passes gets the words of `except Closed:`.
- **`# purba: suppress[type-alone] <reason>` above a test turns the refusal into a warning, and `suppress-module` does so for each test of the module,** as [Name each refusal by its strict check, and suppress a check above a test or a module with a reason](https://github.com/kalonji-tools/purba/issues/1026) builds.
- **A `try` of one path admits a handler that binds the raise with `as`.** On `main` such a `try` is another `try`, so when its statement does not raise, execution refuses the lines of its `except` as `[second-path]`. After the change, the case fails with `the try at line 70 expects Closed, and the statement did not raise it`. In `tests/rules.bats`, `test_named` then fails with that line, and the run exits 1, not 4.
- **`tests/expect_raise.bats` tests the change on the installed wheel,** with the module `expect_raise.py` below.

`expect_raise.py`:

```python
class Closed(Exception):
    pass


def lend(shelf, title):
    raise Closed("the library is closed")


def keep(shelf, title):
    return title


def test_pass():
    shelf = ["Dune"]
    try:
        lend(shelf, "Dune")
    except Closed:
        pass
    assert shelf == ["Dune"]


def test_ellipsis():
    shelf = ["Dune"]
    try:
        lend(shelf, "Dune")
    except Closed:
        ...
    assert shelf == ["Dune"]


def test_tuple():
    shelf = ["Dune"]
    try:
        lend(shelf, "Dune")
    except (Closed, KeyError):
        pass
    assert shelf == ["Dune"]


def test_bare():
    shelf = ["Dune"]
    try:
        lend(shelf, "Dune")
    except:
        pass
    assert shelf == ["Dune"]


def test_two_statements():
    shelf = ["Dune"]
    try:
        shelf.append("Emma")
        lend(shelf, "Dune")
    except Closed:
        pass
    assert shelf == ["Dune", "Emma"]


def test_message():
    got = None
    try:
        lend(["Dune"], "Dune")
    except Closed as e:
        got = str(e)
    assert got == "the library is closed"


def test_quiet():
    got = None
    try:
        keep(["Dune"], "Dune")
    except Closed as e:
        got = str(e)
    assert got == "the library is closed"


# purba: suppress[type-alone] the type is the whole contract of lend
def test_suppressed():
    shelf = ["Dune"]
    try:
        lend(shelf, "Dune")
    except Closed:
        pass
    assert shelf == ["Dune"]
```

Today, with the wheel built from `main` at `ee8ac272`, stdout as written and stderr empty:

```text
$ purba expect_raise.py; echo "exit $?"
expect_raise.py::test_suppressed project error: line 77 suppresses type-alone, which is no strict check
expect_raise.py::test_pass passed
expect_raise.py::test_ellipsis passed
expect_raise.py::test_tuple passed
expect_raise.py::test_bare passed
expect_raise.py::test_two_statements passed
expect_raise.py::test_message passed
expect_raise.py::test_quiet project error: [second-path] line 72 did not run, and the lines before the first expectation take one path; [second-path] line 73 did not run, and the lines before the first expectation take one path; a try of one path holds one statement and one except SomeError:, with no else and no finally
8 cases: 6 passed, 2 blocked; 2 project errors
exit 4
```

After, as this spec draws it. The `test_quiet` lines are measured on `main` with the `as` admitted; the rest is predicted:

```text
$ purba expect_raise.py; echo "exit $?"
expect_raise.py::test_pass project error: [type-alone] line 17 expects Closed by its type alone; bind except Closed as e: and check str(e)
expect_raise.py::test_ellipsis project error: [type-alone] line 26 expects Closed by its type alone; bind except Closed as e: and check str(e)
expect_raise.py::test_tuple project error: [type-alone] line 35 expects (Closed, KeyError) by its type alone; bind except (Closed, KeyError) as e: and check str(e)
expect_raise.py::test_bare project error: [type-alone] line 44 expects any raise; bind except SomeError as e: and check str(e)
expect_raise.py::test_two_statements project error: [type-alone] line 54 expects Closed by its type alone; bind except Closed as e: and check str(e)
expect_raise.py::test_message passed
expect_raise.py::test_quiet failed
    the try at line 70 expects Closed, and the statement did not raise it
    assert got == "the library is closed"
      expected  'the library is closed'
      reading   None
expect_raise.py::test_suppressed passed
    ⚠ suppressed [type-alone] line 82 expects Closed by its type alone; bind except Closed as e: and check str(e)
      reason: the type is the whole contract of lend
8 cases: 2 passed, 1 failed, 5 blocked; 5 project errors; 1 suppressed
exit 1
```

### What it leaves

- **An `except` that records only that it ran, such as `seen.append(1)`, still checks the type alone.** Syntax does not see it.
- **A name that the `except` binds and that no line before the `try` binds raises when the statement does not raise.** `got = str(e)` with no `got = None` before the `try` gives `raised: UnboundLocalError`, because a raise comes before the `try` that did not raise, as [a failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/ee8ac272/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L55) orders them.
- **A `try` in a nested `def`, a `lambda`, a `class` or a helper escapes.**
- **The rule refuses 6 of the 4,404 tests of the 9 pinned suites.** Two hold a `try` of one path, `test_truncated_file` in dateutil and `test_MAXSIZE` in six. In six, the `except AttributeError: pass` guards an old Python, and expects no raise. The other four hold a `try` of another shape: `test_read_timeout` and `test_total_timeout_connect` in requests, and `test_curried_operator` and `test_tlz` in toolz.
- **The words drop the code marks around `except Closed as e:` that #1034 was filed with,** as the words of a `try` of one path have none.

## Records

The pull request rewrites each record where the change meets it, at least these:

| file | change |
|---|---|
| `a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it` | a row for `type-alone` in the table of rules; the `try` of one path admits `as`; its Downside on `as` goes; a Downside for an `except` that records that it ran, an unbound name, and a `try` that selection does not read |
| `a-suppression-is-an-outcome-and-not-a-switch` | `type-alone` joins the practice tier |
| `a-failures-kind-is-what-the-part-that-first-sees-it-observes` | selection sees an `except` that only passes |

**Done when** `purba expect_raise.py` prints the lines After shows, with its exit code, `tests/rules.bats` expects `test_named` to fail, and `mise run test` exits zero.

## Where it came from

[Must a test that expects a raise name its message as well as its type?](https://github.com/kalonji-tools/purba/issues/1021#issuecomment-6919967513), [the 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a66bcd/prototypes/1015-form/FORM.md?plain=1#L84), and two rounds of this spec on 2026-11-17.

Assisted-by: Claude:claude-opus-5-5
