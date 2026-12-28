## Spec

**purba makes no plan of a run. A holder loads the libraries at the top of a module, and forks the zygote of the module.** On 2026-12-28 the person agreed to each answer behind these two sentences in three rounds, after [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8145687204) and [their correction](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8146095310), and then to the two drafts below. `main` is at `1652588e`. No line of `crates/` changes, because no build lands on today's execution.

The issue asks whether purba plans a run. The answer no leaves its four "Decide" questions with nothing to decide. Of the four rewrites that it names, the load of a library had no answer yet. That is a question of its own, so it gets a record of its own ([a new question gets a new record](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-new-question-gets-a-new-record.md#decision-outcome)).

### 1. New record: purba makes no plan of a run

```markdown
# purba makes no plan of a run

## Context and Problem Statement

[Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome) gives execution the plan of a run.
No title on `main` answers whether purba makes one.
Polars plans a query before it runs it, and rewrites the plan into a cheaper one.

| fact | source |
|---|---|
| Polars runs its optimizations on a plan, and `explain` shows that plan | [lazy API](https://docs.pola.rs/user-guide/concepts/lazy-api/), [optimizations](https://docs.pola.rs/user-guide/lazy/optimizations/) |
| the issue names four rewrites that a plan of a run could make | the body of the issue |

## Considered Options

- **A plan that purba rewrites into a cheaper run, as Polars does.** Each of its four rewrites has an answer of its own, and none of the answers needs a plan.
- **A form that shows the plan, as `explain` does.** With no plan, it has nothing to show.

## Decision Outcome

**Reach:** `crates/**` `/.config/needs.toml`

**Area:** execution

**purba makes no plan of a run.**
It won because each rewrite that a plan could make has an answer without one.

| the rewrite | its answer |
|---|---|
| run many tests in one process | [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) |
| run the tests in another order | [purba starts the next test when a case ends, and prints the lines in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome) |
| build an input once for many tests | [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) |
| load a library once for many modules | [a holder loads the libraries at the top of a module, and forks the zygote of the module](a-holder-loads-the-libraries-at-the-top-of-a-module-and-forks-the-zygote-of-the-module.md#decision-outcome) |

**Downside:**

- **A later rewrite finds no plan to change.** Each one needs its own way into execution.

## Confirmation

No command checks it. A reviewer reads a change of execution for a plan.

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) decided this record.
```

### 2. New record: a holder loads the libraries at the top of a module

```markdown
# A holder loads the libraries at the top of a module, and forks the zygote of the module

## Context and Problem Statement

The zygote of each module loads the libraries of its module again.
In six real suites, several modules import the same libraries.
No title on `main` answers whether modules share the load of a library.

Each fact below comes from the prototype at `d4852eb0`, on Linux and CPython 3.12.15 where the row names no other.

| fact | source |
|---|---|
| purba forks a zygote for each module, and the zygote loads the module | [a worker loads each module once](a-worker-loads-each-module-once.md#decision-outcome) |
| modules with the import lines of a real suite and one trivial test each, on `main`'s way and with a holder: networkx 21.6 s and 4.0 s, pydantic 5.1 s and 3.0 s, rich 2.4 s and 2.2 s, click 1.6 s and 1.0 s, jinja2 1.8 s and 0.8 s, attrs 1.0 s and 0.5 s | `suites-large.txt`, `suites-small.txt` |
| 25 of 29 scenarios print the same with a holder as without one, with one case at a time and with four | `probe-always.txt` L1-L59 |
| the other four are a library that keeps its pid, reads which module imports it, counts `sys.modules`, or writes a file as it loads | `probe-always.txt` L38-L47 |
| with a holder only where a second module imports the library, the first three of those four read otherwise alone than beside another module; with a holder for each module, they read the same | `alone.txt` L1-L9 |
| one module that imports networkx takes a median of 98 ms without a holder, and 101 ms with one | `one-module.txt` |
| a holder shares 19 of 27 popular import names; the other eight change the warning filters as they load | `libraries.txt` L1-L29 |
| with the filters put back, a holder shares seven of those eight | `libraries.txt` L30-L39 |
| two modules whose library imports `random` draw the same value at their top in 20 of 20 runs behind one holder, and in 0 of 20 on `main`'s way | `draws.txt` L1-L2 |
| on macOS, on Intel and on ARM, the scenarios print as on Linux, but a process that a refused library started stays alive | `macos-intel.txt`, `macos-arm.txt` L16-L17 |

## Considered Options

- **Each zygote loads the libraries of its module, as on `main`.** Ten modules that import networkx load it ten times.
- **Share each library that the top level of a module imports.** A module that sets an environment variable above an import then sets it too late.
- **Share the imports above each other statement, the standard library too.** An `import os` at the top of one module then keeps it from a shared library. It saves 7% on pydantic.
- **A holder only where a second module imports the library.** A test can then read something else alone than beside another module, and [the first quality](../../LANDSCAPE.md#the-quality-priorities) refuses that.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A [holder](../../CONTEXT.md#holder) loads the libraries at the top of a module, and forks the zygote of the module.**
It won because a library loads once for the modules that import it at their top.
A test also reads the same alone as beside other modules.
No build lands on today's execution.

1. purba reads the imports at the top of the module, down to the first other statement. A docstring and an import from `__future__` end nothing. A relative import ends the list.
2. purba leaves each import of the standard library out of the list.
3. The list ends at the first library that a holder refused. It also ends at a library that shares its name with a file or a folder in the [base folder](../../CONTEXT.md#base-folder).
4. A holder imports the libraries of the list, in the order of the module. Modules whose lists start alike share the holder of that start.
5. The holder forks the zygote, and the zygote loads the module. When the list is empty, purba forks the zygote, as on `main`.

- **A module that runs alone gets a holder too.**
- **A holder refuses a library whose import it cannot share.** The table below names each reason. The zygote then loads that library, and each one after it, as on `main`.
- **purba prints no line for a refused library.** No outcome changes, and the tester cannot change the library.
- **No option turns the holder off.**
- **An import hook is no reason to refuse.** `six` adds one, and pandas and boto3 import `six`.
- **purba puts the warning filters back after each import.** [purba removes the warning filters that a library adds](purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md#decision-outcome) holds the rule.
- **purba seeds `random` in the holder before each library, from the seed of the run and the library.** The zygote gets the seed of the run and its module before its load, as [the record of the seed](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) says.

| a holder refuses a library whose import | such as |
|---|---|
| fails, or ends the process | an exception, `os._exit` |
| speaks | a warning, a write to stdout or stderr |
| leaves what a fork does not carry | a Python thread, a file descriptor, a shared mapping, a process |
| changes the process for the module | a signal handler, a hook of `sys` or of `threading`, a stream, a trace, the environment, `sys.path`, the current folder |

**Downside:**

- **A library that keeps its pid, reads its importer or counts `sys.modules` stores what it saw in the holder.** purba does not detect it.
- **A library that writes a file as it loads writes it once for the run, and not once for each module.**
- **A refused library loads once more, in the holder.** What its import does outside the process happens once more too.
- **An import below another statement is not shared.** An `if TYPE_CHECKING:` or a `try:` above it ends the list.
- **A `random.seed(0)` that a library calls as it loads does not reach the top of the module.** Each case gets its own seed in both ways.
- **A judgement: a library in a holder does not see a file in the base folder that hides a module which the library imports.** No run showed it.
- **A holder stays alive until the end of the run.** pydantic's 113 modules made 80 holders. Their memory is unmeasured.
- **No run took a whole real suite, a time limit, free-threaded CPython, the seeds above, or a holder for a lone module on macOS.**

## Confirmation

No command checks it yet.
[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.
[Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835) decides which generators the seed reaches.
[Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832) decides whether a holder shares a library that imports `random` on such a Python.

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) decided this record.
[purba makes no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome) holds its other answer.
```

The bare file names in its Context are the output of [the prototype at `d4852eb0`](https://github.com/kalonji-tools/purba/tree/d4852eb00aa2bdce87b14b9f8e8d5645b9b75b67/proto/1903/raw). The pull request copies each one to `docs/evidence/` and links the copy, and writes the Evidence section of both records.

| option that lost | where it comes from |
|---|---|
| each zygote loads its own | `main` |
| share each library that the top level imports | [the candidates of the prototype](https://github.com/kalonji-tools/purba/issues/1903) |
| share the imports above each other statement, the standard library too | the same |
| a holder only where a second module imports the library | [the correction](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8146095310) |

### 3. What else changes

| file | today | after |
|---|---|---|
| `CONTEXT.md`, a new entry **Holder** | – | A process that imports the libraries at the top of a module, and forks the zygote of that module. It runs no test. |
| `CONTEXT.md`, **Zygote** | The process that purba forks for one module of a run. | The process that a holder, or purba itself, forks for one module of a run. |
| [`execution-runs-the-modules-of-a-run.md` L42](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L42) | The timeout of a test, the cases that run at once and the plan of a run belong to execution too. | The timeout of a test and the cases that run at once belong to execution too. One line links the record of the plan. |
| [`each-test-runs-in-a-process-of-its-own.md` L120](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L120) | This issue "may replace it". | The line goes, because this issue closes. |
| [`.config/needs.toml` L15](https://github.com/kalonji-tools/purba/blob/1652588e/.config/needs.toml?plain=1#L15) | `plan-as-graph` | The line goes, because nothing needs a graph of the run. |
| [`.config/shortlists.toml` L358-L370](https://github.com/kalonji-tools/purba/blob/1652588e/.config/shortlists.toml?plain=1#L358-L370) | `plan-as-graph.petgraph`, the one crate on the shortlist of that need | The entry goes with its need. |
| `a-worker-loads-each-module-once.md`, and the record of the seed of `random` | – | One line in each links the record of the holder. |

### 4. What shows that it is done

`mise run lint:records` and the other lints pass. No test changes, because no behaviour does.

Assisted-by: Claude:claude-opus-5-6
