# purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn

## Context and Problem Statement

Execution runs one case at a time.
[Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome) gives execution the cases that run at once.
The risk "an outcome depends on the worker" lands on execution.

| fact | source |
|---|---|
| execution runs the tests of each module in turn | [the record of a run, L40 at `c1792f58`](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L40) |
| the risk "an outcome depends on the worker" scores probability high and impact high | [the landscape, L167 at `c1792f58`](https://github.com/kalonji-tools/purba/blob/c1792f58/LANDSCAPE.md?plain=1#L167) |
| no runner that the research read orders tests across workers | [issuecomment-8052366680.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/many-workers-research/issuecomment-8052366680.md) |
| pytest-xdist saved at most 51% of a suite's time, and two of six suites ran slower at every count | [issuecomment-8062615409.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/many-workers-measure/issuecomment-8062615409.md) |
| 4 cases at once cut a run of 960 tests by 53% to 75%, and 16 cases by 71% to 92% | [issuecomment-8066871512.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md) |
| modules side by side saved about as much at the same count, but only up to one process for each module | [issuecomment-8066871512.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md) |
| at 16, a case that uses the CPU took 2.1 to 3.5 times its CPU alone | [issuecomment-8066871512.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md) |
| with 4 cases at once, the Rust code of execution broke in six places: the stock, the interrupt, a second interrupt, the output, the replay, and a slow case that holds back the cases after it | [issuecomment-8066871512.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md) |

## Considered Options

- **One case at a time, as on `main`.** It saves nothing, and 4 cases at once cut 53% to 75% of a run of 960 tests.
- **Modules side by side, a zygote for each.** A run of one module gains nothing.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**One zygote forks up to N cases of its module at once.**
It won because it is the only shape that saves time in a run of one module.
At 16 modules, it saves about as much as modules side by side.
The modules of a run still go in turn.

**Downside:**

- **When cases run side by side, the code of execution breaks in six places.** Confirmation lists the records that decide what changes when cases run side by side.
- **The CPU of a case grows with the count of cases at once.** When 16 cases ran at once, a case that used the CPU took 2.1 to 3.5 times the CPU that it took alone.
- **A judgement: only Linux has a pidfd.** The zygote of the prototype polls a pidfd of each child ([issuecomment-8066871512.md L81](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md)).

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution.
[purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome) says what purba waits for.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds the cases side by side.

The records below decide what changes when cases run side by side:

- [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome)
- [A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome)
- [Cases run one at a time if a load leaves a process alive](cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md#decision-outcome)
- [Cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome)
- [purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome)
- [purba interrupts each case that still runs at a refused write](purba-interrupts-each-case-that-still-runs-at-a-refused-write.md#decision-outcome)
- [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome)
- [A first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome)
- [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome)

A replay needs a pipe of its own ([issuecomment-8066871512.md L3](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/issuecomment-8066871512.md)).
A judgement: it needs nothing else, so no issue decides it.

[Does purba run the tests of a run on many workers?](https://github.com/kalonji-tools/purba/issues/1779) decided this record.

## Evidence

- **[side-by-side-prototype](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-prototype/).** The agent's answer to [How much time does purba save when it runs modules or cases side by side, and what breaks in its Rust code?](https://github.com/kalonji-tools/purba/issues/1802), as it read on 2026-12-25. It times a grid of 960 tests on `main` and on a prototype that runs cases side by side, and probes what breaks.
- **[many-workers-measure](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/many-workers-measure/).** The agent's answer to [How much of a suite's time can many workers save, and what does purba spend on each case?](https://github.com/kalonji-tools/purba/issues/1778), as it read on 2026-12-25. It times six suites under pytest-xdist, and the cost of a case of purba.
- **[many-workers-research](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/many-workers-research/).** The agent's answer to [How do test runners run tests on many workers, and what has that cost them?](https://github.com/kalonji-tools/purba/issues/1777), as it read on 2026-12-25. It reads how other runners split tests over workers, and what that cost them.
- **[side-by-side-decision](../evidence/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn/side-by-side-decision/).** The agent's spec on [Does purba run the tests of a run on many workers?](https://github.com/kalonji-tools/purba/issues/1779), as it read on 2026-12-25. It reads `main` at `c1792f58`. Its decisions come from the person on that day. Two marks at its end name the breaches that post passes 1 and 2 found in it. The person agreed to it.
