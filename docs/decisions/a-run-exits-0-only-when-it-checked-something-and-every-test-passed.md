# A run exits 0 only when it checked something and every case passed or is a known failure

## Context and Problem Statement

An [integrator](../../CONTEXT.md#integrator) reads the exit code of a [run](../../CONTEXT.md#run), and reads 0 as clean.
[The landscape](../../LANDSCAPE.md#the-quality-priorities) says that purba never shows `unknown` as clean.
The exit code joins the [public surface](../../CONTEXT.md#public-surface).
[A pinned candidate decides when a milestone is done](a-pinned-candidate-decides-when-a-milestone-is-done.md#decision-outcome) leaves it to review alone.
[A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md) holds how a run starts.

| fact | source |
|---|---|
| a console script passes the integer its function returns to `sys.exit` | [the entry points specification](https://github.com/python/packaging.python.org/blob/d1ad4ad3d6d6f3a3582e4c6b8a1b6f8284f4cb3b/source/specifications/entry-points.rst?plain=1#L125-L142) |
| CPython exits 1 when an exception leaves the file it runs | [CPython's `main.c`](https://github.com/python/cpython/blob/v3.15.0/Modules/main.c#L437-L439), [its exit code](https://github.com/python/cpython/blob/v3.15.0/Modules/main.c#L122-L128) |
| PyO3 turns a Rust panic into `PanicException`, which derives from `BaseException` and not from `Exception` | [PyO3's `PanicException`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/panic.rs#L6-L16) |
| clap exits 2 on a usage error | [clap's exit codes](https://github.com/clap-rs/clap/blob/v4.6.7/clap_builder/src/util/mod.rs#L26-L32) |
| pytest exits 0 when its tests pass, 1 when a test fails, 2 when it is interrupted, 3 on an internal error, 4 on misuse, and 5 when it finds no test | [pytest's `ExitCode`](https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/config/__init__.py#L101-L120) |
| pytest 9.0.3 reports a test that raises `ValueError` as failed, and exits 1 | [issuecomment-6318260548.md L3, L11-L12, L30, L32](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/pytest-exit-code-probe/issuecomment-6318260548.md) |
| `os._exit` exits at once, with no cleanup handler, and should normally be called only in the child of a fork | [CPython's `os.rst`](https://github.com/python/cpython/blob/v3.15.0/Doc/library/os.rst?plain=1#L4955-L4963) |
| a child that `multiprocessing` forks ends with `os._exit` | [CPython's `popen_fork.py`](https://github.com/python/cpython/blob/v3.15.0/Lib/multiprocessing/popen_fork.py#L81-L90) |
| a test that calls `os._exit(0)`, `std::process::exit(0)` or `process.exit(0)` after another test failed ends pytest, `unittest`, `cargo test` and Jest with 0 | [exit-codes.md L120-L123 at 9b3fcc44](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/runner-exit-code-survey/exit-codes.md) |
| Go panics when a test calls `os.Exit(0)`, and on no other code | [Go 1.16 notes](https://go.dev/doc/go1.16#go-test), [Go's `proc.go`](https://github.com/golang/go/blob/go1.27.3/src/os/proc.go#L62-L68) |
| Vitest throws when a test calls `process.exit`, with any code | [Vitest's `base.ts`](https://github.com/vitest-dev/vitest/blob/v5.0.5/packages/vitest/src/runtime/workers/base.ts#L33-L38) |
| `faulthandler` calls the C `_exit(1)` when its timer fires with `exit=True` | [its docstring](https://github.com/python/cpython/blob/v3.15.0/Modules/faulthandler.c#L798-L799), [the call](https://github.com/python/cpython/blob/v3.15.0/Modules/faulthandler.c#L713-L723) |
| CI, a pre-commit hook and `make` fail on any code other than 0, and `git bisect run` skips a commit on 125 | [exit-codes.md L9-L13 at 9b3fcc44](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/runner-exit-code-survey/exit-codes.md#answer) |
| in a measured bisect, a runner fault that exited 4 made `git bisect run` blame the wrong commit, and 125 found the right one | [exit-codes.md L14 at 9b3fcc44](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/runner-exit-code-survey/exit-codes.md#answer) |
| no surveyed checking tool gives a digit of an exit code a meaning | [exit-code-encodings.md L263 at c3cdcec4](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/exit-code-encoding-survey/exit-code-encodings.md#what-this-means-for-purba) |
| SMTP gives its second digit a meaning, and only 5 codes were left for mail system errors | [exit-code-encodings.md L161 at c3cdcec4](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/exit-code-encoding-survey/exit-code-encodings.md) |
| Bazel says that infrastructure decides from the exit code whether to retry a request | [exit-code-encodings.md L217 at c3cdcec4](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/exit-code-encoding-survey/exit-code-encodings.md) |
| `timeout` and `env` exit 125 when they fail themselves | [exit-code-encodings.md L122 at c3cdcec4](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/exit-code-encoding-survey/exit-code-encodings.md) |
| on `main` at `b2e363ab`, no record chooses the exit code of a skipped test | unmeasured: no command decides which record chooses a code |

## Considered Options

- **`unknown` exits 1, as a failed test does.** An integrator could not tell a test that found a defect from a test that checked nothing.
- **A case in which no expectation ran is `unknown`, and the run exits 2.** A test that checks nothing then reads as a run with no test.
- **A run with no test exits 0.** It reads as clean, and the run checked nothing.
- **An error that `_main` does not catch.** It exits 1, so an internal error reads as a failed test.
- **A test that raised exits 1, as a failed test does.** An integrator could not tell a test whose assert found a defect from a test whose code raised.
- **A test that raised exits 3.** 3 says that the run did not finish, but the run goes on past the test.
- **A test that calls `os._exit` ends the run with its code, and the Downside names it.** With 0, the run reads as clean though an earlier test failed.
- **Only `os._exit(0)` makes the test raise, as in Go.** Another code becomes the exit code of the run, so `os._exit(1)` reads as a failed test.
- **A guard takes the place of `os._exit` in purba's process.** A test that exits by `posix._exit`, `ctypes` or the C code of an extension still ends the run with its code. A thread that calls `os._exit` after its test charges the next test.
- **A digit names the kind, and a second digit names the failure.** No surveyed tool gives a digit a meaning. SMTP's second digit ran out of codes.
- **Each kind has a code of its own.** No surveyed tool that reads an exit code tells a test that raised apart from a project error.
- **Only the line that purba prints names the kind, and 3 and 4 each hold several kinds.** An internal error then reads as an invocation error or as a test that raised.
- **A failed test comes first in the order.** A run with a failed test and a panic inside another test then exits 1, which reads as a failed test.
- **Command reads its argument without clap.** Its reason, that clap exits 2 on a usage error, holds for `get_matches_from` only. A probe of clap 4.6.7, in [issuecomment-6876192563.md L149, L156, L158-L165](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/crate-shortlists/issuecomment-6876192563.md), shows that `try_get_matches_from` returns the error, and command then chooses the code.

## Decision Outcome

**Reach:** `crates/**`

**Area:** reporting

**A run exits 0 only when at least one [case](../../CONTEXT.md#case) ran and every case that ran passed or is a [known failure](../../CONTEXT.md#known-failure).**

```mermaid
flowchart TD
  internal{"an internal error?"} -- yes --> c125["125"]
  internal -- no --> invocation{"an invocation error?"}
  invocation -- yes --> c3["3"]
  invocation -- no --> failed{"a case failed?"}
  failed -- yes --> c1["1"]
  failed -- no --> raised{"a case raised, timed out or gave no outcome, or a part saw a project error, such as a case that checked nothing?"}
  raised -- yes --> c4["4"]
  raised -- no --> none{"no case ran?"}
  none -- yes --> c2["2"]
  none -- no --> c0["0: at least one case ran, and every case that ran passed or is a known failure"]
```

- **A case in which no expectation and no piece in the test's body ran gives a project error, and the run exits 4.** The case checked nothing, so the run never reads as clean. Exit 4 also tells it from a failed case. A piece in the test's body that held is a check, as [a test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) decides.
- **A known failure counts as a case that ran, and a known failure that passed counts as a failed case.** [A known failure is an outcome, and fails its case once each expectation holds](a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md#decision-outcome) holds both.
- **A skipped case did not run, and never fails a run.** A run in which `skip_if` switched off every case exits 2, as a run in which no case ran.
- **An internal error has a code of its own, 125.** `git bisect run` and a system that retries each ask whether the tool itself failed. On 125, `git bisect run` skips the commit, and does not blame it. The line that purba prints names each kind.
- **The order puts an internal error first, then an invocation error, then a failed case.** An internal error never comes after a failed case. A failed case still comes before what the run could not check.
- **Command gives the code of each error that stops a run, and `_main` returns it.** An invocation error gives 3. Command gives 125 when purba cannot write stdout, or cannot write or remove `.purba/failed.q`, after an internal error. `_main` gives 3 for an error before command runs. It catches a panic at its boundary, and returns 125.
- **Command's argument parser returns each error, and never ends the process.** A parser that ends the process picks its own code. The Context shows one that picks 2, which means here that no case ran.
- **An interrupted run dies by its signal, and takes none of the codes 0, 1, 2, 3, 4 and 125.** [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) holds how it ends.
- **A test whose process exits before its outcome has the outcome `raised`.** [Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), so a call to `os._exit`, `posix._exit`, `ctypes` or the C code of an extension ends only that process. A call from a thread, or one whose error the test catches, counts too. The line names the exit code, even when the code is 0. A load whose process exits fails that load, unless a first interrupt arrived before the process ended. A test that the first interrupt lands in has the outcome `interrupted` instead, as [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says.

  A case that its time limit stopped has the outcome `timed out` instead, as [at its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says.

[Reporting renders the exit code, and command returns it](reporting-renders-the-exit-code-and-command-returns-it.md#decision-outcome) holds which part renders the code.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds each kind of failure.

**Downside:**

- **pytest exits 2 for an interrupted run, and purba exits 2 for a run in which no case ran.** An integrator that reads pytest's codes misreads purba's 2.
- **An integrator cannot tell a test that raised from a project error by the code.** A run with either exits 4. The line tells them apart.
- **A crash before `_main` exits 1, as a failed test does.** CPython exits 1 when `import purba` fails.
- **A wrapped run's 125 can be the wrapper's.** `timeout` and `env` exit 125 when they fail themselves.
- **By the code, an integrator cannot tell a run in which `skip_if` switched off every case from a run with no case.** Both exit 2. The count tells them apart.
- **A thread that calls `os._exit` after its test wrote its outcome changes no outcome.** The process of that test then ends before it joins its other threads.
- **Nothing refuses a call of an argument parser that ends the process.** Only a reviewer finds a call such as `get_matches_from`.

## Confirmation

`mise run test:rust` checks that reporting renders the first of 125, 3, 1, 4, 2 and 0 that a tally of the run meets.
It also checks that a call to `os._exit` while a module loads fails the load, though the module catches it.
It checks that a child that a test forks exits with its own code, whether the call names `status` or not.
It checks that command returns 1 for a module with a failed test, and returns 2 for a module with no test.
It checks that command returns 2 for a module in which `skip_if` switches off every case.

`mise run test:wheel` checks that the installed `purba` exits 1 on `test_a.py`, 3 on an invocation error, and 125 when the `fault` wheel panics.
It checks that a test whose process exits 0 before its outcome prints `raised`, and that the run exits 4.
It checks that a call to `os._exit` from a thread that `_thread` starts prints the test as `raised`, and no project error.
[bats tests the installed wheel from outside purba](bats-tests-the-installed-wheel-from-outside-purba.md#decision-outcome) decides what `mise run test:wheel` runs.

`tests/kinds.bats` checks 1, 3, 4 and 125 on the installed wheel, with one case of each kind.
It checks that a test that states no expectation prints a project error, and that the run exits 4.

## Evidence

- **[runner-exit-code-survey](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/runner-exit-code-survey/).** A survey of what the exit codes of seven test runners tell the program that runs them. It read the source or documents of each runner and integrator, and ran small fixtures under each runner.
- **[exit-code-encoding-survey](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/exit-code-encoding-survey/).** A survey of how linters and other checking tools say more than pass and fail in an exit code. It read each tool's source at its newest tag, and ran most of the tools on small fixtures.
- **[pytest-exit-code-probe](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/pytest-exit-code-probe/).** The agent's probe on [Does purba refuse each error at the earliest part that can see it?](https://github.com/kalonji-tools/purba/issues/608), as it read on 2026-10-21. It runs pytest 9.0.3 on Linux on `test_run.py`, which holds four tests, and on `test_load.py`, which raises at import. It shows what pytest prints, and the exit code of each run.
- **[crate-shortlists](../evidence/a-run-exits-0-only-when-it-checked-something-and-every-test-passed/crate-shortlists/).** The agent's shortlists on [Which crates go on the shortlist of each part not designed yet?](https://github.com/kalonji-tools/purba/issues/962), as they read on 2026-11-14. Each part not designed yet gets a shortlist for each of its needs, and no shortlist picks a crate. The comment also holds a probe of clap 4.6.7.
