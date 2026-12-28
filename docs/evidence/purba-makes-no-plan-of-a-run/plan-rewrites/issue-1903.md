## Question

When purba loads a library once for the modules of a run that import it, does each test keep its outcome, and how much time does a run save?

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) asks this. In its first round, on 2026-12-28, the person agreed to two answers:

- **purba gets no general planner, and no form that shows a plan.** Of the four rewrites that a plan could make, records or an open issue already hold three.
- **The fourth rewrite, one load of a library for many modules, gets this prototype.** Then the grilling decides (the map's Notes, "Settled since charting").

| the rewrite | who holds it |
|---|---|
| run many tests in one process | [each test runs in a process of its own, L35](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L35) |
| run the tests in another order | [purba starts the next test when a case ends, and prints the lines in the order of the tests, L35](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L35) |
| build an input once for many tests | [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) |
| load a library once for many modules | this prototype |

## What is known

- **Each module loads its libraries again.** purba's process loads no module, and forks a zygote for each one ([L23](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-loaded-module-joins-sys-modules-under-its-files-name.md?plain=1#L23)).
- **More cases at once do not shorten the loads**, because [the modules of a run go in turn, L34](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L34). This is a judgement.
- **On a release wheel of `c1792f58`, `import networkx` costs about 120 ms for each module.** On CPython 3.12.15, ten modules of one test took 337 ms without that import, and 1,537 ms with it. Each is the median of 3 runs.
- **In six real suites, most of the time of the loads goes to libraries that several modules import.** A script forked one process for each test module, and timed the import of the module. It imitates purba's fork, and it does not run purba. In the last column, one process first imports each library that the top level of two or more test modules names.

| suite | test modules loaded | each module loads its libraries | the libraries load once |
|---|---:|---:|---:|
| networkx 3.7 | 263 | 30.2 s | 5.8 s |
| pydantic 2.14.4 | 112 | 9.7 s | 1.6 s |
| rich 15.0.0 | 63 | 2.4 s | 0.6 s |
| click 8.5.1 | 43 | 1.2 s | 0.3 s |
| attrs 26.1.0 | 25 | 1.2 s | 0.3 s |
| jinja2 3.1.6 | 22 | 1.2 s | 0.3 s |

- **A run of one module saves nothing**, because no other module shares its libraries.
- **One load for all can change an outcome.** `test_a.py` imports `xml.etree`. `test_b.py` imports `xml` and uses `xml.etree`. Alone, `test_b.py` fails. After a load that both share, it passes. [No outcome depends on the cases that ran beside the test, L18](https://github.com/kalonji-tools/purba/blob/1652588e/LANDSCAPE.md?plain=1#L18), and [nothing affects a test unless the test names it, L19](https://github.com/kalonji-tools/purba/blob/1652588e/LANDSCAPE.md?plain=1#L19).

The prototype's branch will hold the scripts and their output.

## The candidates

| the candidate | what a module's zygote holds before the module loads |
|---|---|
| each module loads its own, as on `main` | nothing. It is the control |
| share what the module's text names | only libraries that the top level of this module imports |
| share the first imports | only libraries that this module imports above each other statement |
| share all | each library that two modules import. It is here to show what breaks |

## What the prototype answers

1. Whether each scenario prints under each candidate what the control prints, at N=1 and at N=4:
   - ① a module that uses a submodule which only another module imports;
   - ② a module that sets an environment variable, or changes `sys.path`, above the import of a library that reads it;
   - ③ two modules that import the same two libraries in opposite orders;
   - ④ a library that leaves a thread, a file descriptor, a shared mapping, a process or an `atexit` function as it loads;
   - ⑤ a library that adds a warning filter, sets a signal handler or seeds `random` as it loads;
   - ⑥ a library that raises as it loads, and a module that catches it;
   - ⑦ a library that hangs as it loads, and an interrupt during a shared load;
   - ⑧ a file beside one module that has the name of a library which another module imports.
2. How much of the time each candidate saves, on modules that hold the import lines of the six suites and one trivial test each.
3. What a candidate costs when nothing is shared: a run of one module, and 960 trivial tests.
4. Which scenarios hold on a macOS runner of GitHub.

The timebox is one hour. It builds on [`proto/1808-prompt-turns` at `c922894c`](https://github.com/kalonji-tools/purba/tree/c922894c/proto/1808), which runs cases side by side.

## Left to other issues

- The standard modules that purba's own code imports in a case: [The zygote holds the standard modules that purba's code imports in a case, so that no test's process imports them after its fork](https://github.com/kalonji-tools/purba/issues/1799).
- The shape, the design and the architecture of execution: [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) No build lands on today's execution.

Assisted-by: Claude:claude-opus-5-6
