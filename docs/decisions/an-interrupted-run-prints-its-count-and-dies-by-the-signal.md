# An interrupted run prints its count, and dies by the signal

## Context and Problem Statement

[An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) says what an [interrupt](../../CONTEXT.md#interrupt) stops.
No record says what an interrupted run prints, or which code it exits.

| fact | source |
|---|---|
| the exit-code record takes 0, 1, 2, 3, 4 and 125, and gives 2 to `unknown`; pytest exits 2 for an interrupted run | [A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) |
| a line for a test goes to stdout, and a line for the run goes to stderr | [A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) |
| a Ctrl-C in a test gives it `raised: KeyboardInterrupt:`, and the run exits 4; SIGTERM ends purba with no line and no count | [issuecomment-6626393301.md L5, L8, L10](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/interrupt-handling-today/issuecomment-6626393301.md) |
| after the last test, a Ctrl-C ends purba with a traceback and exit 130, after a count that promised exit 4 | [signal-delivery.md L12 at 20b90a1a](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/signal-delivery-study/signal-delivery.md#answer) |
| a test that catches the `KeyboardInterrupt` passes | [signal-delivery.md L120 at 20b90a1a](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/signal-delivery-study/signal-delivery.md) |
| CPython ends itself by SIGINT when a `KeyboardInterrupt` goes unhandled, because otherwise "a calling process such as a shell may not know about the user's ^C" | [CPython's `main.c`](https://github.com/python/cpython/blob/v3.15.2/Modules/main.c#L793-L799) |
| `subprocess` reports a child that signal N ended as `-N` | [CPython's `subprocess.rst`](https://github.com/python/cpython/blob/v3.15.2/Doc/library/subprocess.rst?plain=1#L970-L971) |
| `git bisect run` aborts on any code above 127, and git counts a child that signal N ended as 128 plus N | [git's `git-bisect.adoc`](https://github.com/git/git/blob/v2.56.0/Documentation/git-bisect.adoc?plain=1#L333-L338), [git's `run-command.c`](https://github.com/git/git/blob/v2.56.0/run-command.c#L574-L583) |
| three of thirteen runners can exit 0 after an interrupt that left tests unrun | [interrupt-runners.md L18 at f5a97741](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/runner-interrupt-survey/interrupt-runners.md#answer) |
| cargo-nextest counts the tests that an interrupt kept from running: `2/3 tests were not run due to interrupt` | [interrupt-runners.md L89 at f5a97741](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/runner-interrupt-survey/interrupt-runners.md) |
| pytest prints no count after a second Ctrl-C | [interrupt-runners.md L109 at f5a97741](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/runner-interrupt-survey/interrupt-runners.md) |
| GitHub Actions sends the step's entry process SIGINT, then SIGTERM 7.5 s later | [interrupt-runners.md L168 at f5a97741](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/runner-interrupt-survey/interrupt-runners.md) |
| in the prototype, a second Ctrl-C prints the line of each case that started, and the count, with four cases at once and with one | [`with-the-load-1.txt` L148-L182 at `42cbe9fd`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-interrupt-prototype/with-the-load-1.txt#L148-L182) |
| in the prototype, a second Ctrl-C in the load of a module prints what the module wrote, and then the count | [`with-the-load-1.txt` L315-L330 at `42cbe9fd`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-interrupt-prototype/with-the-load-1.txt#L315-L330) |
| in the prototype, purba ends 0.03 s after the second Ctrl-C where 60 failures of 10 kB each wait for their line; when nobody reads its stdout, it ends after 1.00 s | [`with-the-load-1.txt` L331-L363 at `42cbe9fd`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-interrupt-prototype/with-the-load-1.txt#L331-L363) |
| in a first rating, on what the line tells, as a mean of three raters where 5 is best, the lines of each case that started scored 4.33 with four cases at once and 3.67 with one; only the text of the case that runs 2.00; oxitest 3.33; pytest 2.00 | [`means.txt` L26-L30 at `6503b6f6`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/first-prompt-rating/means.txt#L26-L30) |
| in a second rating, these lines and the count scored 5.00 with four cases at once and 4.67 with one; the lines with no count 4.00 and 3.00; oxitest 2.67; pytest 2.00 | [`means.txt` L14-L19 at `10a77ec3`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-prompt-rating/means.txt#L14-L19) |
| each rater of the first rating says that the text alone never names the test that hung | [issuecomment-8139963899.md L37](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/first-prompt-rating/issuecomment-8139963899.md) |
| each rater of the second rating says that with no count, the screen does not say whether the list is complete | [issuecomment-8140570583.md L37](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-prompt-rating/issuecomment-8140570583.md) |
| where purba looks for changed files after a second interrupt, it ends after 0.92 s in a tree of 100,000 files; in a tree of 120,000 files it ends after 1.00 s, with no line and no count | [`look-first.txt` L29-L52 at `1e587d6c`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/changed-file-look/look-first.txt#L29-L52) |
| with that look, purba blames a test for a file that the `finally` of the test removes, because the second interrupt ends the test first | [`tidy.txt` L19-L25 at `1e587d6c`](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/changed-file-look/tidy.txt#L19-L25) |

## Considered Options

- **An interrupted run prints as today.** A Ctrl-C reads as the test's own raise. The run exits 4. A CI cancel leaves no count.
- **An interrupted run exits 2, as pytest's does.** purba's 2 means `unknown`.
- **A test that catches the `KeyboardInterrupt` keeps its own outcome, as today.** The interrupt cut its body, so a pass checked less than it claims.
- **A test that the run never reached counts as `not run`.** purba does not run a blocked test either.
- **A second interrupt prints only the text of the case that runs.** The text does not name the test that hung.
- **A second interrupt prints the line of each case that started, and no count.** The screen then does not say whether the list is complete.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** interrupt handling

**An interrupted run prints its count, and dies by the signal.**
A shell that runs purba then sees the interrupt, and `git bisect run` aborts.

- **purba prints one line on stderr as the interrupt arrives.** It names the signal, and what a second interrupt does. [An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) names each second interrupt that does not exit at once.
- **Each test that the interrupt lands in has the [outcome](../../CONTEXT.md#outcome) `interrupted`.** Its line names a test that ran, which is often the one that hangs. The line prints in its place on stdout, after the test unwinds. The test has that outcome whether it then passes, fails or raises. [The interrupt record's Downside](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) names exceptions, as when the parent's ignore or mask holds an interrupt signal.

  A case that its time limit stopped first is `timed out`, as [at its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says. [A first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says which tests the interrupt lands in.
- **An [unreached test](../../CONTEXT.md#unreached-test) prints no line.** The run reached a blocked test, and never reached this one. The count names it. [A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) names this exception.
- **The count names `interrupted` after `raised`, and `unreached` after `blocked`.** [A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) gives the order of the columns.

```
test_a.py::test_one passed
test_a.py::test_two passed
purba: interrupt: SIGINT; a second interrupt exits at once
test_a.py::test_three interrupted
5 cases: 2 passed, 1 interrupted, 2 unreached
```

- **After the count, purba prints the two lines of the seed of the run, and dies by the first signal.** [A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) holds the two lines, and when they print. A shell sees 130 for SIGINT, 143 for SIGTERM and 129 for SIGHUP. The signal comes ahead of each code of [the exit-code record](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome).
- **An interrupt after the last test still ends the run by the signal.** The count names each case by its outcome.
- **After an interrupt before selection finishes, purba prints no count.** It does not know the tests yet.
- **At a second interrupt, purba prints the line of each started case, the count and the lines of the seed, and dies by that signal.** A case that still ran is `interrupted`, or `timed out` when its time limit stopped it first, and a case that ended keeps its outcome. The lines keep the order of the tests. What a case wrote prints as it does after any run. The lines that purba already printed stay. One rule holds for each number of cases at once.
- **The line of a first interrupt and the lines of a second one print also while a case has the debugger.** [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome) names this exception.
- **A second interrupt in a load prints what the module wrote, and then the count and the lines of the seed.**
- **After a second interrupt, purba dies after 1 s at most, even when nobody reads its stdout.** When the 1 s runs out, it prints no more lines and no count.
- **A second signal that the parent's ignore or mask holds does not end purba.** Once Python finalizes, purba then dies by the first signal.

**Downside:**

- **Python's `subprocess` reports an interrupted run as minus the signal, such as -2, and not as 130.** An integrator that reads `returncode` sees a negative number.
- **The tester cannot read the name of an unreached test.** The count says how many.
- **After a second interrupt, the lines and the count can stop short after 1 s.**
- **Where purba's parent masks SIGALRM, the 1 s never runs out.** purba counts it with `alarm`. When nobody reads its stdout there, purba waits until a third interrupt.
- **After a second interrupt, purba does not walk the tree for the files that the case changed.** That interrupt ends the case before its `finally`, so the walk would blame a case that removes its own file. In a big tree, the walk would also use up the 1 s. That purba does not walk the tree then is an exception to [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome).
- **An interrupt after the last test turns a run that passed into a failure.** A CI that cancels as the run ends fails it.

## Confirmation

`mise run test:wheel` checks that a first interrupt starts no later test, and that purba dies by SIGINT.
It checks that the test the interrupt lands in is `interrupted`, and that an interrupt in a load leaves each test unreached.
It checks that a signal handler of a test or a module lives only for its call or its load.
It checks that a second interrupt ends purba at once by that interrupt's signal, even while a cleanup runs C code.
It checks that SIGTERM and SIGHUP do what SIGINT does.
It checks that a Ctrl-C ends the wait for a thread that a test left alive, and lets a test's `atexit` function finish.

It checks that a first interrupt prints the count, and then the two lines of the seed.

In `tests/interrupt.bats`, `mise run test:wheel` checks that a second interrupt prints the line of each case that started, the count and the lines of the seed. It checks that a case that its time limit stopped first is then `timed out`. It checks that purba then names no file that the case changed.

In `tests/held_output.bats`, it checks that the text of the case prints under its line, and that the text of a load prints before the count. It checks there that purba ends within 2 s of a second interrupt when nobody reads that text. It checks that a third interrupt ends purba when the parent masks SIGALRM.
In `tests/debugger.bats`, it checks the lines of a second interrupt after a stop of a debugger, and at the prompt of one.

[What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808) decided that a second interrupt prints those lines and the count.

## Evidence

- **[signal-delivery-study](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/signal-delivery-study/).** A study of how a Ctrl-C or other signal reaches a test that purba runs from Rust. It read the CPython and PyO3 sources, and sent signals to a purba wheel on CPython 3.12 and 3.14. Its Windows part rests on documents and source alone.
- **[runner-interrupt-survey](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/runner-interrupt-survey/).** A survey of what thirteen test runners do on a first and a second Ctrl-C, on SIGTERM and on SIGHUP. It read each runner's source at its newest release tag, and signalled a probe suite under each runner.
- **[interrupt-handling-today](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/interrupt-handling-today/).** The agent's probe on [Wayfinder: purba's interrupt handling, stopping the run and tearing down what it built](https://github.com/kalonji-tools/purba/issues/765), as it read on 2026-11-04. On a wheel built from `79288dc`, it sends SIGINT and SIGTERM to purba's process group. It shows the stdout and the exit code of each run. A second table shows what a process can do against SIGTERM and against SIGKILL.
- **[second-interrupt-prototype](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-interrupt-prototype/).** One run of the probe of the branch `proto/1808-prompt-turns`, on a wheel of `bad622bc`, on Linux with CPython 3.13.13. `README.md` says how the prototype works, and names `raw/` for the `.txt` file beside it.
- **[first-prompt-rating](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/first-prompt-rating/).** The agent's findings on [How do raters who know nothing of the design score the line that names the case at the prompt of the debugger, and the lines that a second Ctrl-C prints?](https://github.com/kalonji-tools/purba/issues/1895), as they read on 2026-12-28. The means of that blind rating come from the branch `proto/1895-prompt-rating`. `README.md` says how three raters of one model scored the screens, and names the limits.
- **[second-prompt-rating](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-prompt-rating/).** The agent's findings on [How do raters who know nothing of the design score a line that names the case at each `breakpoint()`, and a count after a second Ctrl-C?](https://github.com/kalonji-tools/purba/issues/1896), as they read on 2026-12-28. The means of that blind rating come from the same branch. `README.md` says how three new raters of one model scored the screens, and names the limits.
- **[second-interrupt-decision](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/second-interrupt-decision/).** The agent's spec on [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808), as it read on 2026-12-28. Its second part holds what a second interrupt prints. The person agreed to it. Its last line is a later mark, which links the post pass that found wrong sentences in it.
- **[changed-file-look](../evidence/an-interrupted-run-prints-its-count-and-dies-by-the-signal/changed-file-look/).** What purba printed after one or two Ctrl-C, without and with a look for changed files after the second. It ran on Linux with CPython 3.14.4, on 2027-01-01, with the files of each tree in the cache of the system. "pull request" is a wheel of `08e65eb7`, and "look first" adds the look. The branch `proto/1969-interrupt-reach` holds the scripts and the patch in `proto/1969/options/`.
