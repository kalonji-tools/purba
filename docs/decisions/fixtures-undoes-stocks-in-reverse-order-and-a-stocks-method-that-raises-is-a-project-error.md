# Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error

## Context and Problem Statement

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) compares the fingerprint after `restore` with the one that purba took as the case opened the stock.
No record says what purba does when a method of a stock raises.
No record says in what order fixtures builds the inputs that a test names, or undoes the stocks of a case.

| fact | source |
|---|---|
| on `main`, each line that names a `restore`, a `discard` or a fingerprint beside a raise states a fact of the runner of the form prototype or of a probe; no line gives the order of the undo, or of a test's parameters at the build | `git grep -n -i -E '(restore\|discard\|fingerprint)[^.]*rais' a1e51e2a -- docs/decisions CONTEXT.md LANDSCAPE.md` finds only [the record of a replay, L17](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L17) and [L79](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L79), and [the record of a stock's undo, L16](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L16); `git grep -n -i -E 'reverse\|order of (the\|their\|its) (build\|undo\|parameters\|inputs\|stocks)\|order of the test.s parameters\|undoes the stocks' a1e51e2a -- docs/decisions CONTEXT.md LANDSCAPE.md` finds no line about a stock or a build |
| fixtures builds each input of a fixture before the fixture | [the record of a fixture that yields, L26](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L26), [the record of an async fixture, L23](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L23) |
| purba takes fingerprint 1 as the case opens a `Checkpoints` stock, before `checkpoint`; after the case, it compares no fingerprint of a `Samples` stock | [the record of a stock's undo, L104](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L104), [L88](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L88) |
| purba removes the temporary directory of a case after the case | [the same, L90](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L90) |
| execution sees an input that fixtures cannot build, a project error | [the record of a failure's kind, L55](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L55) |
| a case that purba cannot build has no name and no bracket | [the record of a test with cases, L54](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md?plain=1#L54) |
| with the test's `with conn:` still open, a `restore` from a second connection of `sqlite3` raised `OperationalError('database is locked')` | [issuecomment-7674168424.md L13, L20, L49](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/replay-undo-decision/issuecomment-7674168424.md) |
| `stock-left-changed` is a project error of the case, which keeps its outcome, and purba blocks each later case that takes the stock | [the record of a stock's undo, L121](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L121), [L87](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L87) |
| a reading that changed a stock is a project error in place of the outcome | [the same, L120](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L120) |
| a thread's exception after its test returns is a project error of the test, and the test keeps its outcome | [the record of a failure's kind, L81](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L81) |
| fixtures still takes the fingerprint after a `restore` that a first interrupt stopped, and undoes each other stock | [the record that fixtures undoes only a stock, L51](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L51) |
| purba asks for no replay of a case whose own undo left a stock changed; a changed stock that a replay leaves asks for no later replay, and the case keeps its outcome | [the record of a replay, L89-L90](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L89-L90) |
| in the runner of the form prototype, a `restore`, a `discard` or the fingerprint after a `restore` that raises fails the case with `<stock> was not discarded or restored: …`, and blocks no later case; a `restore` that raises skips the fingerprint | [run.py L2698-L2718 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2698-L2718) |
| in the runner of the form prototype, the build of each input sits inside the `try` whose `finally` undoes each stock, and a stock joins that undo only after its `sample` or `checkpoint` returns | [run.py L2554-L2558 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2554-L2558), [run.py L2698-L2699 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2698-L2699), [run.py L2252-L2262 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2252-L2262) |
| in the runner of the form prototype, a fingerprint that raises at a reading goes up through the test's call | [run.py L2054-L2080 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2054-L2080) |
| the runner of the form prototype builds the fixtures in the order of the parameters, builds the inputs of a fixture before it, runs each fixture once in a case, and calls the class of a stock with only the values that a case sets | [run.py L2252-L2300 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2252-L2300) |
| the runner of the form prototype undoes the stocks in the order of their build, and takes each fingerprint right after its `restore` | [run.py L2698-L2710 at b87d472b](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/run.py#L2698-L2710) |
| pytest 9.0.2 prints a fixture's teardown that raises as an error beside the test's pass, `2 passed, 2 errors`, and runs the later test | [issuecomment-7676094541.md L14, L24, L76-L82](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/stock-raise-decision/issuecomment-7676094541.md) |
| pytest 9.0.2 tears fixtures down in the reverse order of their setup | [issue-1511.md L14, L18, L25-L58](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/undo-order-question/issue-1511.md) |
| a form is the text that a tester writes or reads, apart from what it means; an answer that picks a form of the report of a run owes a blind rating before the person decides | [`CONTEXT.md` L111](https://github.com/kalonji-tools/purba/blob/a1e51e2a/CONTEXT.md?plain=1#L111), [the record of a blind rating, L34](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) |
| on what the line tells, when a `discard`, a `restore` or a fingerprint after `restore` raises, raters scored the form that names the frame that raised 5.00 on each, and the line with no frame under it 4.00 on each; pytest scored 5.00 on a `discard` and a `restore` that raise | [issuecomment-7700805863.md L23, L26-L28](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/yield-line-rating/issuecomment-7700805863.md) |
| each rater found that, with no frame under the line, the tester reads a `discard` with two identical calls to find the one that raised | [issuecomment-7700805863.md L1, L33](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/yield-line-rating/issuecomment-7700805863.md) |
| each rater found that `RuntimeError: seeded after restore` runs the words "after restore" into the message of the exception | [issuecomment-7700805863.md L14, L41, L44](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/yield-line-rating/issuecomment-7700805863.md) |
| under a `raised` line of a test, a line names the innermost frame outside Python's standard library | [the record of one line for each test, L82](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L82) |

## Considered Options

- **A `restore` or a `discard` that raises is a breach with a name and a tier.** Nobody has a reason to suppress it, and a case that purba cannot build prints no bracket either.
- **purba sees nothing beyond the fingerprint.** A `discard` has no fingerprint after it, so a `discard` that raises would give no line.
- **The case fails, as in the runner of the form prototype.** Each expectation of the test held.
- **purba takes no fingerprint after a `restore` that raised, and blocks no case, as the runner of the form prototype does.** A later case fails on the change, and its line names the later case.
- **A fingerprint that raises after `restore` blocks no case, as in the runner of the form prototype.** A later case fails on the change, or its own first fingerprint raises, and each line names the later case.
- **A fingerprint that raises at a reading ends the test's call, as in the runner of the form prototype.** The line blames the code of the test.
- **Fixtures undoes the stocks in the order of their build, as the runner of the form prototype does.** No order of the parameters of `test_join` works. With `url, users`, `Server` stops first, and the `restore` of `Users` raises. With `users, url`, `Users` cannot connect as it opens.
- **Fixtures restores each `Checkpoints` stock first, then discards each `Samples` stock.** It orders the two stocks of `test_join`. Two stocks of one kind, such as a schema and its rows, still have no order.
- **The line of an undo that raises, with no frame under it.** The raters scored it 4.00 on each raise. In the rating, the tester read a `discard` with two identical calls to find the one that raised.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** fixtures, errors

**Fixtures undoes the [stocks](../../CONTEXT.md#stock) of a [case](../../CONTEXT.md#case) in the reverse order of their build, and an undo or a fingerprint that raises is a [project error](../../CONTEXT.md#project-error).**
A stock that the test names first, such as a server, stays up while each later stock undoes.

```python
class Server(Samples[Url], Fingerprints[Url]): ...          # sample starts a database server, discard stops it
class Users(Checkpoints[Url, int], Fingerprints[Url]): ...  # open connects to the server, restore deletes the rows that the case added

def test_join(url: Url = use(Server), users: Url = use(Users)) -> None: ...
```

- **Fixtures builds the inputs of a case in the order of the test's parameters, and the inputs of a fixture before the fixture.** A stock that two paths reach builds once, in the place where fixtures first reaches it. The tester orders the stocks through the order of the parameters. A stock that names another stock in its own `__init__` builds after that other stock, and undoes before it.
- **Fixtures takes the fingerprint after a `restore` right after that `restore`, before it undoes the next stock.** Each later stock undoes first, so the second fingerprint sees the same stocks as the first one did.
- **The reverse order holds at the end of a case, in a [replay](../../CONTEXT.md#replay), after a first [interrupt](../../CONTEXT.md#interrupt), and when a later stock does not build.**
- **Only the process that built a stock undoes it.** A test or a fixture may fork. The child holds a copy of each stock that the case built before the fork, and undoes none of them. It undoes each stock that it built itself.
- **A `restore` or a `discard` that raises is a project error of the case, which keeps its outcome.** It has no name and no bracket. Its line names the stock, the method and the exception. A line under it names the innermost frame outside Python's standard library, as under a `raised` line of a test. The person picked these words after a blind rating, in [issuecomment-7700805863.md L3, L10-L13](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/yield-line-rating/issuecomment-7700805863.md).
- **purba still takes the fingerprint after a `restore` that raised.** A fingerprint that differs from the one taken as the case opened the stock is `stock-left-changed` too. purba then blocks each later case that takes the stock. A fingerprint that does not differ blocks no case.
- **A fingerprint that raises after `restore` is a project error of the case, which keeps its outcome.** purba blocks each later case that takes the stock, because it cannot tell that the stock is clean. The line of this error names the stock and the exception, says "after restore", and has the frame under it. The line of a blocked case names the case that left the stock unchecked, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) asks. The lines of a `restore` and of a fingerprint that raise, and of the blocked case:

  ```text
  tests/test_db.py::test_join passed
  tests/test_db.py::test_join project error: Users.restore raised OperationalError: database is locked
      raised in restore() at tests/test_db.py:31
  tests/test_db.py::test_join project error: Users.fingerprint raised KeyError: 'rows' after restore
      raised in fingerprint() at tests/test_db.py:27
  tests/test_db.py::test_two blocked: tests/test_db.py::test_join left Users unchecked
  ```

  [A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome) gives the layout.
- **A fingerprint that raises before or after a [reading](../../CONTEXT.md#reading) is a project error of the case in place of its outcome.** Its line is `<file>::<name> project error: <stock>.fingerprint raised <exception>`. The row under it is `before purba read <expectation>` or `after purba read <expectation>`, and the line of the frame follows. The person picked these words after a blind rating, in [README.md L62 at 0c5cdd08](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-lines-rating/README.md).

  purba then takes no fingerprint around a later reading of the case, and starts no later fork and no replay of it. A raise of a signal handler of the test still reaches the test. A reading in which a stock changed gives a project error in place of the outcome too.
- **Fixtures still undoes each other stock after a raise.**
- **When the build of a stock raises, fixtures still undoes each stock that the case built before it, and checks each `restore`.** The case is a project error, as for an input that fixtures cannot build. Its line names the stock and the method that raised, as `Late.open raised OSError: down`, and the last line under it names the frame that raised. The person picked these words after a blind rating, in [issuecomment-7733207754.md L3, L15-L16](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/fixture-error-rating-resolution/issuecomment-7733207754.md). A stock whose own `open`, `checkpoint`, `sample` or first fingerprint raised gets no undo, since purba holds no value or no mark of it.
- **A replay gets the same lines, and each names the [expectation](../../CONTEXT.md#expectation) that the replay read.** A raise in a replay's undo, or in a fingerprint after its `restore`, asks for no later replay, as an error of a replay does. The case keeps its outcome, as after the case. A case that got one of the errors above gets no replay.

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds the undo of a stock, and what purba checks after a case.
[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds what a replay builds, undoes and checks.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) gives the case its line, and its order 2 leaves out a raise in a replay's undo or in a fingerprint after its `restore`.

**Downside:**

- **purba decided the kind of the line of an undo that raises before a blind rating,** which [a form that a tester meets is rated blind before it is decided](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) asks for first. The rating scored only its words.
- **The words "after restore" run into the message of the exception,** as `KeyError: 'rows' after restore`. Each rater named it, and the person kept the rated words.
- **A fingerprint that raises after `restore` blocks each later case that takes the stock, even when the stock is clean.**
- **A fingerprint that raises at a reading hides the verdict of that reading.**
- **What a stock's own `sample` or `open` wrote outside the case's temporary directory before it raised stays.** A child that it started is a `process-left-alive` breach, and purba ends the child, as [purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) says.
- **A stock that needs another stock only at its undo, and does not name it in its `__init__`, breaks the undo.** Say `Users.open` returns the url and connects later, and the test names `Users` before `Server`. The build passes, fixtures discards `Server` first, and the `restore` of `Users` raises. The line names only that raise.
- **The undo of the child of a fork prints nothing.** The child ends before it sends what its undo gives. So a `discard` or a `restore` that raises there gives no project error, and a stock that it leaves changed blocks no case.

## Confirmation

`mise run test:wheel` checks in `tests/stock.bats` that fixtures builds the stocks of a case in the order of the test's parameters.
It checks that a stock builds after the stock that its `__init__` names.
It checks that fixtures undoes each stock in reverse order, in a case and in a replay.
In a case, it checks that fixtures takes the fingerprint after a `restore` before the next undo.
It checks that the child of a fork undoes only the stocks that it built.
It checks this for a fork in the test, a fork in a fixture, and a build that stops in the child.

It checks that a build that stops at a later input undoes each stock built before it.
It checks that the line of a fixture or a stock's `open` that raises as the case builds has its frame under it.
It checks that a `restore` or a `discard` that raises is a project error of a case that keeps its outcome.
It checks that a line under each names the frame that raised.
It checks that fixtures still undoes each other stock.
It checks that the frame is the innermost one outside Python's standard library, also when the stock's method calls the function that raised.

It checks that fixtures takes the fingerprint after a `restore` that raised.
A fingerprint that does not differ blocks no case, and one that differs blocks each later case of the stock.
It checks that the line of a fingerprint that raises after `restore` says "after restore", with the frame under it.
Such a fingerprint blocks each later case of its stock, also in another module.
A `restore` that raises, then a fingerprint that raises, gives both lines and the block.
It checks that a `discard` that raises blocks no case.

It checks that a case whose `restore`, `discard` or fingerprint after `restore` raised gets no replay.
It checks that a replay whose undo raised keeps its verdict, and asks for no later replay.
The row under the line of the raise names the expectation that the replay read, and the frame follows it.
It checks that a stock whose `sample` raises only in a replay gives the line of its build.
The row of the expectation and the frame sit under it.
That replay still undoes each stock that it built before, and purba asks for no later replay.

It checks that a `KeyboardInterrupt` that a `restore`, a `discard` or a fingerprint after `restore` raises with no signal is a raise of the undo.
That check applies to an undo the rule of [a `KeyboardInterrupt` that no signal caused is the test's own raise](a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md#decision-outcome).

`tests/interrupt.bats` checks the reverse order after a first interrupt.
It checks that a first interrupt in a `restore` or a `discard` stops that method alone.
It checks that after a first interrupt in the test's call, a `KeyboardInterrupt` that a `restore` raises itself is a raise of the undo.

`mise run test:wheel` checks in `tests/stock_reading.bats` that a fingerprint that raises before or after a reading is a project error in place of the outcome.
It checks that in a case and in a replay.
It checks there the row of the expectation, and the frame under it.
It checks there that a raise of the test's own signal handler in a fingerprint reaches the test.

[A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome) gives the lines of a replay.

## Evidence

- **[prototype-runner](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[replay-undo-decision](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/replay-undo-decision/).** The agent's resolution of [Does fixtures undo each stock after a replay, and check the undo?](https://github.com/kalonji-tools/purba/issues/1498), as it read on 2026-12-13. Its probe runs a `restore` from a second `sqlite3` connection, inside the test's `with conn:` and after its exit.
- **[stock-raise-decision](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/stock-raise-decision/).** The agent's resolution of [What does purba do when the undo or a fingerprint of a stock raises, or a later stock of the case does not build?](https://github.com/kalonji-tools/purba/issues/1505), as it read on 2026-12-13. Its probe runs pytest 9.0.2 on two tests that take a fixture whose teardown raises.
- **[undo-order-question](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/undo-order-question/).** The agent's question [In what order does fixtures undo the stocks of a case?](https://github.com/kalonji-tools/purba/issues/1511), as it read on 2026-12-13. Its probe runs pytest 9.0.2 on a test that takes two fixtures, and prints the order of their teardown.
- **[yield-line-rating](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/yield-line-rating/).** The agent's resolution of [Rate blind the line of a fixture that yields, and the lines of a `restore`, a `discard` or a fingerprint after `restore` that raises](https://github.com/kalonji-tools/purba/issues/1534), as it read on 2026-12-14. It gives the scores of three raters, and the strong and weak points that they wrote.
- **[fixture-error-rating-resolution](../evidence/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error/fixture-error-rating-resolution/).** The agent's resolution of [Rate blind the lines of a parameter of a fixture with no default, a cycle of fixtures, a fixture or a stock's build that raises, a `case(…)` with no name of its own, and two `use(…)` that set one fixture](https://github.com/kalonji-tools/purba/issues/1548), as it read on 2026-12-15. Three raters scored four versions of the lines on six seeds. The person picked the version "both".
