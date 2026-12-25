## Spec

**purba can run the cases of a module side by side from the module's zygote, and it runs the modules in turn. `CONTEXT.md` names Worker as the code in a zygote that loads a module and runs the steps of each test.** The person decided this on 2026-12-25 ([the answers of the grilling, D1 and D8](https://github.com/kalonji-tools/purba/issues/1779#issuecomment-8067976207)). Each line below is at `c1792f58`. No line of `crates/` changes.

1. **One new record holds D1, as [a new question gets a new record, L43](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L43) asks.** No title on `main` says what runs side by side. Its draft title is "purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn". It and [Execution runs the modules of a run](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md) link each other, each in one line.
   - **Decision Outcome.** One zygote forks up to N cases of its module at once. The modules of a run still go in turn. It won because it is the only shape that saves time in a run of one module, and at 16 modules it saves about as much as modules side by side.
   - **Considered Options.** One case at a time, as on `main`: it saves nothing, and 4 cases at once cut 53% to 75% of a run of 960 tests. Modules side by side, a zygote for each: a run of one module gains nothing.
   - **Downside.** Side by side, six rules of `main` break, and each has an issue of its own (the list in Confirmation). The CPU of a case grows with the count: at 16, a case takes 2.1 to 3.5 times its CPU alone. A judgement: the prototype waits for any child through a pidfd, which only Linux has.
   - **Confirmation.** No command checks it yet. [Which part holds each job of execution, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides where it is built. It names the six issues: [How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804), [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805), [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806), [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807), [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808) and [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809).
   - **Evidence.** A copy of each comment that a fact row cites, and of this spec.
2. **`CONTEXT.md` gets the term Worker (D8)**, between Walking skeleton and Zygote: "The code in a [zygote](#zygote) that loads a module, and runs the steps of each test in the processes that the zygote forks." It matches [the record of a worker, L27](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-worker-loads-each-module-once.md?plain=1#L27) and [`forked.rs` L2-L3](https://github.com/kalonji-tools/purba/blob/c1792f58/crates/execution/src/forked.rs#L2-L3). No noun names the cases that run at once.
3. **Four lines that use "worker" for one of many runners are rewritten,** so that the word keeps the sense of item 2:

   | line | on `main` | after |
   |---|---|---|
   | [the record of a run, L42](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L42) | the timeout of a test, the workers and the plan of a run | the timeout of a test, the cases that run at once and the plan of a run |
   | [the record of configuration, L86](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L86) | the timeout, the workers and the import roots in execution | the timeout, the count of cases at once and the import roots in execution |
   | [an invariant needs no design of its own, L48](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L48) | no outcome depends on the worker that ran the test | no outcome depends on the cases that ran beside the test |
   | [the landscape, L18](https://github.com/kalonji-tools/purba/blob/c1792f58/LANDSCAPE.md?plain=1#L18) | no outcome depends on the worker that ran the test | no outcome depends on the cases that ran beside the test |

   - **What stays.** A line of a Context, such as [the record of a run, L18](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L18), stays: a Context fact is a frozen justification. "The worker protocol" and "a worker can be another process" already use the sense of item 2.
   - **What another issue changes.** [The risk, L167](https://github.com/kalonji-tools/purba/blob/c1792f58/LANDSCAPE.md?plain=1#L167), and its row in [a design in depth waits for what it assumes, L68](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md?plain=1#L68), leave through [The line of execution links its records, and execution leaves the order of design](https://github.com/kalonji-tools/purba/issues/1792) (D9).

| fact that the person weighed | source |
|---|---|
| 4 cases at once cut a run of 960 tests by 53% to 75%, and 16 cases by 71% to 92% | [the side-by-side prototype](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512) |
| modules side by side saved about as much at the same count, but only up to one process for each module | the same |
| at 16, a case that uses the CPU took 2.1 to 3.5 times its CPU alone | the same |
| with 4 cases at once, six rules broke: the stock, the interrupt, a second interrupt, the output, the replay and the order | the same |
| pytest-xdist saved at most 51% of a suite's time, and two of six suites ran slower at every count | [the measure of many workers](https://github.com/kalonji-tools/purba/issues/1778#issuecomment-8062615409) |
| no runner orders tests across its workers | [the research on many workers](https://github.com/kalonji-tools/purba/issues/1777#issuecomment-8052366680) |
| the risk "an outcome depends on the worker" scores probability high and impact high | [the landscape, L167](https://github.com/kalonji-tools/purba/blob/c1792f58/LANDSCAPE.md?plain=1#L167) |

> [Post pass 1 of #1811](https://github.com/kalonji-tools/purba/pull/1811#issuecomment-8068655960) found eight breaches in this spec, C5 to C12 of [its breaches](https://github.com/kalonji-tools/purba/pull/1811#user-content-pass-1-breaches). The record corrects each one that it repeats, and the pull request asks the person about each under "What you must decide".
>
> - Item 1, "No title on `main` says what runs side by side.": a judgement that does not say so (C5).
> - Item 1, Downside, "each has an issue of its own": the replay has no issue, both interrupts share one, and two issues answer none of the six breaks (C6).
> - Item 1, Downside, "A judgement: the prototype waits for any child through a pidfd": a line of the prototype decides the wait, and only "which only Linux has" is a judgement (C7).
> - Item 3, "Four lines": `purba-divides-by-responsibility-and-not-by-language.md` L44 is a fifth (C8).
> - "What stays", "the worker protocol": it links no line, and two records use it for oxitest's protocol (C9).
> - "What another issue changes", the row of a design in depth, L68: no linked line sends it to #1792 (C10).
> - The fact table, "the order": the prototype kept the order, and the sixth break is a slow case that holds back the cases after it (C11).
> - The fact table, "no runner orders tests across its workers": the research says "No runner read here" (C12).

> [Post pass 2 of #1811](https://github.com/kalonji-tools/purba/pull/1811#issuecomment-8069211959) found three more breaches, C5 to C7 of [its breaches](https://github.com/kalonji-tools/purba/pull/1811#user-content-pass-2-breaches). The pull request asks the person about each under "What you must decide".
>
> - The mark above, "two issues answer none of the six breaks": a judgement that does not say so (C5).
> - "What stays", "a worker can be another process": it links no line, which is [an invariant needs no design of its own, L47 at `c1792f58`](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L47) (C6).
> - "What stays", "a Context fact is a frozen justification": no record line holds it, and `.template.md` L25 freezes only a number (C7).
