# Reporting writes each line as execution hands it the test

## Context and Problem Statement

Dispatch put every outcome and error in a list, and reporting printed the lines after the last test.
A crash inside a test then left the tester no line, though the tests before it ran.
[Wayfinder: purba's errors, telling each kind of failure apart from the first part that sees it](https://github.com/kalonji-tools/purba/issues/652) ends with a panic inside a test, after which every other test keeps its line.

| fact | source |
|---|---|
| a test that aborts the process as test 3 of 5 leaves no line, and leaves the lines of tests 1 and 2 when reporting flushes each line | [RESULTS.md at e381145a](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/line-hand-off-probes/RESULTS.md) |
| a sink trait in dispatch builds and passes `lint:wiring` when dispatch re-exports execution's types | [RESULTS.md at e381145a](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/line-hand-off-probes/RESULTS.md) |
| `purba … \| head -1` with lines printed after the last test, in 20 runs: 200 tests of 10 ms exit 0 each time, 200 fast tests exit 0 in 19, and 3000 tests exit 3 each time | [RESULTS.md at e381145a](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/line-hand-off-probes/RESULTS.md) |
| `purba … \| head -1` with each line flushed, in 20 runs of each suite: it stops after 2 or 3 tests, and exits 3 each time | [RESULTS.md at e381145a](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/line-hand-off-probes/RESULTS.md) |
| six of seven surveyed test runners stop at once when stdout refuses a write, and none ignores the write | [refused-write.md at b2b33df8](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/refused-write-survey/refused-write.md) |

## Considered Options

- **Dispatch returns every result, and reporting prints after the last test.** A crash inside a test leaves no line for any test.
- **A sink trait that dispatch declares.** Command must name execution's types where it implements the trait. When command names them through a re-export of dispatch, no gate sees that use.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** reporting

**Reporting writes each line as execution hands it the test.**

- **Execution calls command's function once for each module that stops before its tests, and once for every other test and every other thread's error.** It also calls it once for the tests left after the end of a module's process. It calls it once more for each text that a case, a load that passed or the end of a module's process wrote. Command names no type of an outcome. The parts diagram draws each call. The function returns `ControlFlow`, and no test runs after a `Break`.

  ```mermaid
  sequenceDiagram
    participant worker
    participant execution
    participant function as command's function
    alt a zygote forks a process for each test
      execution->>function: the error of each thread the load took
      execution->>function: what the load wrote
      loop each test
        worker->>execution: its outcome or error
        execution->>function: that outcome or error
        execution->>function: the error of each thread the test took
        execution->>function: what the test wrote
      end
      execution->>function: what the module's process wrote as it ended
    else the module stops before its tests
      execution->>function: the module, its error, the error of each thread the load took, what the load wrote, and its tests
      Note over execution: it runs none of the tests
    end
  ```

- **Reporting's `stopped` writes the lines of a module that stopped before its tests.** It writes the module's error once, then each thread's error, then what the load wrote, then each test as blocked. Command calls it for each module that execution hands as stopped, and for a module whose suppression has a fault or whose rewrite panicked.

- **Parsing and selection keep returning what they find, and command hands it on at once.**
- **A line from the parse, selection or the rewrite never reaches execution.** [Command hands reporting each line from before execution takes the module](command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md#decision-outcome) says which lines.
- **Reporting writes and flushes each line as it takes it.** Until the count, it keeps only two tallies, the names for a rerun, and what decides whether a text shows. The second tally counts each error that blocks no test, and that has such a name. A name is the id of a case or a blocked test, or the path of a test file with an error of its own. The value of `passed-output`, and whether the last case counts against the run, decide whether a text shows. [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) holds that rule.
- **A refused write stops the run at once, and purba exits 3, or 125 when the run met an internal error.** [The record of the kinds](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) names a refused write an invocation error, and [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) stops the run for one. Where cases run side by side, [purba interrupts each case that still runs at a refused write](purba-interrupts-each-case-that-still-runs-at-a-refused-write.md#decision-outcome). So the run stops as soon as each case stops.

**Downside:**

- **The last test that runs before a refused write changes from run to run.** It depends on when the program that reads the pipe quits.
- **`purba … | head -1` exits 3, or 125 when the run met an internal error.** When purba printed every line after the last test, a short output mostly exited 0, because no write came after `head` quit.

## Confirmation

`mise run test:rust` checks that execution hands each test on before it runs the next, and calls no test after a `Break`.
It checks that execution hands on once a module that does not load, with its error, each thread's error, and its tests.
It checks that reporting flushes each line before the next test, and returns the error of a refused write with the code of the run.
It checks that command runs no test after a refused write.
`mise run test:wheel` checks that a test that aborts purba leaves the line of each test before it.
`mise run lint:wiring` checks that each call of the hand-off that the sequence of one run draws goes along an arrow.

## Evidence

- **[line-hand-off-probes](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/line-hand-off-probes/).** The output of two prototype scripts on how each line of a run reaches its reader. The first made test 3 of 5 crash the process, and piped 20 runs of each suite into head. The second applied each shape of the hand-off to a copy, then ran cargo check and the wiring gate.
- **[refused-write-survey](../evidence/reporting-writes-each-line-as-dispatch-hands-it-the-test/refused-write-survey/).** A survey of what seven test runners and ripgrep do when the reader of their report quits mid-run. Each runner ran 300 tests into `head -n 40` five times, and once more under strace. The survey read each tool's source at a tagged release.
