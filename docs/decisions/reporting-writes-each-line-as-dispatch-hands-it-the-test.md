# Reporting writes each line as dispatch hands it the test

## Context and Problem Statement

Dispatch put every outcome and error in a list, and reporting printed the lines after the last test.
A crash inside a test then left the tester no line, though the tests before it ran.
[Wayfinder: purba's errors, telling each kind of failure apart from the first part that sees it](https://github.com/kalonji-tools/purba/issues/652) ends with a panic inside a test, after which every other test keeps its line.

| fact | source |
|---|---|
| a test that aborts the process as test 3 of 5 leaves no line, and leaves the lines of tests 1 and 2 when reporting flushes each line | [the prototype](https://github.com/kalonji-tools/purba/blob/e381145a82127aa06dcd70c8d9d8f80f44d89d7f/proto-664/RESULTS.md) |
| a sink trait in dispatch builds and passes `lint:wiring` when dispatch re-exports execution's types | [the prototype](https://github.com/kalonji-tools/purba/blob/e381145a82127aa06dcd70c8d9d8f80f44d89d7f/proto-664/RESULTS.md) |
| `purba … \| head -1` with lines printed after the last test, in 20 runs: 200 tests of 10 ms exit 0 each time, 200 fast tests exit 0 in 19, and 3000 tests exit 3 each time | [the prototype](https://github.com/kalonji-tools/purba/blob/e381145a82127aa06dcd70c8d9d8f80f44d89d7f/proto-664/RESULTS.md) |
| `purba … \| head -1` with each line flushed, in 20 runs of each suite: it stops after 2 or 3 tests, and exits 3 each time | [the prototype](https://github.com/kalonji-tools/purba/blob/e381145a82127aa06dcd70c8d9d8f80f44d89d7f/proto-664/RESULTS.md) |
| six of seven surveyed test runners stop at once when stdout refuses a write, and none ignores the write | [the research of a refused write](https://github.com/kalonji-tools/purba/blob/b2b33df88e0a5bd02f138b6132fc33379b58bdce/research/refused-write.md) |

## Considered Options

- **Dispatch returns every result, and reporting prints after the last test.** A crash inside a test leaves no line for any test.
- **A sink trait that dispatch declares.** Command must name execution's types where it implements the trait. When command names them through a re-export of dispatch, no gate sees that use.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** reporting

**Reporting writes each line as dispatch hands it the test.**

- **Dispatch calls command's function once for each module that stops before its tests, and once for every other test and every other thread's error.** It also calls it once for the tests left after the end of a module's process. Command names no type of an outcome, and the parts diagram draws each call. The function returns `ControlFlow`, and no test runs after a `Break`.

  ```mermaid
  sequenceDiagram
    participant worker
    participant dispatch
    participant function as command's function
    alt a zygote forks a process for each test
      dispatch->>function: the error of each thread the load took
      loop each test
        worker->>dispatch: its outcome or error
        dispatch->>function: that outcome or error
        dispatch->>function: the error of each thread the test took
      end
    else the module stops before its tests
      dispatch->>function: the module, its error, the error of each thread the load took, and its tests
      Note over dispatch: it runs none of the tests
    end
  ```

- **Reporting's `stopped` writes the lines of a module that stopped before its tests.** It writes the module's error once, then each thread's error, then each test as blocked. Command calls it for each module that dispatch hands as stopped, and for a module whose suppression has a fault or whose rewrite panicked.

- **Parsing and selection keep returning what they find, and command hands it on at once.**
- **A line from the parse, selection or the rewrite never reaches dispatch.** [Command hands reporting each line from before dispatch takes the module](command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md#decision-outcome) says which lines.
- **Reporting writes and flushes each line as it takes it, and keeps only the tally and the id of each failure until the count.**
- **A refused write stops the run at once, and purba exits 3, or 125 when the run met an internal error.** [The record of the kinds](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) names a refused write an invocation error, and [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) stops the run for one.

**Downside:**

- **The last test that runs before a refused write changes from run to run.** It depends on when the program that reads the pipe quits.
- **`purba … | head -1` exits 3, or 125 when the run met an internal error.** When purba printed every line after the last test, a short output mostly exited 0, because no write came after `head` quit.

## Confirmation

`mise run test:rust` checks that dispatch hands each test on before it runs the next, and calls no test after a `Break`.
It checks that dispatch hands on once a module that does not load, with its error, each thread's error, and its tests.
It checks that reporting flushes each line before the next test, and returns the error of a refused write with the code of the run.
It checks that command runs no test after a refused write.
`mise run test:wheel` checks that a test that aborts purba leaves the line of each test before it.
`mise run lint:wiring` checks that each call of the hand-off that the sequence of one run draws goes along an arrow.
