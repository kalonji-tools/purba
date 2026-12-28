# A panic inside a test gives that test an internal error

## Context and Problem Statement

[An error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says that a panic inside a test stops that test.
On `main` at `fb70f65`, a panic inside a test ends the run, and the error that dispatch hands holds only text.
So reporting cannot tell an [internal error](../../CONTEXT.md#internal-error) from a [project error](../../CONTEXT.md#project-error), and a panic costs the line of each later test.

| fact | source |
|---|---|
| PyO3 resumes a panic when it fetches its own `PanicException`, and prints a banner and the Python traceback first | [PyO3's `err/mod.rs`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/err/mod.rs#L279-L314) |
| a test that catches `BaseException` catches a `PanicException`, and execution sees the test return | [RESULTS.txt at 03e43b9c](../evidence/a-panic-inside-a-test-gives-that-test-an-internal-error/where-a-panic-stops/RESULTS.txt) |
| when dispatch alone catches a panic, the next test takes the call to `os._exit` that the test before it made | [RESULTS.txt at 03e43b9c](../evidence/a-panic-inside-a-test-gives-that-test-an-internal-error/where-a-panic-stops/RESULTS.txt) |

## Considered Options

- **Dispatch alone catches a panic around each test.** The next test takes a recorded call to `os._exit`, and a test that catches the panic hides it.
- **Execution catches a panic around the test's call, and dispatch catches the rest.** A test that catches the panic hides it.
- **purba's hooks raise an exception of purba's own, and dispatch catches the rest.** Each hook carries a wrapper, and stderr loses the Python traceback with the tester's line.
- **A variant of the value that dispatch hands carries an internal error.** Execution then needs a second type of error to reach dispatch.
- **Dispatch catches each panic outside the test's call.** Those panics occur in the zygote or the test's process, where no code of dispatch runs.
- **A part of its own holds the wrap and its note.** The landscape then gains a part, two arrows and a line in the order of design, for one note.

## Decision Outcome

**Reach:** `crates/**`

**Area:** errors

**A panic inside a test gives that test an internal error.**

The figure shows where each panic stops.

```mermaid
flowchart LR
  hook["purba's assert hook"] -- "panics: Rust's panic hook prints, and purba's hook notes it" --> testcall["the test's call"]
  testcall -- "the panic crosses the call" --> execution["execution catches it"]
  testcall -- "the test catches the panic" --> note["execution reads the note after the call"]
  hook -- "panics while a module loads" --> moduleload["the load of a module"]
  moduleload -- "the load catches the panic" --> loadnote["execution reads the note after the load"]
  other["execution outside the call, or the load of a module"] -- "a panic" --> outer["execution catches it in the zygote, the test's process or a replay"]
  execution --> test["<b>internal error</b> for that test"]
  note --> test
  loadnote --> loaderror["<b>internal error</b> for that module and its tests"]
  outer --> either["<b>internal error</b> for that test, or for that module and its tests"]
  before["the parse of a module, or selection while it reads one"] -- "a panic" --> command["command catches it"]
  rewrite["the rewrite of a module"] -- "a panic" --> command
  command -- "from the parse or selection" --> module["<b>internal error</b> for that module, and no test of it runs"]
  command -- "from the rewrite" --> rewritten["each refused line, then the <b>internal error</b> for that module and its tests"]
```

- **A wrap of Rust's panic hook records each panic.** Execution catches each panic in the [zygote](../../CONTEXT.md#zygote), the test's process or a [replay](../../CONTEXT.md#replay). The next test keeps its line. A test that catches the panic cannot hide it.
- **The error that execution hands is a project error or an internal error.** Command hands each one to reporting as execution gave it. An internal error carries the part that found it, and its message. Both are data.
- **`purba-errors`, the crate of the errors concern, holds the wrap of Rust's panic hook and the note that the wrap keeps.** The zygote, each test's process and each replay read the note of their own panics. `_main` installs the wrap through execution.
- **A panic in the source of a part names that part.** Any other panic names the part that catches it.
- **The module `panic` of `purba-errors` names the part of a panic.** Command reaches it through `catch`. `_main` calls `panic::caught` directly. The rule lives in one place. Only `catch` and execution build an internal error.
- **Command catches a panic in the parse, in selection and in the rewrite, and gives the module an internal error.** After a panic in the rewrite, the line of each test that selection refuses prints first. Then the module's internal error blocks each test that selection hands on.

**Downside:**

- **A panic on another thread during a test charges that test.** The note belongs to the process.
- **A test that catches the panic runs on after it.** Its later code runs before it has its internal error.
- **A hook that cannot be put back gives each later test of its module an internal error.** Each of those tests calls the hook.
- **purba writes code around Rust's panic hook.** The wrap must call the hook it replaces, or the tester loses the text that [a line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) keeps.
- **PyO3's banner and a Python traceback stand beside the text of Rust's hook.** A panic that crosses a test's call prints both. All three go with the text of the case, on stdout, as [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) says.

## Confirmation

`mise run test:rust` checks that the wrap records the part and the message of a panic.
It also checks that the wrap calls the hook that the wrap replaces.
`mise run test:wheel` checks that Rust's hook still prints on the `fault` wheel.
On the `fault` wheel, it checks that a test that raises purba's own `PanicException` gets an internal error that names `execution`.
It checks that a test that catches the panic of the assert hook still gets its internal error, which names `assertion`.
It checks that the next test, which raises purba's own `PanicException`, gets its own internal error, which names `execution`.

`mise run test:rust` checks that execution hands on an internal error that names `execution` for a module whose load panics.
It checks the same for a test whose run panics outside the test's call.
On the `fault` wheel, `mise run test:wheel` checks that a panic in the parse, in selection or in the rewrite gives the module an internal error.
That error names the part that panicked: `parsing`, `selection` or `assertion`.
It also checks that a module that catches the assert hook's panic while it loads gets an internal error that names `assertion`.
It checks that each test of that module is blocked.

`tests/kinds.bats` causes its panic through the switch that [a test causes an internal error through a switch that only a test build carries](a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md#decision-outcome) decides.

[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds which errors are internal.
[An error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says what an internal error stops.
[A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) says what an internal error prints.

## Evidence

- **[where-a-panic-stops](../evidence/a-panic-inside-a-test-gives-that-test-an-internal-error/where-a-panic-stops/).** The output of purba runs under each choice of where a panic stops, and of faults in test modules. A script built two wheels, one without the prototype and one with it, and wrote what each run printed. One environment variable picked where a panic stops. Another, and two markers in a test, caused each fault.
