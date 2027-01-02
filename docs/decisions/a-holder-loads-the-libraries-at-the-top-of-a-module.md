# A holder loads the libraries at the top of a module

## Context and Problem Statement

The zygote of each module loads the libraries of its module again.
In six real suites, several modules import the same libraries.
No title on `main` answers whether modules share the load of a library.

Each fact of the table below that names a file comes from a run of a prototype.
Each run that this record names used Linux and CPython 3.12.15, unless its line names another platform or version.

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
| networkx keeps its tests inside its package. Its 269 modules took 45.1 s on `main`'s way, and 45.1 s when the list ends at a name that the base folder holds. They took 17.4 s with the base folder first on `sys.path` | [`suites-networkx.txt` L2-L11 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/suites-networkx.txt#L2-L11) |
| a library that tries `import tools` misses the `tools.py` beside the test, when its holder has no base folder on `sys.path` | on CPython 3.14.4, [`probe-3.14.txt` L237-L243 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/probe-3.14.txt#L237-L243) |
| when each zygote runs the exit functions of its libraries, a library that removes its temporary folder at exit loses it after the first module, and the tests of the second fail | on CPython 3.14.4, [`probe-3.14.txt` L53-L60 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/probe-3.14.txt#L53-L60) |
| a holder refuses 5 of 33 popular import names: matplotlib, `matplotlib.pyplot`, requests and `PIL.Image` for an `atexit` function, and sklearn for a change to the environment | [`libraries.txt` L1-L34 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/libraries.txt#L1-L34) |
| with `gc.freeze()` in each holder, networkx's modules took 10.2 s, and `gc.get_objects()` in a test missed the objects of a library | [`suites-networkx.txt` L16 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/suites-networkx.txt#L16), and on CPython 3.14.4 [`probe-3.14.txt` L75-L81 at `a278bb00`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/probe-3.14.txt#L75-L81) |

## Considered Options

- **Each zygote loads the libraries of its module, as on `main`.** Ten modules that import networkx load it ten times.
- **Share each library that the top level of a module imports.** A module that sets an environment variable above an import then sets it too late.
- **Share the imports above each other statement, the standard library too.** An `import os` at the top of one module then keeps it from a shared library. It also saves less time on pydantic than a holder does.
- **A holder only where a second module imports the library.** A test can then read something else alone than beside another module, and [the first quality](../../LANDSCAPE.md#the-quality-priorities) refuses that.
- **End the list at a name that the base folder holds.** A project that keeps its tests inside its package, as networkx does, then shares nothing.
- **Let each zygote run the exit functions of its libraries.** A library that removes its temporary folder at exit then breaks the next module.
- **Call `gc.freeze()` in each holder.** It saves more time, but a test that reads `gc.get_objects()` then misses the objects of the library.
- **Keep each holder until the end of the run.** pydantic's modules then take 508 MB in place of 164 MB, and the run is no faster.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A [holder](../../CONTEXT.md#holder) loads the libraries at the top of a module, and forks the zygote of the module.**
It won because modules whose imports start with the same libraries share one load of those libraries.
A library that keeps its pid, reads its importer or counts `sys.modules` also sees a holder, whether its module runs alone or beside others.

1. purba reads the imports at the top of the module, down to the first other statement. A docstring and an import from `__future__` end nothing. A relative import ends the list. The package of the module comes first, because Python loads it before the module.
2. purba leaves each import of the standard library, and of `purba`, out of the list.
3. The list ends at the first library that a holder refused for a module of the same [base folder](../../CONTEXT.md#base-folder). It also ends at a test module of the run.
4. A holder puts the base folder of the module first on `sys.path`. It then imports the libraries of the list, in the order of the module. Modules of one base folder whose lists start alike share the holder of that start.
5. The holder forks the zygote, and the zygote loads the module. When the list is empty, purba forks the zygote, as on `main`.

- **A module that runs alone gets a holder too.**
- **A holder ends after the last module that needs it.** purba reads the imports of each module before the first module loads. That is [no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome), because it changes no order and no test.
- **A holder refuses a library whose import it cannot share.** The table below names each reason. The zygote then loads that library, and each one after it.
- **A holder that refuses a library ends, and runs the exit functions of that library.** A new holder then loads each library above it that no other holder holds.
- **When a holder dies, the next module that needs it gets a new one.** When the operating system refuses the fork of a holder, the zygote loads the libraries that this holder was to load. No later module of that base folder then shares them.
- **A holder stops as a zygote does.** [An interrupt](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) stops it. purba forks [the guard](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) before the first holder. The guard ends a holder that loads a library when purba dies. One that waits ends by itself once purba closes its socket, or once purba ended. It tells the run of an interrupt that it alone got.
- **purba ends each child of a library that a holder refuses.**
- **A debugger can leave each module without a holder.** One that replaces `os.fork` follows only a process that purba itself forks, so purba then forks each zygote. Under a `pdb` that started before purba and still watches, purba keeps its own streams, so a holder cannot see that a library prints.
- **purba prints no line for a refused library.** No outcome changes, and the tester cannot change the library.
- **A `SyntaxWarning` is no reason to refuse, and purba shows it with the load of the module.** Python keeps the bytecode, so no later load shows it. Where Python writes no bytecode, the load of the module shows the warning of a refused library itself.
- **No option turns the holder off.**
- **An `atexit` function that the standard library registers is no reason to refuse.** Each zygote runs it. `logging.shutdown` is one. A finalizer that the standard library makes is a reason, as that of a `TemporaryDirectory`.
- **An import hook is no reason to refuse.** `six` adds one, and boto3 imports its own copy of `six`.
- **The file that libffi keeps open is no reason to refuse.** On Linux, purba makes a callback of `ctypes` before it forks the first holder, so libffi opens the file before that fork. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds how.
- **purba puts the warning filters back after each import.** [purba removes the warning filters that a library adds](purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md#decision-outcome) holds the rule.
- **purba seeds `random` in the holder before each library loads, from the seed of the run and the library.** It does so before the holder lists its descriptors, because on Linux a CPython without `os.getrandom` keeps `/dev/urandom` open after `import random`. So the holder shares a library that imports `random`. [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#context-and-problem-statement) holds the probe. The zygote gets the seed of the run and its module before its load, as [the record of the seed](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) says. [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) holds which other generators the seed reaches.

| a holder refuses a library whose import | such as |
|---|---|
| fails, or ends the process | an exception, `os._exit` |
| runs past the [time limit](a-case-may-run-for-60-s-by-default.md#decision-outcome) | a loop that never ends |
| speaks | a warning, a write to stdout or stderr |
| registers what would run in the holder, or at the end of each zygote | an `atexit` function, a finalizer that runs at exit, a fork hook for the process that forks |
| leaves what a fork does not carry | a Python thread, a file descriptor, a shared mapping, a process |
| changes the process for the module | a signal handler, a hook of `sys` or of `threading`, a stream, a trace, the environment, `sys.path`, the current folder |
| loads a test module of the run | a package whose `__init__.py` imports one |

**Downside:**

- **A library that keeps its pid, reads its importer or counts `sys.modules` stores what it saw in the holder.** purba does not detect it.
- **A library that writes a file as it loads writes it once for each holder of that library, and not once for each module.** A judgement: when a test deletes that file, a later module does not find it.
- **A refused library loads once more, in a holder.** So does each library above it that the same holder loaded. What their imports do outside the process happens once more too.
- **A library that hangs waits for the time limit twice.** The holder waits once, and then the zygote waits again. That is a judgement.
- **A library that starts a process, then ends the process that loads it, leaves one process more than without a holder** (on CPython 3.14.4, [`probe-3.14.txt` L15-L18 at `b9f6f2f2`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/probe-3.14.txt#L15-L18)).
- **`os.getppid()` at the top of a module can give the pid of a holder, and not that of purba.**
- **Two folders of tests with no `__init__.py` share nothing with each other.**
- **The process that holds a `Shared` stock loads its libraries itself.**
- **A holder refuses matplotlib, requests and Pillow,** because each one registers an exit function, or imports a library that does.
- **A holder does not share an import below another statement.** An `if TYPE_CHECKING:` or a `try:` above it ends the list.
- **A `random.seed(0)` that a library calls as it loads does not reach the top of the module.** Each case gets its own seed, with a holder and without one.
- **A thread that a library starts below Python stays in the holder.** The top of the module lacks it, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says of each test.
- **A run with holders needs about twice the memory of a run without them.** The peak of the built code was 92 MB in place of 41 MB for networkx. For pydantic, it was 110 MB in place of 52 MB ([`memory.txt` L18-L23 at `b9f6f2f2`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/memory.txt#L18-L23)). No run measured it on macOS, or with several cases at a time.
- **A run of one module that imports a library takes 6 to 29 ms more than without a holder.** Pillow takes the 29 ms, because a holder refuses it, so it loads twice ([`one-module.txt` L1-L8 at `b9f6f2f2`](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/one-module.txt#L1-L8)).
- **A project can gain nothing.** With the built code, rich's 63 modules took 3.9 s each way. Those of networkx took 17.4 s in place of 45.2 s ([`suites-small.txt` L14-L15](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/suites-small.txt#L14-L15) and [`suites-networkx.txt` L2-L3](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/suites-networkx.txt#L2-L3) at `b9f6f2f2`).
- **No run covers a whole real suite.**

## Confirmation

`mise run test:wheel` runs `tests/holder.bats`, where each library that a test counts adds its name to a log as it loads.
It checks which modules share a load, and each reason to refuse a library but the time limit.
It also checks what a module finds of a shared library, and when a holder ends.

Five other files check a holder too:

- `tests/interrupt.bats` checks a first and a second interrupt, as a holder loads a library and as it waits.
- `tests/guard.bats` checks that each holder ends when purba dies by SIGKILL.
- `tests/fork.bats` checks a refused fork of a holder, and a holder's refused fork of a zygote.
- `tests/timeout.bats` checks the time limit of an import.
- `tests/debugger.bats` checks a `breakpoint()` in a library, a debugger that replaces `os.fork`, and a `pdb` that started before purba.

`mise run test:rust` runs `crates/parsing/tests/top.rs`, which checks the imports that purba reads at the top of a module.
It also runs the tests of `crates/execution/src/process/holder.rs`, which check the holders that purba makes for each module in turn.

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) decided this record.
[purba makes no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome) holds its other answer.

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds what the zygote does after its module loads.
[A worker loads each module once, and command hands each module once](a-worker-loads-each-module-once.md#decision-outcome) holds how often a module loads.

## Evidence

- **[shared-load-prototype](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/shared-load-prototype/).** The agent's findings on [Does sharing the load of a library between modules keep each outcome, and how much time does it save?](https://github.com/kalonji-tools/purba/issues/1903) and the agent's three later comments, as they read on 2026-12-28, and files of `proto/1903-shared-loads` at `d4852eb0` and `b71073e7`. The first of the three replaces the seconds of the findings, which are up to 2.3 times too high. `pandas.txt` shows that L33 of `README.md` is wrong. The files call `main`'s way `off` or `today`, and a run with holders `always`, `early` or `a holder`. In the `probe-*.txt` files `lead` is such a run, but elsewhere it means a holder only where two modules import the library.
- **[holder-decision](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/holder-decision/).** The agent's spec on [Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `1652588e`. The person agreed to its two drafts.
- **[build-prototype](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/build-prototype/).** Three files of runs of the prototype for [A holder loads the libraries at the top of a module, for each module that starts with them](https://github.com/kalonji-tools/purba/issues/1975), at `2e7816fe`, as `proto/1975-holder` holds them at `a278bb00`. `main` in them is `65d1b6c1`. `folder` is the rule that this record holds. `record` ends the list at a name that the base folder holds, and `mark` adds that folder to `sys.path` at the first such name. `folder+EXITS` and `folder+FREEZE` are two refused options.
- **[built-holder](../evidence/a-holder-loads-the-libraries-at-the-top-of-a-module/built-holder/).** Runs of the code of the build at `61e469c6`, beside `main` at `ff5cb56e`, as `proto/1975-holder` holds them at `b9f6f2f2`. The names of the ways are those of the item above. `proto` in `one-module.txt` is the code of the build. That code prints no count of its holders, so `holders 0` says nothing.
