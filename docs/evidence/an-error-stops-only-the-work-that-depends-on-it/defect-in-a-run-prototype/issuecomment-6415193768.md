## Round 1: what the prototype measured, and two answers

The prototype is on the branch [`proto/657-a-test-causes-a-defect`](https://github.com/kalonji-tools/purba/tree/proto/657-a-test-causes-a-defect), which never merges.
[`prototype-657/run.sh`](https://github.com/kalonji-tools/purba/blob/cb31802/prototype-657/run.sh) builds the release wheel and a test build with the cargo feature `fault`, and runs each case below.
Each row ran on an installed wheel built from `9e35ee0`.

### What a defect inside purba shows today

| defect inside purba | a plain test | a test that catches `BaseException` |
|---|---|---|
| the assert hook panics | no line for any test, exit 3 | `unknown`, exit 2 |
| the assert hook raises its own error | `error: RuntimeError`, exit 4 | `unknown`, exit 2 |
| load raises | `error: RuntimeError`, exit 4 | `error: RuntimeError`, exit 4 |
| reporting panics | no line for any test, exit 3 | no line for any test, exit 3 |
| the assert hook records a wrong answer | **`failed`, exit 1** | **`passed`, exit 0** |
| a module that declares `coding: latin-1` and holds UTF-8 bytes | **`failed`, exit 1**, where CPython passes | — |
| a test that segfaults | no line for any test, exit 139 | — |

- **A defect that raises or panics never shows as `failed`.** It shows as `error`, which is the same line as a test that raised, or it erases the run.
- **A panic erases the lines of the tests that ran before it.** PyO3 turns a `PanicException` that returns to Rust into a panic again, so dispatch never hands reporting a result.
- **Only a wrong answer shows as `failed`.** No part sees it at run time. [The record of the kinds](https://github.com/kalonji-tools/purba/blob/9e35ee0/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) accepts it under Downside.
- **`builtins.py` causes a project error, not an internal error**, as that record says.

### The problem, as the person framed it

The tester cannot tell a defect of purba from a fault in their own code. The risk names one shape of that, "shows as failed", and the table shows two more.

### A panic stays inside its test

Dispatch catches a panic around each test in [`cb31802`](https://github.com/kalonji-tools/purba/commit/cb31802). The test build gives:

```
test_three.py::test_first unknown: no assert ran
test_three.py::test_second error: internal error: a panic during the test
test_three.py::test_third unknown: no assert ran
```

### Where a reporter survives a crash

| where reporting runs | a panic | a segfault |
|---|---|---|
| in the process that runs the tests | lost, as today | lost |
| on a thread of that process | lost | lost: the probe exits 139 |
| in a parent process, with the tests in a worker process | survives | survives, and names `SIGSEGV`, but has no line, because reporting prints only at the end |

### Answered

| question | answer |
|---|---|
| when a line prints | **as the part that finds it finds it**, as rustc and nextest do. A crash then loses only the lines after it. |
| where the hand-off to reporting is designed | **in a new issue on this map.** The event that a part hands is data, so that a worker in another process can send it later. A worker in another process, and a worker that dies, belong to the design in depth of dispatch. |

### Still open

1. How a test causes the defect: a switch in a test build, a tester's file, or a part's test in-process.
2. Whether the destination's test runs on the installed release wheel, or on an installed test build.
3. Whether the destination narrows its last row to "a panic, or an error purba never expects, inside a test gives that test an internal error, and every other test keeps its line".

Assisted-by: Claude:claude-opus-5-5
