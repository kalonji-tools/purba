## Resolved

**A `restore`, a `discard` or a fingerprint that raises is a project error of the case. After the case, the case keeps its outcome. At a reading, the error takes the place of the outcome. purba blocks each later case that takes a stock which it cannot show clean. When a later stock does not build, fixtures still undoes each stock built before it.** The person decided this on 2026-12-13, in two rounds on this issue. The second round added a fingerprint that raises and a stock that does not build, so the title grew.

1. **A `restore` or a `discard` that raises is a [project error](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md#project-error) of the case, which keeps its outcome.** It has no name and no bracket. Its line names the stock, the method and the exception. The record gives no words for the line, as [the record of an async fixture, L48](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L48) gives none. The words owe a blind rating.
2. **purba still takes the fingerprint after a `restore` that raised.** A fingerprint that differs from the one taken as the case opened the stock is `stock-left-changed` too, and purba blocks each later case that takes the stock. A fingerprint that does not differ blocks no case.
3. **A fingerprint after `restore` that raises is a project error of the case, which keeps its outcome.** purba blocks each later case that takes the stock, because it cannot tell that the stock is clean. The line of a blocked case names the case that left the stock unchecked.
4. **When the build of a stock raises, fixtures still undoes each stock that the case built before it, and checks each `restore`.** The case is a project error, as for [an input that fixtures cannot build](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L101). A stock whose own `open`, `checkpoint`, `sample` or first fingerprint raised gets no undo, since purba holds no value or no mark of it.
5. **A fingerprint that raises before or after a reading is a project error of the case in place of its outcome,** as a reading that changed a stock is ([the record of a stock's undo, L120](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L120)).
6. **Fixtures still undoes each other stock after a raise.**
7. **A replay gets the same lines, and each names the expectation that the replay read.** Each is an error of the replay, so purba asks for no later replay, as [the answer of the replay's temporary directory, the walk and the process, item 6](https://github.com/kalonji-tools/purba/issues/1504#issuecomment-7675834801) says. A case with one of these errors gets no replay, as [the answer of a replay's undo, item 4](https://github.com/kalonji-tools/purba/issues/1498#issuecomment-7674168424) says.
8. **One new record holds this.** [Write the record of what purba does when the undo or a fingerprint of a stock raises, or a later stock of the case does not build](https://github.com/kalonji-tools/purba/issues/1512) writes it.

| fact that the person weighed | source |
|---|---|
| a project error is an error that a part sees in the tester's code, other than a test's outcome, such as an exception that no test's call raised | [`CONTEXT.md` L253](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md?plain=1#L253) |
| a thread's exception after its test returns is a project error of the test, and the test keeps its outcome | [the record of a failure's kind, L80](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L80) |
| `stock-left-changed` is a project error of the case, which keeps its outcome, and purba blocks each later case that takes the stock | [the record of a stock's undo, L121](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L121), [L87](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L87) |
| fixtures still takes the fingerprint after a `restore` that a first interrupt stopped | [the record that fixtures undoes only a stock, L50](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L50) |
| in the 1015 runner, a `restore` that raises skips the fingerprint, fails the case with `<stock> was not discarded or restored: …`, and blocks no later case | [`run.py` L2698-L2718 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2698-L2718) |
| in the 1015 runner, the build of each input sits inside the `try` whose `finally` undoes each stock, and a stock joins that undo only after its `sample` or `checkpoint` returns | [`run.py` L2554](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2554), [L2254-L2262 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2254-L2262) |
| in the 1015 runner, a fingerprint that raises at a reading goes up through the test's call | [`run.py` L2054-L2080 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2054-L2080) |
| a reading that changed a stock is a project error in place of the outcome | [the record of a stock's undo, L120](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L120) |
| pytest 9.0.2 prints a fixture's teardown that raises as an error beside the test's pass, `2 passed, 2 errors`, and runs the later test | the probe below |
| an answer that picks a form of the report of a run owes a blind rating before the person decides | [the record of a blind rating, L34](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) |

The options that the person rejected:

- **A `restore` or a `discard` that raises is a breach with a name.** Nobody has a reason to suppress it, and a case that purba cannot build prints no bracket either.
- **The case fails, as in the 1015 runner.** Each expectation of the test held.
- **purba sees nothing beyond the fingerprint.** A `discard` has no fingerprint after it, so a `discard` that raises would give no line.
- **purba takes no fingerprint after a `restore` that raised, and blocks each later case that takes the stock.** It blocks a stock that the `restore` put back before it raised.
- **purba takes no fingerprint after a `restore` that raised, and blocks no case, as the 1015 runner does.** A later case fails on the change, and its line names the later case.
- **A blind rating first, which would block this issue.**
- **A fingerprint after `restore` that raises blocks no case.** A later case fails on the change, or its own first fingerprint raises, and each line names the later case.
- **A fingerprint after `restore` that raises is `stock-left-changed`.** The name says that the stock changed, and nobody saw a change.
- **When the build of a stock raises, fixtures undoes no stock.** An `open` can write, and a sampled server stays up.
- **A fingerprint that raises at a reading is a project error, the case keeps its outcome, and the reading runs with no fingerprint.** A reading that changes the stock then passes.
- **A fingerprint that raises at a reading ends the test's call, as in the 1015 runner.** The line blames the code of the test.
- **The order of the undo rides along on this issue.** [In what order does fixtures undo the stocks of a case?](https://github.com/kalonji-tools/purba/issues/1511) asks it.

The costs that the person accepted, for the record's Downside:

- **The answer picks the kind of a line before a blind rating,** which [the record of a blind rating, L34](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) asks for first. Only the words wait for a rating.
- **A fingerprint after `restore` that raises blocks each later case that takes the stock, even when the stock is clean.**
- **A fingerprint that raises at a reading hides the verdict of that reading.**
- **What a stock's own `sample` or `open` started before it raised stays.** In [the rating of a process left alive](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/README.md?plain=1#L54), `discard` did not run when `sample` raised, so the porter stopped the server inside `sample` itself.

Not decided here:

- **The order in which fixtures undoes the stocks of a case.** [In what order does fixtures undo the stocks of a case?](https://github.com/kalonji-tools/purba/issues/1511) asks it.

Not checked: the 1015 runner was not run on these cases; its code was read. macOS was not checked.

<details>
<summary>The probe of pytest</summary>

pytest 9.0.2 on CPython 3.13, with `uv run --no-project -p 3.13 --with 'pytest==9.0.2' pytest -q -p no:cacheprovider test_td.py`.

```python
import pytest

@pytest.fixture
def db():
    yield 1
    raise RuntimeError("database is locked")

def test_insert(db):
    assert db == 1

def test_later(db):
    assert db == 1
```

```text
.E.E                                                                     [100%]
==================================== ERRORS ====================================
_______________________ ERROR at teardown of test_insert _______________________
…
ERROR test_td.py::test_insert - RuntimeError: database is locked
ERROR test_td.py::test_later - RuntimeError: database is locked
2 passed, 2 errors in 0.01s
```

</details>

Assisted-by: Claude:claude-opus-5-5
