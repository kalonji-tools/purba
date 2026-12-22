# A failure's kind is what the part that first sees it observes

## Context and Problem Statement

The concern [errors](../../LANDSCAPE.md#the-cross-cutting-concerns) keeps apart what a [run](../../CONTEXT.md#run) says about a test and what goes wrong around it.
A kind that no part can tell from another kind cannot travel along the parts diagram.
No check can apply such a kind.
On `main` at `efb4c9c`, purba prints `error` for a test that raised, a module that does not load, and a defect of its own.

| fact | source |
|---|---|
| exit 4 held a test that raised, a module that did not load and a defect of purba, on `main` at `efb4c9c` | [issuecomment-6403261116.md L1, L25-L27](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/failure-shapes-inventory/issuecomment-6403261116.md) |
| six of seven surveyed runners print a test that raised as failed, and only `unittest` sets it apart | [test-runner-failures.md L138 at 56d78a28](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/runner-failure-survey/test-runner-failures.md) |
| pytest names the helpers of its rewrite with a character that no identifier holds, "to avoid clashing" | [pytest's `rewrite.py`](https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/assertion/rewrite.py#L768) |
| PyO3's `PanicException` derives from `BaseException` | [PyO3's `panic.rs`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/panic.rs#L6-L16) |
| each PyO3 extension builds its own `PanicException`, and PyO3 resumes a panic only for the exact type of its own | [PyO3's `exceptions.rs`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/exceptions.rs#L190), [PyO3's `err/mod.rs`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/err/mod.rs#L279-L314) |
| `load` puts a test module in `sys.modules` under its file's name, then looks up `compile` | [`load`](https://github.com/kalonji-tools/purba/blob/efb4c9c/crates/assertion/src/lib.rs#L189-L195) |
| in one blind round, which compares only with itself, with 5 as best: the line of a case whose process purba cannot wait for scores 2.00, 4.00 and 3.00 in three forms, beside pytest's 5.00 and oxitest's 4.00; only the form that scores 4.00 names a cause and a remedy, and the person picked it | [README.md L16-L33 at b3493356](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/unwaited-process-line-rating/README.md#the-form), [issuecomment-7279107741.md L5, L7, L9, L11, L19, L32](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/unwaited-process-line-rating-resolution/issuecomment-7279107741.md) |
| in a later blind round, which compares only with itself, with 5 as best: the words that open the line of a fork that another wait took score 3.00, 4.00 and 4.67 in three forms, beside pytest's 3.67 and oxitest's 3.00; the person picked the form that scores 4.67, which names the test or its module | [README.md L17-L24 at 337603d4](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/README.md#the-form), [issuecomment-7291715083.md L5, L7, L9, L11, L16, L29](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating-result/issuecomment-7291715083.md) |
| a fork that reads an expectation alone, which a wait other than purba's took, prints `[reaped] a wait in the test or its module took the process that purba forked to read <expectation> alone; leave purba's children unwaited` | [load.rs L665-L667 at 424f8308](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-line-code/load.rs#L665-L667) |
| CPython keeps each `after_in_parent` hook of `os.register_at_fork` in one list of the interpreter, with no owner, and runs the whole list after each fork, purba's too | [CPython's `posixmodule.c` L8483-L8510](https://github.com/python/cpython/blob/v3.15.2/Modules/posixmodule.c#L8483-L8510), [L716-L725](https://github.com/python/cpython/blob/v3.15.2/Modules/posixmodule.c#L716-L725), [`fork.rs` L42](https://github.com/kalonji-tools/purba/blob/5b865184/crates/execution/src/fork.rs#L42) |
| a hook that a library registers when the module imports it gets the line of a hook of the module, for a fork and for a replay | [issuecomment-7292450549.md L18, L24, L41, L47](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-fix-probe/issuecomment-7292450549.md), [redteam.txt C5 at 337603d4](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/redteam.txt), from [redteam.sh L43-L55 at 337603d4](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/redteam.sh#L43-L55), on a wheel built from [`de826d50`](https://github.com/kalonji-tools/purba/commit/de826d5060c00d3769c6a235a3bc0c69295e34e3) |
| a replay that the module's wait took prints `a wait in the module took the process that purba forked to read …`, and the test's process prints `a wait in the module took the test's process that purba forked` | [`zygote.rs` L137](https://github.com/kalonji-tools/purba/blob/5b865184/crates/execution/src/zygote.rs#L137), [L676](https://github.com/kalonji-tools/purba/blob/5b865184/crates/execution/src/zygote.rs#L676) |
| purba prints the text of an exception in the line of a fixture that raises | [lib.rs L345 at 951ee6fa](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-raise-line-code/lib.rs#L345) |
| the text of an exception does not hold the suggestion that Python's `traceback` adds, such as `Did you mean: 'test_client'?` | [redteam.txt L1-L3 at 38a980ba](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-error-blind-rating/redteam.txt#L1-L3) |
| pytest prints that suggestion | [rater1_scores.md L33 at 38a980ba](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-error-blind-rating/rater1_scores.md) |
| `TracebackException` prints the suggestion and the notes after the type and the message, and adds the module to the name of a class of a test module | [issuecomment-7768828420.md L144-L146, L151, L206-L207](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/suggestion-and-notes-critique/issuecomment-7768828420.md) |
| after the blind rating of a line with the suggestion and the notes, the person picked the version that adds them | [README.md at 3557256e](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/README.md), [issuecomment-7767406875.md L24, L38](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-rating-resolution/issuecomment-7767406875.md) |
| `client.fetch("/")` gets `Did you mean: 'patch'?`, and a run that follows it exits 0, with 32 cases passed and one `405 Method Not Allowed` page | [rater2_scores.md L44 at 3557256e](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/rater2_scores.md), [redteam.txt L27-L31 at 3557256e](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/redteam.txt#L27-L31), from [redteam.sh L24-L33 at 3557256e](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/redteam.sh#L24-L33) |
| a test that sets `__exit__` on the class of the kit's `raises` or `warns` passes a block that did not raise or warn, on a wheel built from `ed787836` and on one built from `0516bb3f` | [issuecomment-7929986820.md L5, L59-L66, L85-L92](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/patched-exit-probe/issuecomment-7929986820.md) |

## Considered Options

- **A kind is the true cause of a failure.** No part can tell a `NameError` that purba's rewrite causes from one that a typo of the tester causes. So no check can apply the kind.
- **A test that raised gives an error in place of an outcome.** One error then holds a raise, a failed load and a defect of purba. Execution loses the kind.
- **The words purba used: usage error, diagnostic and error inside purba.** A full disk is no usage error. "Diagnostic" names no place to fix. "Error inside purba" is a phrase and not a name.
- **A forged pass is a defect.** `_purba_ran` is not on the [public surface](../../CONTEXT.md#public-surface), so a hand call breaks no promise.
- **A `with` whose entry or cleanup raises is a breach of a test.** The code that the `with` runs raised, so the case fails.
- **A fixture that raises gives its case `raised`.** The raise can come from the code under test that the fixture calls. But the body of the test never ran, and the build of a stock that raises is a project error.

## Decision Outcome

**Reach:** `crates/**` `/CONTEXT.md` `/LANDSCAPE.md`

**Area:** errors

**A failure's kind is what the part that first sees it observes.**
Each part can check an exception class or a branch that it holds.

| kind | what a part sees | the tester fixes it in |
|---|---|---|
| [invocation error](../../CONTEXT.md#invocation-error) | an argument, a path the tester typed, data purba cannot take, a refused write | the command, or where it runs |
| [project error](../../CONTEXT.md#project-error) | a module that purba cannot read, or that does not parse, decode or load, a folder that stage one cannot read, a folder or test file whose path no id can hold, a `pyproject.toml` on the walk to the root that is not TOML, or whose `tool.purba` is not a table, a value of the project's file that a dial refuses, a key under `[tool.purba]` that no dial owns, a test purba refuses to call, a case that selection refuses, a `case(…)` that names no test of its module or has no name of its own, an exception that no test's call raised, a case that checked nothing, an expectation whose two readings differ, a process that purba forked and cannot wait for before it sent what it read, a breach that execution sees as a case runs or after the case, a stock that its `restore` left changed, a stock whose `restore`, `discard` or fingerprint raised, an unused suppression, a function whose name is near `test`, a tag that the project's file does not register or that a test carries twice, a known failure that a test carries twice, a registered tag that no test carries | the tester's code |
| [outcome](../../CONTEXT.md#outcome) | the test's call returned after an expectation ran or [a piece in its body held](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome), or raised, or a `with` of the test raised as it entered or cleaned up, or `skip_if` switched the case off before the call | the code under test, or the test |
| [internal error](../../CONTEXT.md#internal-error) | a panic, an error purba never expects, purba's own `PanicException` that crosses a test's call | a bug report to purba |

The name of each error kind says where the tester fixes the error.

- **A fault of purba that a part sees as another kind keeps the kind that the part sees.** The defect is filed on its own.
- **A test whose call raised has the outcome `raised`.** The test's body ran, so the run can say something about the test. An `AssertionError` when an assert that ran did not hold gives `failed`. A raise from the entry or the cleanup of a `with` of the test gives `failed` when it ends the call. The failed line then names the `with`.

  purba's own `PanicException` is an internal error. Another extension's `PanicException` gives `raised`.
- **An error from a call that purba makes on its own objects is an internal error.** An error while the tester's text compiles or runs belongs to the tester.
- **What the tester typed is the invocation, and what the run finds is the project.** A path that names no test file is an invocation error. A module or a folder that purba cannot read is a project error of that module or folder, and the other files run.
- **A test that purba refuses to call is a project error for that test alone.** Selection sees an `async def`, a `yield`, and a `return` of a value. It sees a parameter with no default of a test with no `case(…)`, and a default of a test with cases. It also sees a decorator that is not purba's or not under purba's own name, and a name bound again. It sees a test name with no `def`, a `def` under a statement, and a test in a class.

  It sees an [expectation](../../CONTEXT.md#expectation) that is neither one comparison nor `not x`, `isinstance(x, T)`, `x.startswith(y)` or `x.endswith(y)`, nor an `all()` or an `any()` of one of these. It sees a comparison with no expected value on either side too. It sees a `startswith` or an `endswith` with no expected value, and an `isinstance` whose type is no class by its name. It also sees a [patch](../../CONTEXT.md#patch) and a mock with no spec in a test's body. It sees an import of pytest in a test module, and an `except` in a test's body that only passes.

  It sees a `raises` or a `warns` that holds two statements or shares its `with`. It sees one that takes a tuple of types, no type, or a value after the type by position too. It also sees a piece that expects its type alone, or whose `match=` is no literal, and a `raises` that holds a `warns`. A [private name](../../CONTEXT.md#private-name) gives a [notice](../../CONTEXT.md#notice) under the case, and no error.

  Execution sees a name that is not callable, and an input that fixtures cannot build. It also sees a parameter of a fixture with no default, and a cycle of fixtures. It sees an async fixture, and a fixture's value that is a coroutine or an async generator. It sees a fixture whose function yields too. It sees a stock whose method is `async` or yields, and a value by position in a `use(…)`.
- **A case that selection refuses is a project error for that case alone.** Selection sees a case that leaves out an input with no default, and a case with the inputs of an earlier case. It also sees a value by position, an input that `*` or `**` unpacks, and a key that the test does not take. It sees a value that is no literal for an input that the test compares to. It sees a value that is no class by its name for an input that an `isinstance` takes as its type.
- **A `case(…)` that names no test of its module, or has no name of its own, is a project error of that module.** It blocks no test. Selection sees a case of a test of another module, and a case of a fixture. It also sees a `case(…)` with no name of its own.
- **A fixture that raises as fixtures builds an input is a project error of its case,** as [the build of a stock that raises](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) is. The body of the test never ran. The line names the fixture and its raise, and the last line under it names the frame that raised, as under a `raised` line. The person picked these words after a blind rating, in [issuecomment-7733207754.md L3, L12-L13](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-error-rating-resolution/issuecomment-7733207754.md).
- **A line that prints the text of an exception adds the suggestion that Python's traceback prints after it,** such as `. Did you mean: 'count'?`. The line of a fixture, a stock's method, a load, a test or a `with` that raised prints the notes of its exception. Each line of each note follows on a line of its own, above the line of the frame. The `(repr raised …)` of an expectation's value keeps the text alone.

  The suggestion and the notes are what [`TracebackException`](https://docs.python.org/3/library/traceback.html#traceback.TracebackException) prints. purba keeps its own name of the type, where Python adds the module. A `SyntaxError` gets no suggestion. After the blind rating in [README.md at 3557256e](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/README.md), the person picked the version that adds them, in [issuecomment-7767406875.md L24, L38](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-rating-resolution/issuecomment-7767406875.md).
- **A breach that execution sees as a case runs, or after the case, is a project error for that test alone.** Execution sees most such breaches in the lines before the first expectation, others at a reading, and others after the case.

  It sees a line that did not run, and a branch that went one way only. It sees a marked assert outside the cleanup of a `with` or inside a reading. It also sees a hook or the warning filters that a statement replaced. It sees a line of the act that runs after a piece. It sees a `with` that swallowed a raise and skipped a line.

  At the reading of an expectation, it sees an `all()` whose reading holds no item, and a name that holds an iterator. At the reading, it also sees an expectation that reads only inputs that no act can change. From the build of the inputs to the undo of the stocks, it sees a warning that the test does not expect.
- **A module that replaced a hook or the warning filters as it loaded is a project error of the module.** Execution sees it at the end of the load, and the error blocks each test of the module. A line of the module that warns as the module loads is a project error of the module too, unless the module suppresses `unexpected-warning`.

A case gets the line of the first of these that it meets. A case that `skip_if` switched off meets none of rows 3 to 8, and its line is `skipped`. It builds no input. A suppression of a check of the practice tier skips its breach, as [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) says.

| order | what the case met | its line |
|---|---|---|
| 0 | a panic, an error purba never expects, or a frame that holds no message, whichever purba read last | an internal error |
| 1 | an interrupt that lands in the test's step or in its replays | `interrupted` |
| 2 | a project error that the test's step or a replay gave, as for a module that did not load, other than what a replay leaves: a changed stock, a temporary directory, a process, or a raise in its undo or in a fingerprint after its `restore` | that project error |
| 3 | an assert, or a raises or a warns that a helper enters, before the first expectation or inside a reading, a hook or the filters replaced, an `all()` of no item, an expectation that read an iterator or only inputs that no act can change, or a line of the act after a piece, whichever came first | a project error |
| 4 | a raise that ends the call, other than the raise of a piece in the test's body that failed | `raised`, or `failed` when a `with`'s entry or cleanup raised it |
| 5 | a line that did not run, a branch that went one way, a `with` that swallowed a raise, a warning that the test does not expect | a project error, each breach joined by `; ` |
| 6 | two readings that differ | a project error |
| 7 | a fork refused, a process that purba forked and cannot wait for before it sent what it read, or a module's process that ended before a replay sent its reading | a project error |
| 8 | a `try` of one path whose statement did not raise, a piece in the test's body that failed, or an expectation that did not hold; no expectation and no such piece ran; or each check held | `failed`, a project error, or `passed` |
| 9 | no facts, as the test's process ended before it sent them | a project error when the module's process ended, else `interrupted` when an interrupt arrived, else `raised` that names the signal or the exit code |

Order 3, order 6 and order 7 hold whether a fork or a replay reads an expectation alone.
[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds the changed stock, the temporary directory and the process that a replay leaves, which order 2 leaves out.
[Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) holds a raise in a replay's undo or in a fingerprint after its `restore`, which order 2 leaves out too.
A [known failure](../../CONTEXT.md#known-failure) then turns the line of order 4 or order 8: `failed` gives `known failure`, and `passed` gives `failed`, as [a known failure is an outcome, and fails its case once each expectation holds](a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md#decision-outcome) says.

- **A process that purba forked and cannot wait for before it sent what it read gives a line that names its kind.** When a wait took a fork that reads an expectation alone, purba prints `<file>::<name> project error: [reaped] a wait in the test or its module took the process that purba forked to read <expectation> alone; leave purba's children unwaited`. A hook of the test and a hook of the module run in one process. purba cannot tell which one waited, so the line names the test and the module. Where the module's wait took a replay, the line says `a wait in the module` in place of `a wait in the test or its module`. Where the module's wait took the test's own process, the line says `a wait in the module took the test's process that purba forked`, and names no expectation.

  [A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) requires the kind. The raters scored the line of a fork that a wait in the test took, and the line of the test's process, in [README.md L23-L24 at b3493356](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/unwaited-process-line-rating/README.md#the-form). Later raters scored the words that open the line of a fork, in [README.md L17 at 337603d4](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/README.md#the-form). They scored them for a hook of the test and for a hook of the module, as [README.md L6 at 337603d4](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/README.md#the-blind-rating-of-the-words-that-open-the-line-of-a-fork-that-another-wait-took-never-merge) says.
- **A thread's exception is a project error of the test or the load that left the thread alive.** A thread with no such owner charges the test or the load that runs in its process when the thread raises. After a test returns, its process joins each thread that is not a daemon. Such a thread charges that test. The test keeps its outcome, and a load that succeeds still succeeds. A `threading.Thread` that raises `SystemExit`, and not a subclass of it, gives no error, because CPython prints none.

  [A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) gives the outcome `raised` to a test when a thread's call to `os._exit` ends its process. It fails a load when such a call ends the load's process. It names the exception of a load that the first interrupt lands in. [Of the exceptions CPython ignores, only a thread's is a project error](of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md#decision-outcome) charges the exception of a thread that `_thread` starts to the test or the load that runs.
- **That no test ran is no kind.** [A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) holds its code.
- **A module named after a loaded module is a project error.** The tester fixes it by a new name for the file. Assertion sees the name before it loads the module.
- **The text of an internal error names the part that found it.**
- **An interrupt is no kind of failure.** [An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) holds what an interrupt stops. [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) gives the test that the interrupt lands in the outcome `interrupted`, whether its call then passes, fails or raises. [The interrupt record's Downside](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) names exceptions, as when the parent's ignore or mask holds an interrupt signal.

The figure shows each part and the kinds that it first sees.

```mermaid
flowchart LR
  command["command"] -- "an argument it cannot take" --> invocation["<b>invocation error</b>"]
  selection["selection"] -- "a term of the run's query that names nothing" --> invocation
  query["query"] -- "a query nested too deep, a query that does not parse" --> invocation
  reporting["reporting"] -- "a refused write" --> invocation
  command -- "a pyproject.toml that is not TOML or whose tool.purba is not a table, a key under [tool.purba] that no dial owns" --> project["<b>project error</b>"]
  parsing["parsing"] -- "a module that it cannot read, a syntax error, a module that it cannot decode" --> project
  selection -- "a folder that stage one cannot read, a path that no id can hold, a value of test-files or of tags that it refuses" --> project
  selection -- "a decorator that is not purba's or not under its own name, a condition of skip_if that is a literal, a name bound again, a test name with no def, a def under a statement, a test in a class, an async def, a yield, a parameter with no default of a test with no case(), a default of a test with cases, a case that leaves out an input with no default, a case with the inputs of an earlier case, a value by position in a case(), an input that * or ** unpacks, a key that the test does not take, a value of a case that is no literal or no class by its name, a case() of a test of another module, a case() of a fixture, a case() with no name of its own, a returned value, an expectation that is not one comparison, one of four forms, or an all() or any() of one of these, or that has no expected value or no class by its name, a patch, a mock with no spec, an import of pytest, an except that only passes, a piece of two statements, a piece that shares its with, a piece of a tuple, of no type or of a value by position, a piece of its type alone, a match= that is no literal, a raises that holds a warns, a fault of a purba comment, an unused suppression, a tag that the project's file does not register or that a test carries twice, a known failure that a test carries twice, a registered tag that no test carries, a function whose name is near test, a key of the platform that names no system, a query of a platform that does not parse, a tag(), a name(), a call or the id of a test in it, a term of it that names nothing" --> project
  query -- "an alias that names itself" --> project
  assertion["assertion"] -- "a module that does not load, a module named after a loaded module" --> project
  fixtures["fixtures"] -- "a stock that its restore left changed, a stock whose restore, discard or fingerprint after restore raised" --> project
  execution["execution"] -- "a name that is not callable, an input that fixtures cannot build, a parameter of a fixture with no default, a cycle of fixtures, an async fixture, a fixture's value that is a coroutine or an async generator, a fixture whose function yields, a stock whose method is async or yields, a value by position in a use(), a thread's exception, a case that checked nothing, a fork refused, a process that purba forked and cannot wait for before it sent what it read, an expectation whose two readings differ, a line not run, a branch one way, an assert before the first expectation or inside a reading, a hook or the filters replaced, a with that swallowed a raise, an all() of no item, an iterator that an expectation reads, an expectation that reads only inputs that no act can change, a line of the act after a piece" --> project
  execution -- "passed, failed, raised, known failure, skipped, interrupted" --> outcome["<b>outcome</b>"]
  execution -- "purba's own PanicException" --> internal["<b>internal error</b>"]
  every["every part"] -- "a panic, an error purba never expects" --> internal
```

**Downside:**

- **A test can call `_purba_read` itself, and forge a pass.** It reaches it through `globals()`, or through `getattr` on `sys.modules`, so execution sees an ordinary pass. A test can reach pytest's helpers in the same way.
- **A test can forge a piece that held, too.** It can set `__exit__` on the class of the kit's `raises` or `warns`, so its block passes when it does not raise or warn.
- **A fault of purba that a part sees as a failed assert shows as failed.** The tests of each part guard against it.
- **A tester who knows pytest must learn the words again.** pytest prints a raise in a test's call as failed. It calls a raise outside the call an error.
- **A daemon thread that is alive when the process of its test ends gives no line.** The run can exit 0.
- **A library that replaces `threading.excepthook` and puts it back inside one call hides a thread's exception from purba.** The thread is a `threading.Thread` that raises during that call. purba sees a hook replaced only after a statement of the test before its first expectation, and as the module loads. A hook that a reading replaces hides each later thread's exception too.
- **A hook that a library registers gets the line of a hook of the module.** A library can register a hook when the module imports it. Its wait is in neither the test nor the module.
- **Python's suggestion can point the wrong way.** `client.fetch("/")` gets `Did you mean: 'patch'?`. A tester who follows it gets a run that passes, with a check that reads a `405 Method Not Allowed` page.

## Confirmation

`mise run test:rust` checks that a test that selection refuses, and a module that does not parse or load, prints a project error.
It checks that a module that purba cannot read, and a `pyproject.toml` on the walk that is not TOML, print a project error.
`mise run test:rust` checks that a thread's exception charges the test or the load that left the thread alive.
`mise run test:rust` checks that each order of the table beats the order below it.

`mise run test:wheel` checks that a path that names no test file, and a stdout that takes no write, print an invocation error.
It checks that a folder that stage one cannot read prints a project error, and the other files run.

`mise run test:wheel` checks that each breach that execution sees as a case runs prints a project error, except [a reading that changed a stock](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome).
It checks that a `with` whose entry or cleanup raised prints `failed`.
It checks that a module that its encoding cannot decode prints a project error.
It checks that a module named after a loaded module prints a project error.
It checks each of the three `[reaped]` lines.

`mise run test:wheel` checks in `tests/use.bats` that a fixture that raises prints a project error that names it, and its frame on the line under it.
It checks that a fixture that raises only in a replay prints the same line, with the row of its expectation above the frame.
It checks the refusal of a fixture whose value is a coroutine only in a replay.

`mise run test:wheel` checks in `tests/exception_words.bats` that a line that prints an exception adds Python's suggestion.
It checks that the line of a fixture, a stock's method, a load, a test and a `with` that raised prints each note.
`mise run test:rust` checks that the notes keep each empty line, and that a `SyntaxError` gets no suggestion.
No command checks the rest of this record.

[A case of each kind checks that no failure prints as another kind](a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md#decision-outcome) names the gate of the kinds.

[An error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says what each kind stops.
[A panic inside a test gives that test an internal error](a-panic-inside-a-test-gives-that-test-an-internal-error.md#decision-outcome) says how execution sees a panic that a test catches.
[A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) gives each kind its exit code.
[A module that binds a name purba adds is a project error](a-module-that-binds-a-name-purba-adds-is-a-project-error.md#decision-outcome) says what purba does with a module that binds the name of its hook.

[A test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says how a test names its inputs.
[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) says what a test returns, and which part refuses a test that breaks it.
[A test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) says which decorators and bindings selection refuses.

## Evidence

- **[runner-failure-survey](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/runner-failure-survey/).** A survey of which failures the users of seven test runners meet, and which of them purba can meet. It counted issues in each runner's tracker, read its source, ran small suites that fail, and read oxitest's fix history.
- **[unwaited-process-line-rating](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/unwaited-process-line-rating/).** The report of a blind rating of three forms of the line of a process that purba cannot wait for. Three raters, each in a fresh context, scored three builds that differed only in that line, beside pytest and oxitest.
- **[reaped-fork-words-rating](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating/).** The report of a blind rating of three wordings of a reaped fork's line, and its probe. Three raters, each in a fresh context, scored three builds that differed only in the words that open it. A script then probed afresh the claims that decided the scores.
- **[reaped-fork-line-code](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-line-code/).** Assertion's load module, which runs a rewritten test module in Python and writes the line of a reaped fork. It is the module after a fix that named the test or its module in a reaped fork's line.
- **[fixture-raise-line-code](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-raise-line-code/).** Fixtures' library module, which builds the inputs that a test names, and the line of a fixture that raises. Its last change made it print the rated words of a fixture's refusals.
- **[fixture-error-blind-rating](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-error-blind-rating/).** Rater 1's report and a probe's output, from a blind rating of a fixture's refusal and raise lines. Three raters, each in a fresh context, seeded six faults one at a time, and scored four versions. A script ran each seed afresh in each version, to probe the claims that the raters shared.
- **[raise-suggestion-blind-rating](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-blind-rating/).** The report, rater 2's scores and a probe of a blind rating of raise lines, with and without Python's suggestion. Three raters, each in a fresh context, seeded six faults one at a time, and scored three versions. A script ran each seed afresh in each version, to probe the claims that the raters shared.
- **[failure-shapes-inventory](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/failure-shapes-inventory/).** The agent's inventory of failure shapes on the map [Wayfinder: purba's errors, telling each kind of failure apart from the first part that sees it](https://github.com/kalonji-tools/purba/issues/652), as it read on 2026-10-25. A subagent ran each shape on the wheel built from `efb4c9c`.
- **[unwaited-process-line-rating-resolution](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/unwaited-process-line-rating-resolution/).** The agent's resolution of [A test that ignores SIGCHLD makes each reading alone hold, so a case whose readings differ passes](https://github.com/kalonji-tools/purba/issues/1300), as it read on 2026-11-30. Three raters scored three builds that differ only in the line of a case whose process purba cannot wait for. The person picked B, the only form that names a cause and a remedy.
- **[reaped-fork-words-rating-result](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-words-rating-result/).** The agent's report of a rating on [A hook of the module that takes a fork of the test's process gets a line that names the test](https://github.com/kalonji-tools/purba/issues/1346), as it read on 2026-11-30. Three raters scored three builds that differ only in the words that open the line of a fork that a hook took. The person picked C, which names the test or its module.
- **[reaped-fork-fix-probe](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/reaped-fork-fix-probe/).** The agent's probe on the pull request [fix(assertion): name the test or its module in a reaped fork](https://github.com/kalonji-tools/purba/pull/1348), as it read on 2026-11-30. It shows that a hook of a library gets the line of a hook of the module, on a wheel built from `de826d50`.
- **[suggestion-and-notes-critique](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/suggestion-and-notes-critique/).** The agent's test critique on the pull request [feat: print the suggestion and the notes of an exception](https://github.com/kalonji-tools/purba/pull/1574), as it read on 2026-12-16. Its probes run Python's `traceback`, not purba, on CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10 free-threaded.
- **[raise-suggestion-rating-resolution](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/raise-suggestion-rating-resolution/).** The agent's resolution of [How do raters who know nothing of the design score a line that prints an exception with the suggestion that Python adds, such as `Did you mean`?](https://github.com/kalonji-tools/purba/issues/1561), as it read on 2026-12-16. Three raters scored three versions that differ only in the words of an exception. The person picked "python", and kept Python's wrong guess as a Downside.
- **[patched-exit-probe](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/patched-exit-probe/).** The agent's probe on the pull request [refactor: let the kit say which piece a class is](https://github.com/kalonji-tools/purba/pull/1713), as it read on 2026-12-21. On wheels from two commits, a test that patches `__exit__` of `raises` or `warns` passes a block that did not raise or warn.
- **[fixture-error-rating-resolution](../evidence/a-failures-kind-is-what-the-part-that-first-sees-it-observes/fixture-error-rating-resolution/).** The agent's resolution of [Rate blind the lines of a parameter of a fixture with no default, a cycle of fixtures, a fixture or a stock's build that raises, a `case(…)` with no name of its own, and two `use(…)` that set one fixture](https://github.com/kalonji-tools/purba/issues/1548), as it read on 2026-12-15. Three raters scored four versions of the lines on six seeds. The person picked the version "both".
