# An exception that CPython ignores is a project error

## Context and Problem Statement

[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) makes a thread's exception a project error.
CPython hands the exception of a thread that `_thread` starts to `sys.unraisablehook`.
It hands that hook other exceptions that no code can catch, too.
No other record says which of them are a project error. That is a judgement.

| fact | source |
|---|---|
| on `main` at `03d2170`, when a thread that `_thread` starts raises in a test, purba prints `passed` for the test, and the run exits 0 | [issue-816.md L16-L40](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/thread-exception-task/issue-816.md) |
| `sys.unraisablehook` also takes the exception of a `__del__`, a weakref callback, a generator that closes, and an `atexit` function | [issuecomment-6739544129.md L20-L24](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/thread-exception-task/issuecomment-6739544129.md) |
| on `main` at `041fe17c`, a case whose `__del__` raises passes, and the run exits 0 | [`main.txt` L71-L85 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-scenarios/main.txt) |
| in six suites under pytest, none of the 26,595 cases that pass gave such an exception; the count leaves out an import and the end of a process | [`result.txt` L1-L8 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/passes-that-ignore/result.txt), [`README.md` L3](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/passes-that-ignore/README.md) |
| on how surely the screen tells that the test left a fault, each of the three forms of purba scored 5.00, pytest 2.83 and oxitest 2.11; on what the line tells, the form of this record scored 4.33, and the other two 3.39 and 3.17 | [`means.txt` L62-L71 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-rating/means.txt) |
| on CPython 3.12, the prototype gave `[unexpected-warning]` for a file that CPython closes on a full disk | [`3.12.test_mine.rater3.txt` L1-L2 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-rating/3.12.test_mine.rater3.txt) |
| on `main` at `041fe17c`, a warning of an object that the load left in a cycle refuses each test of the module | [`main.txt` L49-L51 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-scenarios/main.txt) |
| one `gc.collect()` took 0.7 ms with 5,342 objects, and 8.8 ms with 28,833 | [`collect.txt` L1-L3 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/passes-that-ignore/collect.txt) |
| the message of a call to `sys.unraisablehook` from a thread that `_thread` starts begins with `Exception ignored in thread started by` | [CPython 3.12 `_threadmodule.c`](https://github.com/python/cpython/blob/v3.12.0/Modules/_threadmodule.c#L1088) and [`errors.c`](https://github.com/python/cpython/blob/v3.12.0/Python/errors.c#L1646), [CPython 3.14 `_threadmodule.c`](https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L365-L366) |
| from CPython 3.13 on, that call carries no object | [CPython 3.13 `_threadmodule.c`](https://github.com/python/cpython/blob/v3.13.0/Modules/_threadmodule.c#L343-L344) and [`errors.c`](https://github.com/python/cpython/blob/v3.13.0/Python/errors.c#L1680-L1688) |
| CPython drops a `SystemExit`, or a subclass of it, that such a thread raises, and calls no hook | [CPython 3.12 `_threadmodule.c`](https://github.com/python/cpython/blob/v3.12.0/Modules/_threadmodule.c#L1083-L1086), [CPython 3.14 `_threadmodule.c`](https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L359-L363) |

## Considered Options

- **No exception on `sys.unraisablehook` is a project error.** One exception is then a project error in a `threading.Thread`, and no error in a thread that `_thread` starts. The run can then exit 0.
- **The end of the run counts each such exception, and refuses no case.** The run can then exit 0.
- **Only the text of the case shows the exception.** The case reads as a pass, and the run can exit 0.
- **The line names the function that the traceback starts in as the one that raised.** Where C code raises, as for a file that CPython closes on a full disk, that is false.
- **The line names the line of the test first, as `unexpected-warning` does.** It scored lowest of the three forms on what the line tells.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** errors, strictness

**An exception that CPython ignores is a project error of its case or of its load, `[ignored-exception]`.**
The person picked it over a count at the end of the run, and over the text alone.
So the count of the run names the exception as a project error, and the run does not exit 0.

```text
test_post.py::test_announces_a_word project error: [ignored-exception] Connection.__del__ raised RuntimeError: the connection to db-1 was never closed (shop/post.py:18) at line 5 of the test, and Python ignored it
```

| where it came from | the words after `[ignored-exception]` |
|---|---|
| a function in Python | `<function> raised <error> (<file>:<line>) <when>, and Python ignored it` |
| CPython's own code, such as a file that it closes on a full disk | `<error> came <when>, while finalizing file <...>, and Python ignored it`; on CPython 3.13, `in <...>` stands in place of `while finalizing file <...>` |

| when | its words |
|---|---|
| a line of the test led to it | `at line 5 of the test` |
| a line of a fixture, or of a stock's method | `at line 23 of shelf`, `at line 21 of Drawer.restore` |
| no line of the test led to it, as in a thread, or as the call lets go of its variables | `in the call of the test` |
| no line of a fixture, or of a stock's method, led to it | `in shelf`, `in Drawer.restore` |
| no fixture ran yet in the build, or no method in the undo | `as its inputs were built`, `as its stocks were undone` |
| purba lets go of the inputs after the undo, or the test's process ends | `as its process ended` |
| the module loads | `as the file loaded` |

- **The place is the innermost frame outside Python's standard library.** With no such frame, the line names no place.
- **Two exceptions join by `; `, and two exceptions with the same words show once.**
- **A raise that ends the call wins.** The case is `raised`, and the ignored exception shows only below `wrote:`. The check joins row 5 of [the order of a case's line](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome), beside `unexpected-warning`.
- **The line hides whether the assert held.** So a failed assert and a known failure get this line too, as with each breach of row 5.
- **An ignored exception that comes after the undo gets a line of its own.** The case keeps its outcome, and the project error stands beside it. So a case with one ignored exception in its call and one after its undo gets two lines.
- **The check sits in the practice tier.** A suppression with a reason lets the case pass, and the exception then shows under the case.
- **A process that reads an expectation alone, and a replay, add no line.**
- **An ignored exception in the load is a project error of the module, and blocks each of its tests.** A module's suppression lets them run, as it does for `unexpected-warning`. A load that also gives an unexpected warning names both in one line, joined by `; `.
- **purba collects garbage once as a load ends.** The load can leave an object in a cycle. Otherwise CPython collects it later, in the process of each test, and purba charges each test of the module. purba also collects once before it loads the first module. So what Python's own start left in a cycle charges no module.
- **purba keeps the exception, and CPython's own hook still prints the call.** [An interrupt puts back no more than a normal end does](an-interrupt-puts-back-no-more-than-a-normal-end-does.md#considered-options) rejects a hook that hides the error of a test's `atexit` function.

An exception that ends a thread that `_thread` starts gets the line of a thread's exception, and no check:

- **purba tells a call to `sys.unraisablehook` from such a thread by CPython's message.** A call whose message begins with `Exception ignored in thread started by` comes from such a thread. purba cannot tell such a thread by the object of the call, because a newer CPython gives no object.
- **A call from such a thread charges the test or the load that runs when the thread raises.** The call carries no thread, so purba cannot find the test or the load that left the thread alive.
- **A `SystemExit`, or a subclass of it, from such a thread gives no error.** CPython drops it and calls no hook.

**Downside:**

- **purba does not see an object in a cycle that nothing collects before the process ends.** A test that leaves such an object passes.
- **An exception that CPython ignores as the module's own process ends charges nothing.** No case and no load runs then. Its text stands alone after the last case, and the run can exit 0.
- **The line does not name the function that forgot the cleanup.** A rater asked for it on three files ([`rater2.md` L59 at `1bef8bd8`](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-rating/rater2.md)).
- **One suppression covers each ignored exception of its test,** also a new one.
- **An ignored exception of a fork hook that a module adds charges no case.** It comes before the case starts. CPython's message still shows below the line of the case.
- **On CPython 3.12, purba gives `[unexpected-warning]` for a file that CPython closes on a full disk.** So purba refuses the case there too, under another name.
- **Each run and each load of a module pays for one collection.** The row of `gc.collect()` gives the time.
- **A CPython that changes the message of a thread that `_thread` starts gives its exception the words of this check.** A suppression could then let it pass.
- **A library that replaces `sys.unraisablehook` and puts it back inside one call hides an exception from purba.** purba sees a hook replaced only after a statement of the test before its first expectation, and as the module loads. A hook that a reading replaces hides each later exception too.
- **No rating scored the words for a fixture, a stock, a thread, a load or the end of a process.** The raters were three agents of one model, and each screen named its tool.
- **No probe ran on macOS.**

## Confirmation

In `tests/ignored_exception.bats`, `mise run test:wheel` checks the words of the two tables of the Decision Outcome.
It also checks the order of a case's line, and two exceptions joined by `; `.
It checks there a load, a cycle, a replay, an input, and an interrupt that lands in a `__del__`.
No command checks `as its inputs were built`, `as its stocks were undone`, and the words for a file on a full disk.

In `tests/strictness.bats`, it checks the refusal, and a suppression with a reason.
In `tests/skeleton.bats`, it checks the project error of a thread that `_thread` starts, and CPython's message below it.
It checks there that purba prints the test as `raised`, and no project error, when such a thread calls `os._exit`.
The `wheel` job of `ci.yml` runs these checks on each Python of its matrix.

`mise run test:rust` checks that the exception of such a thread charges the test that runs when the thread raises, not the load that started it.
No command checks that a `SystemExit` from such a thread gives no error.

[Does the end of a run say that CPython ignored an exception in a case that passed?](https://github.com/kalonji-tools/purba/issues/1885) decided the check and its words.

## Evidence

- **[thread-exception-task](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/thread-exception-task/).** The agent's task [An exception in a thread that _thread started gives no error, and the run exits 0](https://github.com/kalonji-tools/purba/issues/816), as it read on 2026-11-09. On the wheel of `main` at `03d2170`, it runs a test whose `_thread` thread raises. The agent's spec of the same day lists four other sources of `sys.unraisablehook`, such as a `__del__` and an `atexit` function.
- **[ignored-exception-answer](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-answer/).** The agent's answer on [Does the end of a run say that CPython ignored an exception in a case that passed?](https://github.com/kalonji-tools/purba/issues/1885), as it read on 2026-12-31. The person agreed to it. It holds the words, the two ratings and the limits.
- **[ignored-exception-scenarios](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-scenarios/).** What `main` at `041fe17c` and the prototype print for the same test modules, from `proto/1885/scenarios` of the branch `proto/1967-held-output`. Each ran on Linux with CPython 3.14.4.
- **[ignored-exception-rating](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/ignored-exception-rating/).** The second blind rating of the line, from `proto/1885/round2` of the same branch: its means, and the report of each rater. `README.md` says how three raters of one model scored five forms on six files, and names the limits. `3.12.test_mine.rater3.txt` comes from `proto/1885/mended`, and is what the prototype printed on CPython 3.12 for a test that a rater wrote.
- **[passes-that-ignore](../evidence/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error/passes-that-ignore/).** The count in six suites and the time of one collection, from `proto/1885/count` of the same branch. A plugin of pytest counted each call of `sys.unraisablehook`, and `README.md` says how.
