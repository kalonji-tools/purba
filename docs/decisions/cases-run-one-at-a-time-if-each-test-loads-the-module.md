# Cases run one at a time if each test loads the module

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
By [a load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome), each case repeats what such a load does.
[Cases run one at a time if a load leaves a process alive](cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md#decision-outcome) says how the cases run after a load that leaves a process alive.
No title on `main` says how the cases run after any other load that makes each test load its module.
That is a judgement.

| fact | source |
|---|---|
| one zygote forks up to N cases of its module at once | [the record of the cases side by side, L31 at `0e97bcbf`](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L31) |
| a load that leaves a file descriptor, a shared mapping or a Python thread makes each test load the module in its own process, and the zygote lists its descriptors and its shared mappings just before the load and just after it | [the record of such a load, L34-L35, L39 at `0e97bcbf`](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L34-L39) |
| in each of 15 scenarios, 12 of 12 runs at N=4 gave the outcomes of N=1 one at a time; side by side, 0 of 12 did in 8 of the scenarios | [`scenarios.sh` L4, L10, L13 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L2-L95 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L2-L98 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| side by side, a module that makes an event loop and one that opens a file to read gave the outcomes of N=1 in each run, and one that binds a fixed port gave them in none | [`scenarios.sh` L63-L66, L91-L99 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L21-L26, L53-L64 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L22-L27, L56-L67 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| side by side, test 1 read the line that test 4 wrote to a log | [`scenarios.sh` L67-L71 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`file-log-side.out` L1-L4 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/file-log-side.out) |
| where a thread of the load wrote a fixed file, and closed it after each line, no run side by side gave the outcomes of N=1 | [`scenarios.sh` L48-L62 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L14-L20 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L15-L21 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| where a load wrote a csv, closed it and left an event loop, a test did not read each of the 20,000 rows in 9 of 80 runs side by side; one at a time, 80 of 80 runs gave the outcomes of N=1; in one run side by side on CPython 3.12.15, a test read 11,635 rows | [`scenarios.sh` L127-L138 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`csv-3.12.15.txt` L2-L9 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/csv-3.12.15.txt), [`csv-3.14.4.txt` L2-L8 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/csv-3.14.4.txt), [`loop-and-rewrite-side.out` L7-L10 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/loop-and-rewrite-side.out), [`README.md` L33 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/README.md) |
| where each case gets a replay, each run one at a time loaded the module 17 times: once first, then for 8 cases and 8 replays | [`README.md` L12, L26 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/README.md), [`scenarios.sh` L22, L100-L105, L160 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios.sh), [`scenarios-3.12.15.txt` L90-L93 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt` L93-L96 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/scenarios-3.14.4.txt) |
| on CPython 3.12.15, 20 tests of a module that makes an event loop took 1,160 ms at N=1, and at N=4 1,173 ms one at a time and 364 ms side by side, the median of 5 runs | [`cost.sh` L6, L12, L16-L17 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/cost.sh), [`cost.txt` L5-L7 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/cost.txt) |
| a module of 20 tests that imports `random` loaded 21 times on uv's CPython 3.13.13 and 3.14.4, which have no `os.getrandom`, and once on 3.12.15, which has it | [`urandom.sh` L2-L7 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/urandom.sh), [`urandom.txt` L2-L10 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/urandom.txt), [`issuecomment-8157667967.md` L46-L50](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/one-at-a-time-answers/issuecomment-8157667967.md) |
| on CPython 3.13.13, a module of two tests that imports `random` loaded 3 times, and once where purba seeded `random` before the load | [the record of the seed of `random`, L19, L45 at `0e97bcbf`](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L19) |
| on uv's CPython 3.13.13, with no `conftest.py`, 610 of the 676 test modules of six suites loaded; 578 of them left `/dev/urandom` open, and none left anything else | [`README.md` L39 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/README.md), [`left.py` L2-L5 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/left.py), [`left-summary.txt` L1-L8 at `19267c5a`](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/left-summary.txt) |

## Considered Options

- **Side by side.** In 8 of 15 scenarios, no run at N=4 gave the outcomes of N=1. A test read what another test wrote to a log.
- **By what the load left.** Two loads that each make an event loop do not meet. Two loads that bind the same port do. A load that left only an event loop also wrote a csv. In some runs side by side, a test did not read each row of it. The zygote's lists of descriptors and mappings do not show what a thread writes.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**When each test loads its module, the cases of the module run one at a time, at each count of cases at once.**
One at a time, each run of each scenario gave the outcomes of N=1.

- **A load that leaves a Python thread, a file descriptor or a shared mapping makes each test load the module.** So does one that leaves a process alive. [Cases run one at a time if a load leaves a process alive](cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md#decision-outcome) says how the cases run after that load.
- **purba starts a case of such a module after the case before it, and each replay of that case, ends.** The tester wrote a load that runs once. Two loads meet on a port or a file only because each case loads the module.
- **purba knows it before it forks a case.** Just after the load, the first zygote looks for a Python thread, a process, a new descriptor and a new mapping.
- **A list that the zygote cannot read counts as one that holds a new descriptor or a new mapping**, as in [the record of such a load, L40 at `0e97bcbf`](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L40).
- **No line says so.** A run at N=4 then gives the screen of N=1.

**Downside:**

- **Such a module saves nothing when the count rises, and no line tells the tester why.** The row of the 20 tests of a module that makes an event loop gives the times.
- **A module whose cases would give the outcomes of N=1 side by side runs them one at a time too.** One is a module that makes an event loop. Another is a module that opens a file to read.
- **Until purba seeds `random` before the zygote's first list, each test of a module that imports `random` loads that module.** That holds on Linux, on a CPython without `os.getrandom`. [purba seeds `random` in each case, and a replay and a reader draw what their case drew](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) decided that seed. The row of the six suites says how many test modules leave `/dev/urandom` open on uv's CPython 3.13.13. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) says why the seed ends those loads.
- **Until purba makes a callback of `ctypes` before the zygote's first list, each test loads its module if the load leaves libffi's descriptor.** That holds on Linux. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) says which loads leave it, and why the callback ends those loads.
- **No probe ran on macOS.**

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome) leans on this record for a module that each test loads.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds why a Python thread makes each test load the module.
[A load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) holds why a process does.
These records name this one as an exception:

- [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome)
- [purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome)
- [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome)

[May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857) decided this record.

## Evidence

- **[one-at-a-time-answers](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/one-at-a-time-answers/).** The agent's table of the answers on [May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857), as it read on 2026-12-28, before post pass 1 marked it.
- **[one-at-a-time-decision](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/one-at-a-time-decision/).** The agent's spec on [May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `0e97bcbf`.
- **[load-side-by-side-prototype](../evidence/cases-run-one-at-a-time-if-each-test-loads-the-module/load-side-by-side-prototype/).** Each file of `proto/1857/` on the branch `proto/1857-load-side-by-side` at `19267c5a`. `README.md` names the folders `scripts/` and `raw/`, and this item holds the files of both. `scenarios.sh`, `cost.sh` and `urandom.sh` ran on Linux, on the wheel of `cc8dd613`, as `README.md` L5-L6 says. `left.py` runs no purba: it imports one test module in a fresh process, and lists what the import leaves.
