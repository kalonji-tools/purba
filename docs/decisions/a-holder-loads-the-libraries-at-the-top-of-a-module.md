# A holder loads the libraries at the top of a module

## Context and Problem Statement

The zygote of each module loads the libraries of its module again.
In six real suites, several modules import the same libraries.
No title on `main` answers whether modules share the load of a library.

Each fact below that names a file comes from a run of the prototype.
Each run used Linux and CPython 3.12.15, unless its row names another platform.

| fact | source |
|---|---|
| purba forks a zygote for each module, and the zygote loads the module | [the glossary, L445 at `8126b019`](https://github.com/kalonji-tools/purba/blob/8126b019/CONTEXT.md?plain=1#L445) |
| modules that import what the modules of a real suite import, but for pytest, the suite's own files and three names that did not load, with one trivial test each, on `main`'s way and with a holder: networkx 21.6 s and 4.0 s, pydantic 5.1 s and 3.0 s, rich 2.4 s and 2.2 s, click 1.6 s and 1.0 s, jinja2 1.8 s and 0.8 s, attrs 1.0 s and 0.5 s | [`suites-large.txt` L2-L5](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/suites-large.txt#L2-L5) and [`suites-small.txt` L1-L4](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/suites-small.txt#L1-L4) at `d4852eb0` |
| on pydantic's 113 modules, the imports above each other statement, with the standard library, took 4.7 s, and `main`'s way 5.1 s | [`suites-large.txt` L4 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/suites-large.txt#L4) |
| a holder for each of these 113 modules made 80 holders | [`suites-large.txt` L5 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/suites-large.txt#L5) |
| the peak memory of the same modules on `main`'s way, with holders until the end of the run, and with holders that end after the last module that needs them: networkx 29, 190 and 53 MB, pydantic 23, 508 and 164 MB, rich 19, 306 and 35 MB, click 16, 76 and 27 MB, jinja2 22, 91 and 37 MB, attrs 12, 48 and 23 MB | [`memory.txt` L1-L24 at `b71073e7`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/memory.txt#L1-L24), and [issuecomment-8150050922.md L14, L18](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8150050922.md) for what it counts |
| the median times of these two ways to end a holder are at most 0.03 s apart in each suite | [`early.txt` L1-L12 at `b71073e7`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/early.txt#L1-L12) |
| 25 of 29 scenarios give the same screen, exit code, log and processes left with a holder as without one, with one case at a time and with four, and with either end of a holder | [`probe-always.txt` L1-L59 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/probe-always.txt#L1-L59) and [`probe-early.txt` L1-L59 at `b71073e7`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/probe-early.txt#L1-L59) |
| the other four are a library that keeps its pid, reads which module imports it, counts `sys.modules`, or writes a file as it loads | [`probe-always.txt` L38-L43, L46-L47 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/probe-always.txt#L38-L47) and [issuecomment-8145687204.md L21-L22](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8145687204.md) |
| with a holder only where a second module imports the library, the first three of those four read otherwise alone than beside another module; with a holder for each module, they see a holder both times | [`alone.txt` L1-L9 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/alone.txt#L1-L9) |
| one module that imports networkx takes a median of 98 ms without a holder, and 101 ms with one | [`one-module.txt` L2, L4 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/one-module.txt#L2-L4) |
| a holder shares 19 of 27 popular import names; the other eight change the warning filters as they load | [`libraries.txt` L1-L29 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/libraries.txt#L1-L29) |
| with the filters put back, a holder shares seven of those eight | [`libraries.txt` L30-L39 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/libraries.txt#L30-L39) |
| ten modules that import numpy and pandas pass behind such a holder, and `main`'s way blocks them | [`pandas.txt` L2-L8 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/pandas.txt#L2-L8) |
| the import of boto3 1.45.8 adds the import hook of its own copy of `six` | on CPython 3.12.15 with dateutil 4.0.0, `python -I -c 'import sys, boto3; print([type(x).__module__ for x in sys.meta_path if "Six" in type(x).__name__])'` prints `['botocore.vendored.six']` |
| two modules whose library imports `random` draw the same value at their top in 20 of 20 runs behind one holder, and in 0 of 20 on `main`'s way | [`draws.txt` L1-L2 at `d4852eb0`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/draws.txt#L1-L2) |
| on macOS with CPython 3.13, on Intel and on ARM, and with a holder only where a second module imports the library, the scenarios that differ from `main`'s way are those of Linux and one more: a process that a refused library started stays alive | [issuecomment-8145687204.md L56-L58](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8145687204.md), and L16-L17 of [`macos-intel.txt`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/macos-intel.txt#L16-L17) and of [`macos-arm.txt`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/macos-arm.txt#L16-L17) at `d4852eb0` |

## Considered Options

- **Each zygote loads the libraries of its module, as on `main`.** Ten modules that import networkx load it ten times.
- **Share each library that the top level of a module imports.** A module that sets an environment variable above an import then sets it too late.
- **Share the imports above each other statement, the standard library too.** An `import os` at the top of one module then keeps it from a shared library. It also saves less time on pydantic than a holder does.
- **A holder only where a second module imports the library.** A test can then read something else alone than beside another module, and [the first quality](../../LANDSCAPE.md#the-quality-priorities) refuses that.
- **Keep each holder until the end of the run.** pydantic's modules then take 508 MB in place of 164 MB, and the run is no faster.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A [holder](../../CONTEXT.md#holder) loads the libraries at the top of a module, and forks the zygote of the module.**
It won because modules whose imports start with the same libraries share one load of those libraries.
A library that keeps its pid, reads its importer or counts `sys.modules` also sees a holder, whether its module runs alone or beside others.
No build lands on today's execution.

1. purba reads the imports at the top of the module, down to the first other statement. A docstring and an import from `__future__` end nothing. A relative import ends the list.
2. purba leaves each import of the standard library out of the list.
3. The list ends at the first library that a holder refused. It also ends at a library that shares its name with a file or a folder in the [base folder](../../CONTEXT.md#base-folder).
4. A holder imports the libraries of the list, in the order of the module. Modules whose lists start alike share the holder of that start.
5. The holder forks the zygote, and the zygote loads the module. When the list is empty, purba forks the zygote, as on `main`.

- **A module that runs alone gets a holder too.**
- **A holder ends after the last module that needs it.** purba reads the imports of each module before the first module loads. That is [no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome), because it changes no order and no test.
- **A holder refuses a library whose import it cannot share.** The table below names each reason. The zygote then loads that library, and each one after it, as on `main`.
- **A holder stops as a zygote does.** [An interrupt](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) stops it. purba forks [the guard](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) before the first holder. The guard ends each holder when purba dies.
- **purba ends each child of a library that a holder refuses.**
- **The zygote runs the `atexit` functions that its libraries registered in the holder.** That is an exception to [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome). The holder runs none of them.
- **purba prints no line for a refused library.** No outcome changes, and the tester cannot change the library.
- **No option turns the holder off.**
- **An import hook is no reason to refuse.** `six` adds one, and boto3 imports its own copy of `six`.
- **The file that libffi keeps open is no reason to refuse.** On Linux, purba makes a callback of `ctypes` before it forks the first holder, so libffi opens the file before that fork. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds how.
- **purba puts the warning filters back after each import.** [purba removes the warning filters that a library adds](purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md#decision-outcome) holds the rule.
- **purba seeds `random` in the holder before each library loads, from the seed of the run and the library.** It does so before the holder lists its descriptors, because on Linux a CPython without `os.getrandom` keeps `/dev/urandom` open after `import random`. So the holder shares a library that imports `random`. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#context-and-problem-statement) holds the probe. The zygote gets the seed of the run and its module before its load, as [the record of the seed](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) says. [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) holds which other generators the seed reaches.

| a holder refuses a library whose import | such as |
|---|---|
| fails, or ends the process | an exception, `os._exit` |
| runs past the [time limit](a-case-may-run-for-60-s-by-default.md#decision-outcome) | a loop that never ends |
| speaks | a warning, a write to stdout or stderr |
| leaves what a fork does not carry | a Python thread, a file descriptor, a shared mapping, a process |
| changes the process for the module | a signal handler, a hook of `sys` or of `threading`, a stream, a trace, the environment, `sys.path`, the current folder |

**Downside:**

- **A library that keeps its pid, reads its importer or counts `sys.modules` stores what it saw in the holder.** purba does not detect it.
- **A library that writes a file as it loads writes it once for each holder of that library, and not once for each module.** A judgement: when a test deletes that file, a later module does not find it.
- **A refused library loads once more, in the holder.** What its import does outside the process happens once more too.
- **A library that hangs waits for the time limit twice.** The holder waits once, and then the zygote waits again. That is a judgement.
- **The prototype does not end each process that a refused library started.** It ends such a process on Linux alone ([issuecomment-8145687204.md L58](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8145687204.md)). When the import ended the holder, the process lives on ([issuecomment-8149397560.md L4, L17](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8149397560.md)).
- **The prototype's zygote runs the `atexit` functions of the last holder only.** A holder that another holder forked drops those of the holder that forked it ([issuecomment-8149397560.md L3, L12-L16](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8149397560.md)).
- **In the prototype, neither the guard nor a first interrupt signals a holder that waits for purba.** No run showed it. That holder ends when purba closes its socket ([issuecomment-8149397560.md L6](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/issuecomment-8149397560.md)).
- **A holder does not share an import below another statement.** An `if TYPE_CHECKING:` or a `try:` above it ends the list.
- **A `random.seed(0)` that a library calls as it loads does not reach the top of the module.** Each case gets its own seed, with a holder and without one.
- **A judgement: a library in a holder does not see a file in the base folder that hides a module which the library imports.** No run showed it.
- **A run with holders needs more memory than a run on `main`'s way.** pydantic's modules took 164 MB in place of 23 MB. No run measured it on macOS, or with several cases at a time.
- **No run took a whole real suite, a time limit, free-threaded CPython, or a holder for a lone module on macOS.**

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `process` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) decided this record.
[purba makes no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome) holds its other answer.

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds what the zygote does after its module loads.
[A worker loads each module once, and command hands each module once](a-worker-loads-each-module-once.md#decision-outcome) holds how often a module loads.

## Evidence

- **[shared-load-prototype](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/).** The agent's findings on [Does sharing the load of a library between modules keep each outcome, and how much time does it save?](https://github.com/kalonji-tools/purba/issues/1903) and the agent's three later comments, as they read on 2026-12-28, and files of `proto/1903-shared-loads` at `d4852eb0` and `b71073e7`. The first of the three replaces the seconds of the findings, which are up to 2.3 times too high. `pandas.txt` shows that L33 of `README.md` is wrong. The files call `main`'s way `off` or `today`, and a run with holders `always`, `early` or `a holder`. In the `probe-*.txt` files `lead` is such a run, but elsewhere it means a holder only where two modules import the library.
- **[holder-decision](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/holder-decision/).** The agent's spec on [Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `1652588e`. The person agreed to its two drafts.
