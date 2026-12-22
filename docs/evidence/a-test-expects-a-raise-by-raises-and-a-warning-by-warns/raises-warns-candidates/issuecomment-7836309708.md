## State: the candidates of four rounds

The person agreed on each line below in four rounds of a grilling, on 2026-12-18. Each line picks a form that a tester writes or reads, so each is a candidate. [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L28). The rating issue that blocks this one rates them, and the person decides after it.

`raises` and `warns` join the kit. [Must a test that expects a raise name its message as well as its type?](https://github.com/kalonji-tools/purba/issues/1021#issuecomment-6919967513) decided what each checks, and the seam's map left their form here. No round asked that again.

### The form

- **Each takes one type, and `match=` by keyword alone.** No tuple of types, and no form that calls a function, such as `raises(Closed, lend, shelf)`. Each can relax in a later issue.
- **Each sits in a `with` of its own, and wraps one statement.**
- **Each ends the act.** A line of the act that runs after it is refused.
- **`as caught` binds an object, and `caught.value` holds what it caught:** the exception, or the first warning that matched.
- **Inside `warns`, every category of warning shows.** Execution's check of the warning filters spares the piece, and the piece puts the filters back as it ends.
- **A `warns` may hold a `raises`, for a call that warns and then raises.** A `raises` that holds a `warns` is refused.
- **Outside a run of purba, each raises `AssertionError` with the words of its failure line.**

### The lines

Each failure line takes the words of a `try` of one path, as [the record that a test returns nothing, L112](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L112) has them. The lines are a sketch.

```text
the raises at line 3 expects Closed, and the statement did not raise it
the raises at line 9 expects Closed matching 'closed', and it raised 'the shop is open'
the warns at line 3 expects DeprecationWarning, and the statement did not warn
the warns at line 9 expects DeprecationWarning matching '^old$', and it warned 'older'
```

A raise of another type gives `raised`, as in a `try` of one path.

### Beside a `try` of one path

**A `try` of one path stays.** A test can still expect a raise by `except SomeError as e:`. The fix that the line of `[type-alone]` names becomes `with raises(SomeError, match=…)`. [Decide 4 of the same issue](https://github.com/kalonji-tools/purba/issues/1021#issuecomment-6919967513) named `except SomeError as e:` "because `raises` is not on the public surface yet".

### The seam's checklist

The answer of each piece to each row of [the seam's checklist](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L55-L69):

1. **Its slot.** The body: a `with` of its own, around the last statement of the act.
2. **What selection reads.** The name of the type, the text of `match=`, the name that `as` binds, and whether a check reads `caught.value`.
3. **Its fit.** It fits beside `skip_if`, `case(…)`, `use(…)` and each base of a stock, and no verdict of a pair clashes. Under a known failure, a statement that did not raise gives `known failure`, and a raise of another type stays `raised`, as [the record of a known failure, L45-L48](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md?plain=1#L45-L48) says. Where `match=` fails, the line of the piece wins over the raise that it swallowed, as [the record that a test returns nothing, L137](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L137) says. A `warns` may hold a `raises`.
4. **Its strict checks.** `type-alone` and `computed-expected` judge `match=`, as the issue of a raise's message decided. A pattern that matches every message, such as `""` or `".*"`, is `type-alone` too. A line of the act after the piece, a second statement in it, and a piece that shares its `with` are three new checks of the practice tier, as `swallowed-raise` is. Their names are placeholders until the rating.
5. **A pair that does not fit.** A `raises` that holds a `warns`.
6. **The data that it hands on.** The verdict and the line leave the process. `caught.value` is a live object, and stays in the process that runs the case, as the objects of `use(…)` and `case(…)` do.
7. **A new kind of outcome.** None: `failed` or `raised`.
8. **A name that the tester invents.** None.
9. **A term of a query.** None.
10. **An interrupt.** `warns` puts the warning filters back. `raises` undoes nothing.
11. **A dial.** None.
12. **Its type stub.** `def raises[E: BaseException](expected: type[E], /, *, match: str | None = None) -> AbstractContextManager[Caught[E]]`, and the same for `warns` with `W: Warning`. A probe of pyright and ty waits on the build.
13. **Each Python, abi3 and the free-threaded build.** On CPython 3.14, `warns` reads and sets the warning filters of the context, which [`thread.rs` L216-L227](https://github.com/kalonji-tools/purba/blob/479c8f5d/crates/execution/src/thread.rs#L216-L227) already reads. A probe waits on the build.
14. **Outside a run.** Each raises `AssertionError` with the words of its failure line.
15. **The report.** The lines above.

### The probe of `main`

`main` has no piece for a warning. The probe asks what a test can do without one. It ran on the wheel of `857ce3e3`, CPython 3.12.14. `crates/execution/src/thread.rs`, which holds the check of the warning filters, is the same on `479c8f5d`.

<details>
<summary>test_warns.py, and what purba printed</summary>

```python
import warnings


def shout():
    warnings.warn("loud", UserWarning)
    return 1


def retire():
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


# W1: record a UserWarning, no filter of its own
def test_record_user():
    with warnings.catch_warnings(record=True) as seen:
        shout()
    assert str(seen[0].message) == "loud"


# W2: record a DeprecationWarning, no filter of its own
def test_record_deprecation():
    with warnings.catch_warnings(record=True) as seen:
        retire()
    assert len(seen) == 1


# W3: record with simplefilter("always"), as pytest.warns does
def test_record_always():
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        retire()
    assert len(seen) == 1


# W4: expect the warning by a try of one path
def test_try_warning():
    got = None
    try:
        shout()
    except UserWarning as e:
        got = str(e)
    assert got == "loud"


# W5: a warning that the test does not expect
def test_unexpected():
    got = shout()
    assert got == 1
```

```text
$ PYTHONPATH=. purba test_warns.py; echo "exit=$?"
test_warns.py::test_record_user passed
test_warns.py::test_record_deprecation failed
    assert len(seen) == 1
      expected  1
      reading   0
test_warns.py::test_record_always project error: [hook-replaced] line 31 replaced the warning filters, and a test keeps the filters that the run began with
/tmp/claude-probe-warns-68dc11/probe/test_warns.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_warns.py::test_try_warning failed
    the try at line 39 expects UserWarning, and the statement did not raise it
    assert got == "loud"
      expected  'loud'
      reading   None
/tmp/claude-probe-warns-68dc11/probe/test_warns.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_warns.py::test_unexpected passed
5 cases: 2 passed, 2 failed, 1 blocked; 1 project error
rerun 2 failed, 1 blocked: purba @.purba/failed.q
exit=1
```

</details>

So on `main`, a test can expect a `UserWarning`, and it cannot expect a `DeprecationWarning`. The default filters drop the warning, and a filter of the test's own is refused. A `try` of one path does not catch a warning. A warning that the test does not expect passes, and prints on stderr.

A second module checked a line of the act after a `try` of one path. It passed, so a `try` of one path does not end the act.

<details>
<summary>test_try_act.py, and what purba printed</summary>

```python
class Closed(Exception):
    pass


def lend(shelf, title):
    raise Closed("the library is closed")


# T1: a line of the act runs after a try of one path that caught its raise
def test_act_after_try():
    shelf = ["Dune"]
    got = None
    try:
        lend(shelf, "Dune")
    except Closed as e:
        got = str(e)
    shelf.append("Emma")
    assert got == "the library is closed"
```

```text
$ PYTHONPATH=. purba test_try_act.py; echo "exit=$?"
test_try_act.py::test_act_after_try passed
1 case: 1 passed
exit=0
```

</details>

### pytest's lines

pytest 9.2.0 printed these for the same four failures, as the grilling compared them:

```text
Failed: DID NOT RAISE Closed
AssertionError: Regex pattern did not match.
  Expected regex: 'closed'
  Actual message: 'the shop is open'
Failed: DID NOT WARN. No warnings of type (<class 'DeprecationWarning'>,) were emitted.
 Emitted warnings: [].
Failed: Regex pattern did not match any of the 1 warnings emitted.
 Regex: '^old$'
 Emitted warnings: [DeprecationWarning('older')].
```

### The options that the person rejected

- **The act goes on after the piece, as after a `try` of one path.** A second act would then hide after the raise.
- **`warns` binds a list of each warning, as pytest's does.** The two pieces would then bind two shapes.
- **A tuple of types, or a form that calls a function.** Each loosens the check, or adds a second way.
- **`warns` sees only what the run's filters show.** A test could then not expect a `DeprecationWarning`.
- **The lines take pytest's words.** They would read unlike purba's other lines.
- **A `try` of one path serves only code that must run inside an `except`.** The line between the two uses is hard to draw, and the tests of `main` would break.
- **A piece never holds another, or either order holds.** In the first, a warning of a call that raises goes unchecked. In the second, a raise cuts the `warns` short.
- **Outside a run, the piece does nothing.** A wrong raise would then pass in silence.
- **The rating scores the pieces alone, beside pytest and oxitest.** It would then show no baseline of purba.
- **This issue finds the real test of a warning before the rating issue is filed.** The filing would then wait on a search.
