# One case at a time has the debugger, and a line names the case at each stop

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets up to N [cases](../../CONTEXT.md#case) of a module run at once.
[A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger](a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome) gives a case its terminal back at `breakpoint()`.
So several cases can ask for one terminal.
No title on `main` says which case gets it, or how the tester knows which case it is.
That is a judgement.

Each run below is of the prototype, on Linux with CPython 3.13.13.
Each score is a mean of three raters on what the line tells, and 5 is best.

| fact | source |
|---|---|
| with four cases at once, a second case that calls `breakpoint()` waits until the first case ends, and the lines that are ready print before its prompt | [`with-the-load-1.txt` L45-L67 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L45-L67) |
| with two cases at once, the four other tests of the module run while one case waits at the prompt | [`next_test.txt` L19-L20 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/next_test.txt#L19-L20) |
| two cases of one test stop at the same place, and `pdb` prints the same place for both | [`with-the-load-1.txt` L93-L109 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L93-L109) |
| the line prints at a second stop of the same case too, at `breakpoint()` and at `pdb.set_trace()` | [`with-the-load-1.txt` L111-L128](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L111-L128) and [`set_trace.txt` L1-L14](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/set_trace.txt#L1-L14) at `42cbe9fd` |
| where stdout is a file, the line prints in the terminal, and not in the file | [`with-the-load-1.txt` L261-L282 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L261-L282) |
| a `breakpoint()` that calls a hook of the test's own gets the line, and one in the load of a module does not | [`with-the-load-1.txt` L284-L289, L304-L313 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L284-L313) |
| where a load leaves a thread alive, each test loads the module in its own process; a `breakpoint()` in the module then stops once with no line, and once for each test with the line | [`test_ownload.py` L4](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/test_ownload.py#L4) and [`ownload.txt` L1-L16](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/ownload.txt#L1-L16) at `b76817f3` |
| at the prompt, an interrupt prints its line, and a second one prints the line of each case that started | [`with-the-load-1.txt` L184-L227 at `42cbe9fd`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/with-the-load-1.txt#L184-L227) |
| on four files, `in the debugger` scored 4.33 to 5.00, `has the terminal` 4.00, `stops` 3.00 to 4.00, and no line 1.33 to 3.00; pytest 2.00 to 3.00; oxitest 1.33 to 2.67 | [`means.txt` L2-L25 at `6503b6f6`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/means.txt#L2-L25) |
| each of these three raters reads two meanings in `stops`, and two in `has the terminal` | [`rater1.md` L32, L55](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater1.md), [`rater2.md` L42, L47](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater2.md) and [`rater3.md` L32, L41](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater3.md) at `6503b6f6` |
| two of these raters say that the line of a case that ended can wait behind another prompt, and that nothing says so | [`rater1.md` L88](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater1.md) and [`rater2.md` L56](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater2.md) at `6503b6f6` |
| the order of two prompts changes from run to run | [`rater2.md` L41](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater2.md) and [`rater3.md` L36](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/rater3.md) at `6503b6f6` |
| in a second rating, a line at each stop scored 4.33 where two cases stop in shared code, 4.33 on the raters' own tests, and 4.00 in a loop; a line at the first stop only scored 3.67, 3.00 and 4.33; pytest 2.00, 2.00 and 3.00; oxitest 2.67, 2.67 and 2.33 | [`means.txt` L2-L13 at `10a77ec3`](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/means.txt#L2-L13) |
| each rater of the second rating reads two meanings in a stop with no name: the same case, or, for raters 1 and 3, the next one, and for rater 2, a stop that purba did not label | [`rater1.md` L34](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater1.md), [`rater2.md` L38](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater2.md) and [`rater3.md` L45](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater3.md) at `10a77ec3` |
| each of them says that a loop in the test does not need the line at each stop, and that the text of the case changes place between the first stop and a later one | [`rater1.md` L39-L40](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater1.md), [`rater2.md` L25-L26](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater2.md) and [`rater3.md` L37, L39](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/rater3.md) at `10a77ec3` |

## Considered Options

- **Only what `pdb` prints names the stop, as on `main`.** Two cases of one test then show the same place.
- **The line says `stops`, or `has the terminal`.** Each rater read two meanings in each.
- **The line prints at the first stop of a case only.** A later stop can then be of the same case or of the next one.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, reporting

**One case at a time has the debugger, and a line names the case at each stop.**
Else several cases read one terminal, and the tester cannot tell whose prompt it is.

- **A case has the terminal from its first `breakpoint()` until it ends.** Another case that calls `breakpoint()` waits until no case has it.
- **The other cases run on, and further tests start.** While a case has the terminal, purba prints no line of another case. When the case that has it ends, the lines that are ready print before the next prompt, in the order of the tests. [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) names the exception, an interrupt.
- **At each `breakpoint()`, `pdb.set_trace()` and `pdb.post_mortem()`, the line `<case> in the debugger` prints above the prompt, also at a second one in the same case.** It prints in the terminal, also when purba's stdout is a file. At the first stop, the line comes before what the case wrote. At a later stop, it comes after what the case wrote since its last stop. The line names no outcome, as an exception to [A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome).
- **A case that calls the debugger has no time limit from then on, also while it waits for its turn,** as [at its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says.
- **One rule holds for each number of cases at once.**

```text
test_twice.py::test_twice in the debugger
before the first stop
> test_twice.py(4)test_twice()
-> breakpoint()
(Pdb) c
between the stops
test_twice.py::test_twice in the debugger
> test_twice.py(6)test_twice()
-> breakpoint()
(Pdb)
```

In the first rating, the words `in the debugger` had the best score on each file where a case stops.
In the second rating, where cases stop in shared code, a line at each stop scored above a line at the first stop alone.
It did so on the raters' own tests too.
In a loop, it scored below a line at the first stop alone.

The line at each stop wins because a stop with no name can be of the same case or of the next one.
Each rater read two meanings in such a stop.
In a loop, the line at each stop only costs one more row.

[purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome) says when a further test starts.

**Downside:**

- **The line of a case that ended can wait while another case has the debugger, and nothing says so.** Two raters of the first rating named it.
- **The case that asked first gets the debugger next, so the order of two prompts can change from run to run.** The lines of the outcomes keep the order of the tests.
- **In a loop, the line repeats at each stop.**
- **What a case wrote stands below the line at its first stop, and above it at a later one.** Each rater of the second rating named it.
- **A `breakpoint()` that calls a hook of the test's own gets the line too, even when the hook starts no debugger.**
- **A `breakpoint()` in a load that the zygote runs gets no line, because no case runs then.** Where each test loads the module again in its own process, the line prints for each test.
- **A case that takes a stock waits until the case that has the debugger ends, as [a case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome) asks.**
- **After a load that makes each test load the module, each later case also waits until the case with the debugger ends, as [cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) asks.**
- **A test that a suppression of `file-changed-in-tree` sits above also waits until the case that has the debugger ends, as [side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) asks.**
- **Under a `pdb` that started before purba, what the case wrote stands above the line at its first stop too.** purba holds no text there.
- **Where a test makes a `Pdb` itself, what it wrote stands above the line at its first stop too.** The `Pdb` gets the terminal as the test makes it, because purba does not see each later stop. [`runcall()` stops with no `set_trace()`](https://github.com/python/cpython/blob/v3.14.4/Lib/bdb.py#L947-L963).
- **A text with no line end runs into the line at a later stop.** It goes straight to the terminal, so purba does not know where its line ended.
- **From CPython 3.14, the text of `header=` stands above the line at a later stop.** [`pdb` prints it before it stops](https://github.com/python/cpython/blob/v3.14.4/Lib/pdb.py#L2694-L2700).
- **Only a call of the debugger in the tester's code gets the line.** A stop at a breakpoint that the tester gave to `pdb` gets none.
- **A `Pdb` that a test makes itself gets the line at its `set_trace()` alone.** `pdb.run()` and `pdb.runcall()` get the terminal, and no line.
- **A `Pdb` that a module makes as the zygote loads it gets the terminal at its `set_trace()` alone.** In a test, its `runcall()` reads an empty stdin and gives `None`.
- **A test that reads `pdb.Pdb.set_trace` can read a function of purba's.** purba puts it there as a `Pdb` starts, because a `Pdb` that stops again gives no audit event.
- **A debugger that is no `Pdb`, and that no `breakpoint()` calls, gets no line and no terminal.** No probe ran one.
- **No run took place on macOS.**

## Confirmation

In `tests/debugger.bats`, `mise run test:wheel` checks the line at each stop, and its place, in a terminal of its own.
It checks there that a load that the zygote runs, a replay and a process that reads an expectation alone print none.
It checks there that a case waits until the one that has the debugger ends.
It checks there that a case that waits has no time limit meanwhile.
It checks there that the lines of the other cases wait, and that the case that asked first goes next.
It checks there that an interrupt ends a case that waits.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts the line in the module `process` of execution, and the turn in `run`.
[What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808) decided this record.

## Evidence

- **[debugger-turns-prototype](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-prototype/).** The agent's findings on [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808), as they read on 2026-12-28. `README.md` of the branch `proto/1808-prompt-turns` says how the prototype works, and names `raw/` for the `.txt` files beside it. Those files hold the output of its scripts on a wheel of `bad622bc`. `ownload.txt` is a later run on the same wheel, of the module `test_ownload.py`. The findings read an older wheel, on which the line says `stops` and prints at the first stop only.
- **[first-prompt-rating](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/first-prompt-rating/).** The agent's findings on [How do raters who know nothing of the design score the line that names the case at the prompt of the debugger, and the lines that a second Ctrl-C prints?](https://github.com/kalonji-tools/purba/issues/1895), as they read on 2026-12-28. The means and the three reports of that blind rating come from the branch `proto/1895-prompt-rating`. `README.md` says how three raters of one model scored the screens, and names the limits.
- **[second-prompt-rating](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/second-prompt-rating/).** The agent's findings on [How do raters who know nothing of the design score a line that names the case at each `breakpoint()`, and a count after a second Ctrl-C?](https://github.com/kalonji-tools/purba/issues/1896), as they read on 2026-12-28. The means and the three reports of that blind rating come from the same branch. `README.md` says how three new raters of one model scored the screens. It names as a limit that two of them saw install paths that tell the two builds of purba apart.
- **[debugger-turns-decision](../evidence/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop/debugger-turns-decision/).** The agent's spec on [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808), as it read on 2026-12-28. It reads `main` at `ea55c1ad`. The person agreed to it. Its last line is a later mark, which links the post pass that found wrong sentences in it.
