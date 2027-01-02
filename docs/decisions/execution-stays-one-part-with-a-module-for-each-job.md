# Execution stays one part, with a module for each job

## Context and Problem Statement

[Execution runs the modules of a run through one call, from what command builds for each test](execution-runs-the-modules-of-a-run.md#decision-outcome) gives execution each [test](../../CONTEXT.md#test)'s process, its outcome and its time limit.
More records give execution cases side by side, async tests, a seed, a [guard](../../CONTEXT.md#guard) and a [holder](../../CONTEXT.md#holder).
No title on `main` says which code of execution holds each job, or whether execution stays one [part](../../CONTEXT.md#part).

| fact | source |
|---|---|
| of the 26 commits on the source of execution from `d4921d8d` to `dc065418`, 5 changed a file that decides an outcome, and each of them changed another job of execution too; none of the 13 `fix` commits among the 26 changed such a file | [`issuecomment-8181019507.md` L335-L360](../evidence/execution-stays-one-part-with-a-module-for-each-job/shape-decision/issuecomment-8181019507.md) |
| `forked.rs` held the code of each forked process, and 8 of the 10 `fix` commits from its start to `c565c0bb` changed it | [`issuecomment-8163126728.md` L3](../evidence/execution-stays-one-part-with-a-module-for-each-job/jobs-review/issuecomment-8163126728.md) |
| execution held 9,470 of the 28,072 lines of the crates' source at `c565c0bb` | [`issuecomment-8163126728.md` L44](../evidence/execution-stays-one-part-with-a-module-for-each-job/jobs-review/issuecomment-8163126728.md) |
| reporting says which outcomes are failures, and turns the counts of `purba-errors` into the exit code | [`reporting/src/lib.rs` L246, L416 at `dc065418`](https://github.com/kalonji-tools/purba/blob/dc065418/crates/reporting/src/lib.rs?plain=1#L246), [`errors/src/lib.rs` L288-L301 at `dc065418`](https://github.com/kalonji-tools/purba/blob/dc065418/crates/errors/src/lib.rs?plain=1#L288-L301) |
| three prototypes each kept the pids of a run in a place of their own | [`death.rs` L43-L47 at 9a95e4ba](../evidence/execution-stays-one-part-with-a-module-for-each-job/process-prototypes/death.rs), [`limit.rs` L36-L49 at `b623e9de`](../evidence/execution-stays-one-part-with-a-module-for-each-job/process-prototypes/limit.rs), [`shared.rs` L182-L189 at `ccef3219`](../evidence/execution-stays-one-part-with-a-module-for-each-job/process-prototypes/shared.rs) |
| in the prototype of an async test, the code of fixtures awaited the test | [`proto_1781.py` L57-L59 at `991b5224`](../evidence/execution-stays-one-part-with-a-module-for-each-job/async-prototype/proto_1781.py) |
| of 62 tests of execution at `210b709f`, 5 need a point that `hand` does not give | [`issuecomment-8005099668.md` L41, L48-L52](../evidence/execution-stays-one-part-with-a-module-for-each-job/fold-decision/issuecomment-8005099668.md) |

Three raters scored three of the choices blind, on small Rust programs and trees of files that model them.
Each score runs from 1 to 5, with 5 as best. A round compares only with itself.
The table holds the first criterion of each round, and one more criterion for the tests. Each cell gives the mean, and then the score of each rater. [`means.txt` at `4a03d08c`](../evidence/execution-stays-one-part-with-a-module-for-each-job/layout-rating/means.txt) holds the other criteria.

| what the raters judged | layout | score |
|---|---|---|
| how surely a mistake in a check of the watch shows by itself | the watch orders its own calls | 4.00 (4 4 4) |
| | a list holds each check, and says which steps it covers | 3.67 (3 4 4) |
| | the worker orders the calls, as at `dc065418` | 2.00 (2 2 2) |
| how surely a reader knows which file a request changes | a module takes the name of its job | 4.00 (4 4 4) |
| | a module takes the name of its process | 3.00 (3 3 3) |
| | the files of `dc065418` | 2.67 (2 3 3) |
| how surely a test shows the behaviour that its name says | a test calls the whole run | 4.33 (4 5 4) |
| | a test takes each step itself, as at `dc065418` | 2.67 (3 2 3) |
| how easily a test reaches a moment in the middle of a run | a test calls the whole run | 2.67 (3 3 2) |
| | a test takes each step itself, as at `dc065418` | 5.00 (5 5 5) |

## Considered Options

- **The decision of an outcome becomes a part of its own.** Each of the 5 commits that changed a file that decides an outcome changed another job of execution too.
- **Execution keeps the files of `dc065418`.** `forked.rs` then keeps the code of each forked process. Most `fix` commits in the table changed that file.
- **A module takes the name of a process of the run.** What each process needs, such as the fork and the wait, then has no plain home.
- **Each job owns its processes, as in the prototypes.** Three prototypes each kept the pids of a run in a place of their own.
- **The worker orders each call of the watch, as at `dc065418`.** A step that forgets a check then compiles. In the rating, no test failed on such a step.
- **A list holds each check of the watch, and each check says which steps it covers.** One list has one order, so an order that differs for one step does not fit it.
- **Fixtures holds the task of an async case, as in the prototype.** Fixtures then calls the test.
- **Execution hides the text of a pass, so it owns `passed-output`.** Execution and reporting then both say which outcomes count against the run, so a new kind of outcome changes both parts.
- **The steps of a zygote stay public, as at `dc065418`.** A test that steps the zygote takes the place of the run, so it misses what the run itself does wrong.

## Decision Outcome

**Reach:** `crates/**` `/.cargo/clippy.toml`

**Area:** execution, configuration, reporting

**Execution stays one part, with a module for each job.**
Each job sits in one module, so a change to a job starts there.

| module | what it holds on `main` | what is decided, and not built |
|---|---|---|
| `run` | the loop over the modules and their tests, the walk of the tree, the text of each case and of each load, when a `Shared` stock starts and stops, the cases side by side, the order of their lines, and the turn of the debugger | the line that names a file that changed while cases ran side by side |
| `process` | each fork, pid, signal and wait, the guard with its clock, the streams of a test, a file for the text of each case that runs beside another, and the line at each stop of a debugger | the holder |
| `worker` | the seeds, the load, the inputs, the temporary directory, the call, the fingerprints around a reading, the undo, the reader, the replay, the task of an async case, and the calls of a `Shared` stock | |
| `watch` | the paths, the threads, the children, the file descriptors, the mappings, the warnings, their filters, the exceptions that CPython ignores, the hooks and the tasks that an async case leaves | |
| `outcome` | the next reading, the extra runs of `not-repeatable`, the order that decides, the suppressions, the known failure, `timed out` | |
| `frame` | each message between two processes | |

- **One module owns each process of a run.** `process` holds the only list of pids. It forks, signals and ends each holder, the zygote and each test's process. It does the same for each process that reads an expectation alone, and for each process that holds a `Shared` stock. It forks the guard, and holds the code that the guard runs.
- **The watch orders its own calls.** The [worker](../../CONTEXT.md#worker) makes one call around each step of a case. So a new check that needs only these steps changes no line of the worker.
- **The worker holds the task of an async case.** Fixtures gives it each input and each undo as a step. So a sync case and an async case take one path, and fixtures never calls the test.
- **The tests of execution call `hand`.** `Purba::zygote` and `Zygote::run` are private. `attach` stays public, for a test that runs Python in purba's own process with no run.
- **The part that uses the value of a dial owns the dial.** So `cases-at-once`, `timeout` and `random-seed` belong to execution, `pythonpath` belongs to assertion, and `passed-output` belongs to reporting.
- **Execution hands on what each case and each load wrote, and reporting says whether it prints.** For each text, execution also says whether CPython itself wrote in it. So no other part says which outcomes count against the run.

A job that needs what another part owns belongs to that part:

| part | the job |
|---|---|
| parsing | reads the imports at the top of a module, for the holder |
| assertion | puts the folders on `sys.path`, refuses a file that hides a module, and says where a missing module is |
| fixtures | says which cases take a stock, and runs `start`, `stop` and `fingerprint` |
| command | says whether purba starts again, and with which seed |
| reporting | prints each new line, words the line at each stop of a debugger, and says which text of a case or of a load prints |

These records hold the rest of the shape:

- [purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome)
- [A line beside an outcome travels whole](a-line-beside-an-outcome-travels-whole.md#decision-outcome)
- [The outcome asks for the next reading](the-outcome-asks-for-the-next-reading.md#decision-outcome)

**Downside:**

- **Execution stays the largest part.** It held about a third of the crates' source.
- **The commits that support this decision are older than the new shape, so they can stop supporting it.** [A line beside an outcome travels whole](a-line-beside-an-outcome-travels-whole.md#decision-outcome) lets a new line change fewer files. [Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) asks again, once two builds land, whether the decision of an outcome leaves execution.
- **Execution hands on the text of each pass, also when the run never prints it.** It hands on the file, and reads none of the text. [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) holds what a run then costs.
- **A gate keeps only the forks, the signals to another process and the waits in their module.** The reviewer keeps each other job in its module.
- **A test of the whole run reaches a moment in the middle of a run less easily than a test that takes each step.**
- **The raters are weak evidence.** They are three agents of one model. Each one recognised purba, and had notes about it in its context. Small programs stood in for execution.

## Confirmation

`mise run lint:rust` runs clippy over each target. It refuses a fork, a signal to another process or a wait outside the module `process`, by the functions of `libc` that `.cargo/clippy.toml` lists.
It misses a function that the list omits, and a call under its own `#[expect]`. The reviewer looks for both.

The code of each check is private to `watch`. So the compiler refuses each call of a check from another module, except through a function that `watch` makes public.
It accepts a step that the worker runs with no call of the watch. The reviewer looks for one.

No command checks the place of another job yet.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds the rest.
The compiler refuses a call of `Purba::zygote` or `Zygote::run` outside the crate.

[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided this record.
[Where does each job of execution on `main` reach into another, and what has that cost?](https://github.com/kalonji-tools/purba/issues/1827) measured `main`.

## Evidence

- **[shape-decision](../evidence/execution-stays-one-part-with-a-module-for-each-job/shape-decision/).** The agent's spec on [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785), as it read on 2026-12-29. A script in it lists the commits, with the jobs that each one changed.
- **[layout-rating](../evidence/execution-stays-one-part-with-a-module-for-each-job/layout-rating/).** What three raters wrote on 2026-12-29, after they changed a copy of each layout. Each rater was a fresh agent. `key.tsv` joins the letters of each rater to the layouts. The programs, the prompt and a rebuild of each changed copy are in `proto/1785/layouts` of the branch `proto/1785-shape`, at `4a03d08c`.
- **[jobs-review](../evidence/execution-stays-one-part-with-a-module-for-each-job/jobs-review/).** The agent's answer on [Where does each job of execution on `main` reach into another, and what has that cost?](https://github.com/kalonji-tools/purba/issues/1827), as it read on 2026-12-29. It reads the source at `c565c0bb`, the commits and the diffs of the prototypes. Nothing ran for it.
- **[process-prototypes](../evidence/execution-stays-one-part-with-a-module-for-each-job/process-prototypes/).** Files of three branches: `death.rs` of `proto/1874-purba-dies`, `limit.rs` of `proto/1897-time-limit` and `shared.rs` of `proto/1925-shared-stock`. Each one forks or ends processes of a run.
- **[async-prototype](../evidence/execution-stays-one-part-with-a-module-for-each-job/async-prototype/).** The Python file that ran the task of an async case, on the branch `proto/1781-async-test`. It sat in the crate of fixtures.
- **[fold-decision](../evidence/execution-stays-one-part-with-a-module-for-each-job/fold-decision/).** The agent's spec on [What does dispatch own, now that execution holds the worker protocol and no timeout exists?](https://github.com/kalonji-tools/purba/issues/1686), as it read on 2026-12-29. It reads which tests of execution need a step that one call for a run hides.
