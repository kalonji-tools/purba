# Cases run one at a time if a load leaves a process alive

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
By [a load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome), each case of such a module starts the process again.
No title on `main` says how the cases of such a module run.
That is a judgement.

| fact | source |
|---|---|
| one zygote forks up to N cases of its module at once | [the record of the cases side by side, L31 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L31) |
| a load that leaves a process alive makes each test load the module, and the first zygote sees that process just after the load | [the record of a load's process, L52 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L52) |
| with a fixed port or a fixed file at N=4, 36 of 36 runs gave the outcomes of N=1 one at a time, and 0 of 36 side by side | [`scenarios.sh` L5 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L2-L11, L18-L38 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L2-L10, L17-L40 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| side by side, a test read 4 where its own server gives 1 | [`fixed-port-side.out` L1-L4 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/fixed-port-side.out) |
| where each case gets a replay, each run one at a time loaded the module 17 times: once first, then for 8 cases and 8 replays | [`server-module.txt` L3-L4 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/server-module.txt), [`scenarios.sh` L30, L39-L44, L101 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L18-L23 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L17-L22 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| with a server on a free port, or a `multiprocessing.Lock()` on CPython 3.14.4, each run side by side gave the outcomes of N=1 | [`scenarios-3.12.15.txt` L12-L17 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L11-L16, L41-L46 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| on CPython 3.12.15, 20 tests whose load starts a server on a free port took, at N=4, 3,991 ms one at a time and 1,196 ms side by side, the median of 3 runs, and 3,886 ms at N=1, in one run | [`cost.sh` L7, L13, L17-L18 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/cost.sh), [`cost.txt` L2, L4, L6 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/cost.txt) |
| on CPython 3.14.4, 20 tests whose load makes a `multiprocessing.Lock()` took, at N=4, 5,152 ms one at a time and 1,537 ms side by side, the median of 3 runs, and 4,990 ms at N=1, in one run | [`cost.sh` L9, L13, L17-L18 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/cost.sh), [`cost.txt` L3, L5, L7 at `cc8dd613`](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/cost.txt) |
| no line says that a case that takes a stock ran alone | [the record of a case that takes a stock, L48 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L48) |

## Considered Options

- **Side by side.** With a fixed port or a fixed file, no run at N=4 gave the outcomes of N=1. A test read the server of another case.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**The cases of a module whose load leaves a process alive run one at a time, at each count of cases at once.**
With a fixed port or a fixed file, each run one at a time gave the outcomes of N=1.

- **purba starts a case of such a module after the case before it, and each replay of that case, ends.** Each case loads the module, so each starts the process again. The tester wrote a load that starts one process. Two processes meet on a port or a file only because each case starts one.
- **purba knows it before it forks a case.** The first zygote lists its children just after the load.
- **No line says so.** A run at N=4 then gives the screen of N=1, as for a case that takes a stock.
- **A suppression of `process-left-alive` changes nothing here.** The process is still alive.

**Downside:**

- **Such a module saves nothing when the count rises, and no line tells the tester why.** The row of the tests whose load starts a server gives the times.
- **A module whose cases would give the outcomes of N=1 side by side runs them one at a time too.** One is a module whose server takes a free port. Another is a module that makes a `multiprocessing.Lock()` as it loads, on CPython 3.14. The row of the lock gives the times.
- **On macOS, the zygote sees only its own children, as [the record of a load's process, L73 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L73) says.** So the cases of a module whose load starts a process by a double fork can run side by side there. No probe ran on macOS, so that is a judgement.

## Confirmation

No command checks it yet.
[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.
[May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857) asks the same of the other loads that make each test load its module.
[A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome) leans on this record for a module whose load leaves a process alive.
These records name this one as an exception:

- [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome)
- [purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome)
- [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome)

[May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843) decided this record.

## Evidence

- **[one-at-a-time-answers](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/one-at-a-time-answers/).** The agent's table of the answers on [May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843), as it read on 2026-12-28.
- **[one-at-a-time-decision](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/one-at-a-time-decision/).** The agent's spec on [May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `1fbce502`.
- **[load-side-by-side-prototype](../evidence/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive/load-side-by-side-prototype/).** Each file of `proto/1843/` on the branch `proto/1843-load-side-by-side` at `cc8dd613`. `README.md` names the folders `scripts/` and `raw/`, and this item holds the files of both. `scenarios.sh` and `cost.sh` ran on Linux, on the wheel of `b1745b3e`, as `README.md` L13 says. `fixed-port-side.out` is the output of one run of purba that `scenarios.sh` started, on CPython 3.12.15, with a fixed port and the cases side by side.
