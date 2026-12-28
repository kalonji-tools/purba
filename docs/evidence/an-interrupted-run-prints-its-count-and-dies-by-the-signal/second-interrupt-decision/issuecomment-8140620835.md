## Spec

**One case at a time has the debugger, and a line names the case at each stop. A second interrupt prints the line of each case that started, and the count.** On 2026-12-28 the person agreed to each answer behind these two sentences, after [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1808#issuecomment-8139578945), [the first blind rating](https://github.com/kalonji-tools/purba/issues/1895#issuecomment-8139963899) and [the second](https://github.com/kalonji-tools/purba/issues/1896#issuecomment-8140570583). Each purba line below is at `ea55c1ad`, and each run is of [the prototype at `42cbe9fd`](https://github.com/kalonji-tools/purba/tree/42cbe9fd/proto/1808), on a wheel of `bad622bc`, on Linux with CPython 3.13.13. No line of `crates/` changes.

### 1. One new record: the debugger while cases run side by side

[A new question gets a new record](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-new-question-gets-a-new-record.md#decision-outcome). No title on `main` says what `breakpoint()` does while several cases run (a judgement). The draft title is **One case at a time has the debugger, and a line names the case at each stop**.

**Decision Outcome.** Reach: `crates/**` `tests/**`. Area: execution, reporting. No build lands on today's execution. The title in bold, then:

- **A case has the terminal from its first `breakpoint()` until it ends.** Another case that calls `breakpoint()` waits until no case has it ([`with-the-load-1.txt` L45-L67](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L45-L67)).
- **The other cases run on, and further tests start** ([`next_test.txt` L19-L20](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/next_test.txt#L19-L20)). purba prints no line while a case has the terminal. The lines that are ready print before the next prompt, in the order of the tests.
- **At each `breakpoint()` and `pdb.set_trace()`, the line `<case> in the debugger` prints above the prompt,** also at a second one in the same case ([`with-the-load-1.txt` L111-L128](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L111-L128), [`set_trace.txt` L1-L14](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/set_trace.txt#L1-L14)). It prints in the terminal, also when stdout is a file ([`with-the-load-1.txt` L261-L282](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L261-L282)). At the first stop, the line comes first, and then what the case wrote. At a later stop, what the case wrote since the stop before comes first.
- **One rule holds for each number of cases at once.**

```text
test_twice.py::test_twice in the debugger
before the first stop
> test_twice.py(5)test_twice()
-> print("between the stops")
(Pdb) c
between the stops
test_twice.py::test_twice in the debugger
> test_twice.py(6)test_twice()
-> breakpoint()
(Pdb)
```

The words `in the debugger` scored first on each file of the first rating. In the second rating, a line at each stop scored above a line at the first stop only where cases stop in shared code, 4.33 against 3.67, and below it in a loop, 4.00 against 4.33. The line at each stop wins because a stop with no name can be of the same case or of the next one, which each rater said. In a loop, it only costs a line.

**Considered Options.**

- **The other cases freeze while one case has the debugger.** The pause can change their outcome, as with a timeout.
- **`breakpoint()` fails the test while cases run side by side.** The tester runs again to debug.
- **A second case that calls `breakpoint()` gets no terminal, and raises `BdbQuit`.** Its outcome then depends on which case came first.
- **Only what `pdb` prints names the stop.** Two cases of one test then show the same place.
- **The line says `stops`, or `has the terminal`.** Each rater read two meanings in each.
- **The line prints at the first stop of a case only.**

**Downside.**

- **The line of a case that ended can wait while another case has the debugger,** and nothing says so. Two raters of the first rating named it.
- **Any case that waits can get the debugger next,** so the order of two prompts can change from run to run. The lines of the outcomes keep the order of the tests.
- **In a loop, the line repeats at each stop.**
- **What a case wrote stands below the line at its first stop, and above it at a later one.** Each rater of the second rating named it.
- **A `breakpoint()` that opens a hook of the test's own gets the line too,** even when the hook opens no debugger ([`with-the-load-1.txt` L284-L289](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L284-L289)).
- **A `breakpoint()` in the load of a module gets no line,** because no case runs then ([`with-the-load-1.txt` L304-L313](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L304-L313)).
- **A case that takes a stock waits until the debugger ends,** as [a case that takes a stock runs alone](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-case-that-takes-a-stock-runs-alone.md#decision-outcome) asks.
- **This record does not say whether the time limit runs while a case has the debugger, or waits for it.** [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decides that.
- **No run took place on macOS, or on CPython 3.12 or 3.14.**

**Confirmation.** No command checks it yet. [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.

**Evidence.** The findings of the prototype and of both ratings, this spec, and the files that they cite.

### 2. One record changes its answer: a second interrupt

[An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) keeps its title.

- [L55](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L55) says that a second interrupt prints no line more. It says instead:
  - **At a second interrupt, purba prints the line of each case that started, then the count, and dies by that second signal** ([`with-the-load-1.txt` L148-L182](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L148-L182)). A case that still ran is `interrupted`, and a case that ended keeps its outcome. The lines keep the order of the tests, and what a case wrote prints as after any run. One rule holds for each number of cases at once.
  - **A second interrupt in a load prints what the module wrote, and then the count** ([`with-the-load-1.txt` L315-L330](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L315-L330)).
  - **purba dies after 1 s at most, even when nobody reads its stdout** ([`with-the-load-1.txt` L359-L363](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L359-L363)). It then prints no more lines and no count.
  - What the line says of a second signal that the parent holds stays.
- [L61](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L61), "A second interrupt leaves no count", goes. A new downside says that the lines and the count can stop short after 1 s.
- **Considered Options** gains three: purba prints only the text of what still ran, prints only the lines of the cases that still ran, or prints the lines with no count.
- **The facts** gain the scores. The lines of each case that started scored 4.33 and 3.67, and the text alone 2.00. With the count, they scored 5.00 and 4.67, and without it 4.00 and 3.00. The first number is with four cases at once, and the second with one.

### 3. Lines of other records that follow

- **[purba hides what a case wrote](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome):** [L53](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L53) and [L78](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L78) link the changed record for what a second interrupt prints, and for the 1 s. [L79](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L79) and [L93](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L93) go.
- **[What a case wrote prints under its line](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/what-a-case-wrote-prints-under-its-line-below-wrote.md#decision-outcome):** the last sentence of [L52](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/what-a-case-wrote-prints-under-its-line-below-wrote.md?plain=1#L52) goes, because the text at a second interrupt now has the line of its case.
- **[A test's stdout and stderr are never a terminal](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome):** [L41](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md?plain=1#L41) links the new record for whose turn it is. [L53](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md?plain=1#L53) and [L60](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md?plain=1#L60) go.
- **[purba starts the next test when a case ends](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome):** [L45](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L45) says that a second interrupt prints the lines that wait. In [L50](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L50), only a death of purba loses them. [L53](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L53) goes. So does the option in [L29](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L29), which is now the answer, and the fact in [L22](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L22) that it answered.
- **[An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome):** [L78](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L78) gives the 1 s as the bound, and links the changed record.
- **[A first interrupt stops each case that runs](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome):** [L57](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md?plain=1#L57) links the changed record for what purba writes before it dies.
- **[purba can run the cases of a module side by side](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#confirmation):** [L55](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L55) links the new record in place of this issue.

### Disclosed

- **The 1 s is my choice.** The prototype ended 0.00 to 0.03 s after the second Ctrl-C in each other scenario, also with 60 failures of 10 kB ([`with-the-load-1.txt` L331-L357](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L331-L357)).
- **A second interrupt prints no `rerun` line,** also when a case failed ([`with-the-load-1.txt` L172-L173](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L172-L173)). `main` prints none after a first interrupt either ([`lib.rs` L264-L267](https://github.com/kalonji-tools/purba/blob/ea55c1ad/crates/command/src/lib.rs#L264-L267)).
- **A case that waits for a replay at the second interrupt is `interrupted`,** because its outcome needs the replay. The prototype does so ([`zygote.rs` L655-L657](https://github.com/kalonji-tools/purba/blob/42cbe9fd/crates/execution/src/zygote.rs#L655-L657)), and no run shows it.
- **After a first Ctrl-C at the prompt, the debugger stays until the tester leaves it,** and the other cases stop ([`with-the-load-1.txt` L184-L200](https://github.com/kalonji-tools/purba/blob/42cbe9fd/proto/1808/raw/with-the-load-1.txt#L184-L200)). The debugger holds the interrupt back, as [the record of an interrupt](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L52) allows. So no line changes.
- **The candidate that this issue still held is decided already.** [purba hides what a case wrote](https://github.com/kalonji-tools/purba/blob/ea55c1ad/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) holds the text for each number of cases at once. Whether a file or a pipe holds it is left to the build. The prototype uses files, and leaves them in the temporary folder when the 1 s runs out.
- **Two bugs stay on their own issues:** [A second Ctrl-C at the prompt of `pdb` can leave the terminal showing nothing that is typed](https://github.com/kalonji-tools/purba/issues/1894), and [On CPython 3.13, the first `breakpoint()` of a case shows the statement after it](https://github.com/kalonji-tools/purba/issues/1898).
- **`CONTEXT.md` does not change.** The new line uses no word of purba's own (a judgement).

> [Post pass 1 of #1899](https://github.com/kalonji-tools/purba/pull/1899#issuecomment-8141255940) found wrong sentences in this spec, after it posted: its breaches 17 to 19. The new record holds the corrected sentences, and the pass holds the links.
