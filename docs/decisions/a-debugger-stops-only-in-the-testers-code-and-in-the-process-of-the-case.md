# A debugger stops only in the tester's code, and in the process of the case

## Context and Problem Statement

purba runs Python code of its own in the process of a [case](../../CONTEXT.md#case), between two statements of the test and after it.
It also forks that process to read an [expectation](../../CONTEXT.md#expectation) alone.
A debugger that the tester starts is on in each of these places.
A debugger of an editor can also start before purba.
Until it follows a fork of purba's, it does not stop in the child.
No record says where a debugger may stop.

| fact | source |
|---|---|
| on CPython 3.13, `breakpoint()` in a test stops in `has_location()`, a function of Python's own, because purba asks for a name of `warnings` that Python has from 3.14 on | [issuecomment-8132867587.md L9-L17](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-spec/issuecomment-8132867587.md) |
| on 3.12 and 3.13, `n` past the first expectation prompts in a fork, and what the tester changes there is lost | [issuecomment-8132867587.md L21](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-spec/issuecomment-8132867587.md) |
| a [replay](../../CONTEXT.md#replay) reaches the same `breakpoint()`, and waits at a prompt that nobody sees | [issuecomment-8132867587.md L68](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-spec/issuecomment-8132867587.md) |
| a debugger also sees purba's own work in `raises`, in `warns`, and after a test that raises | [issuecomment-8133157460.md L12-L15, L22-L27](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-functions/issuecomment-8133157460.md) |
| `pdb` watches through `sys.settrace` before 3.14, and `breakpoint()` through `sys.monitoring` from 3.14 on | [CPython's `pdb.rst`](https://github.com/python/cpython/blob/v3.14.4/Doc/library/pdb.rst?plain=1#L244-L256), and [issuecomment-8132867587.md L37](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-spec/issuecomment-8132867587.md) |
| from 3.14 on, `pdb` also asks for events of one code object at a time | [CPython's `bdb.py`](https://github.com/python/cpython/blob/v3.14.4/Lib/bdb.py#L118) |
| debugpy, the debugger behind VS Code's Python debugging, puts a function of its own in the place of `os.fork`, and attaches to the child there | [the README of VS Code's Python Debugger, L3](https://github.com/microsoft/vscode-python-debugger/blob/9962c4c13403e9c3418258a6be6229d84fcc774d/README.md?plain=1#L3), and debugpy's `pydev_monkey.py` [L1735](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydev_bundle/pydev_monkey.py#L1735) and [L1665-L1670](https://github.com/microsoft/debugpy/blob/v1.8.23/src/debugpy/_vendored/pydevd/_pydev_bundle/pydev_monkey.py#L1665-L1670) |
| purba forks with the function of the C library, so a breakpoint of debugpy in a test hangs the run | [issuecomment-8148433405.md L11, L15](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/editor-spec/issuecomment-8148433405.md) |
| purba holds the GIL while it waits for another process, and some runs then hang after a stop in the code of a module, though debugpy follows the fork | [issuecomment-8148433405.md L16-L18](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/editor-spec/issuecomment-8148433405.md) |
| `pdb` asks for each opcode of a function, and then calls `sys.settrace`; where another tool of `sys.monitoring` watches `PY_START` and `LINE` of the function, CPython 3.13 and 3.14 forget the request, and the first event is one line late | [issuecomment-8164080766.md L21-L22, L40, L75-L83](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/first-stop-spec/issuecomment-8164080766.md) |
| with a wheel of `c565c0bb`, the first `breakpoint()` of a case stops one line late on 3.13.13, and `pdb.Pdb().set_trace()` also on 3.14.4 and 3.14.10t | [issuecomment-8164080766.md L142-L149](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/first-stop-spec/issuecomment-8164080766.md) |
| where purba's own tool asks for each opcode, and turns each one off as it comes, `test_branch` of `tests/rules.bats` passes on CPython 3.14.4 and 3.14.10t, and purba must refuse it | [issuecomment-8164080766.md L162](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/first-stop-spec/issuecomment-8164080766.md) |
| debugpy drops the events of a thread that is done, so it stops nowhere in an `atexit` function of a test | [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#context-and-problem-statement) |
| 3.13.16 of 2026-10-01 was the last release of CPython 3.13 with bug fixes | [PEP 719, L82-L83](https://github.com/python/peps/blob/227e111a01246a83de569e0053ddfcf6a978c5e6/peps/pep-0719.rst?plain=1#L82-L83) |

## Considered Options

- **Read the filters of `warnings` with no Python code, and change nothing else.** It mends the stop in `has_location()` alone. The prompts in forks stay.
- **Suspend the debugger with `PyThreadState_EnterTracing`.** It is outside the stable ABI, which purba's wheel promises.
- **Turn the debugger off at each place where a debugger saw purba's own work.** Each new place that runs Python code after a test needs a guard of its own. A place with no guard stops the tester in purba's work.
- **Put a hook of purba's in `sys.breakpointhook` in each process that reads an expectation alone.** An expectation that reads the hook then reads another value alone, and purba blocks a right test.
- **Set `PYTHONBREAKPOINT` to `0` there.** A Python that the test starts inherits it, and so purba blocks a right test. `python -E` does not read it.
- **Fork the zygote and each test's process with the function of the C library.** debugpy then attaches to neither, and a breakpoint in a test hangs the run.
- **Call `os.fork` in every run.** It changes how each run forks, and only a run under a debugger gains from it.
- **Refuse a run under a debugger.** A tester then cannot debug a test in an editor.
- **Follow the debugger's fork into each test's process alone.** A breakpoint in the code of a module does not stop then, because the zygote loads the module.
- **Ask for each opcode with purba's own tool, and turn each one off as it comes.** On 3.14, purba then accepts a branch that it must refuse. Nobody found out why.
- **Wait until CPython keeps the request.** 3.13 gets no more bug fixes, so the first stop there stays one line late.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion, fixtures

**A debugger that a tester starts stops only in the tester's code, and in the process of the case.**
The debugger is off by default, so new work of purba's needs no guard once the tester's code returns.

| when | the debugger |
|---|---|
| purba calls the tester's code: the load of the module, a fixture, a method of a [stock](../../CONTEXT.md#stock) of one case, the test, an `atexit` function, the `__str__` that `match=` reads | on, as the tester last left it |
| that code returns to purba | off |
| an async case awaits the tester's code, and other tasks of the loop run | on until that code returns |
| the tester's code calls purba: the check after a statement, the check before an expectation, `raises`, `warns`, the look at the warning filters on the thread of the test, the look at an error that asyncio gives the handler of its loop | off until purba returns |
| an expectation runs the tester's code, or purba shows the `__repr__` of a failed one | on |
| a process that reads an expectation alone, a replay, and the process of a stock that [the cases of a run share](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) | off until the process ends, and `breakpoint()` does nothing |

- **A debugger is a method of a `bdb.Bdb` in `sys.settrace`, or the tool `sys.monitoring.DEBUGGER_ID`.** `pdb` uses these two. Each other tracer is off during purba's own work too. It stays in a process that reads an expectation alone, because the expectation can read it.
- **`breakpoint()` does nothing there because purba puts a function of its own in `builtins.breakpoint`.** The function calls Python's own when the test set a hook, in `sys.breakpointhook` or by `PYTHONBREAKPOINT`, because an expectation can read what the hook gives.
- **The first stop of a debugger in a test is at the same line as with no purba.** From 3.13 on, that is the line of the `breakpoint()`. purba's watch makes CPython forget that `pdb` asked for each opcode. So purba holds a second tool ID of `sys.monitoring` for a moment as it loads a module, which makes CPython keep the request.
- **A debugger that the tester ends stays off, but where a downside says.**
- **A debugger that replaces `os.fork` before purba starts follows purba into the zygote and into each test's process.** purba forks both through the function that the debugger put there. debugpy, the debugger behind VS Code's Python debugging, works so.
- **While purba waits for another process, the threads of such a debugger run.** It then answers its editor, and tells it of each stop.
- **When such a debugger fails to attach, the zygote or the test's process goes on with no debugger.**

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says when purba reads an expectation alone, and when it replays.

**Downside:**

- **A hook that the tester set still runs in a replay and in a process that reads an expectation alone.** A debugger other than `pdb` stops there too. [A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger](a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome) says that `pdb.set_trace()` stops in neither.
- **purba can block a right test that reads `builtins.breakpoint` itself.** Its expectation then reads purba's function alone, and Python's own in the case. Fewer tests read this name than `sys.breakpointhook`.
- **The debugger is off in other code of the tester that purba calls in its own work.** Examples are the text of an exception that a test raised, and the compare of two fingerprints. A debugger that ends there comes back. A `breakpoint()` there still stops, and `n` then goes on into purba's work.
- **From CPython 3.14 on, a debugger on another thread of the test sees purba's look at the warning filters.** An import there, and a call that changes the filters, then runs Python functions of `warnings`.
- **A debugger that uses `sys.monitoring` can miss a stop in another thread.** The events of a tool belong to the process, so they are off in each thread while purba does its own work.
- **A debugger that runs in a thread sees purba write the error that the thread raises.** The events of a tool belong to the process, so a guard there would race with the ones of the test's own thread.
- **A debugger with another tool ID still sees purba's own work.** So does a debugger that adds events of one code object, if purba runs that code.
- **`n` after the test can go on into Python's own shutdown.** The `atexit` function of a module such as `logging` runs there, with no purba too. `pdb` imports that module from 3.14 on.
- **Each new place where the tester's code calls purba needs a guard of its own.**
- **An editor shows the zygote as a process of its own**, beside purba and each test's process.
- **A debugger that follows a fork in another way does not follow purba.** Its breakpoint in a test can still hang the run.
- **No test runs a debugger of an editor.** A stand-in that replaces `os.fork` takes its place, so a debugger that changes how it follows a fork breaks no test.
- **purba's own process does not answer the editor while it waits for a zygote to end.** An `atexit` function of a module can make that wait long.
- **debugpy stops nowhere in an `atexit` function of a test, with no purba too.** The main thread is done by then, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says. `pdb` still stops at a `breakpoint()` there.
- **purba also calls a function that replaced `os.fork` and is no debugger's.** purba cannot tell the two apart.
- **The first stop can still be one line late if other tools hold each other tool ID as the module loads.** purba then finds no second one.

## Confirmation

`mise run test:wheel` runs `tests/debugger.bats`.
It checks the functions that a debugger sees, and the process of each, under `sys.settrace` and under `sys.monitoring`. It checks those of an async test too, also as asyncio tells its handler of a raise.
It checks that `n` of `pdb` goes from line to line of a test, across an expectation, and across an `await` of an async one.
It checks that a `Pdb` of the test's own stops at the line of its call, also where other tools leave two tool IDs free.

It checks that `breakpoint()` stops once in a case that a replay runs again, and once in an expectation that a process reads alone.
It checks that a hook and a tracer of the test's own read the same in each expectation.
It checks that a run goes on where other tools leave only the tool ID that purba watches with.
It checks that a test finds each tool ID free but the one that purba watches with.

In other tests of that file, a stand-in replaces `os.fork`.
They check that it follows each zygote and the case, but no replay, and no process that reads an expectation alone.
They check that it answers in each process while a test runs.
They check that it answers in purba and in the zygote while a module loads.
They check that the zygote answers while it waits for a test.
They check that it answers in the case while another process reads an expectation alone.

They check that a SIGTERM stops the run, also one that lands as the stand-in attaches.
They check that a refused fork is a project error.
They check that the run goes on when the stand-in fails in a child, or raises in the process that forked.
They check that a run prints each line once.
They check that a test still records its own `DeprecationWarning`.
They check that purba does not call a function that a module puts in the place of `os.fork`.

## Evidence

- **[debugger-spec](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-spec/).** The agent's spec on [`breakpoint()` in a test stops inside importlib on CPython 3.13.13](https://github.com/kalonji-tools/purba/issues/1877), as it read on 2026-12-28. Its probes type `n` and `s` at the prompts of `pdb`, on wheels of `533e3822` with and without the change.
- **[debugger-functions](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/debugger-functions/).** The agent's probe on the pull request [fix: keep the debugger in the tester's code](https://github.com/kalonji-tools/purba/pull/1890), as it read on 2026-12-28. It counts the functions that a debugger sees, on a wheel of `main` at `533e3822`.
- **[editor-spec](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/editor-spec/).** The agent's spec on [A breakpoint that an editor sets in a test hangs the run, since debugpy does not follow the fork of purba](https://github.com/kalonji-tools/purba/issues/1886), as it read on 2026-12-28. Some of its probes speak the protocol of an editor to debugpy, on wheels of `8126b019` with and without a trial of the change.
- **[first-stop-spec](../evidence/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case/first-stop-spec/).** The agent's spec on [On CPython 3.13, the first `breakpoint()` of a case shows the statement after it](https://github.com/kalonji-tools/purba/issues/1898), as it read on 2026-12-28. One probe reproduces the fault with no purba. Another reads the line of the first stop on wheels of `c565c0bb` with and without the change.
