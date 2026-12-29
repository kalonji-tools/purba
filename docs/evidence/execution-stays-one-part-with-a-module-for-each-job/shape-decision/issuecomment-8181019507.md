## Spec

This spec replaces [the spec of the same day](https://github.com/kalonji-tools/purba/issues/1785#issuecomment-8170346180) as a whole.

**Execution stays one part, with a module for each job.** The modules are `run`, `process`, `worker`, `watch`, `outcome` and `frame`. Six builds give `main` that shape, and change nothing that a tester sees. 23 more builds then add what this map decided. Nothing is built, and no line of `crates/` changes in this issue. Each link to a line below is at `b53ce224`, unless it names another commit.

**What the old spec held, and why that was wrong:**

| the old spec | why it was wrong | now |
|---|---|---|
| purba's own process holds the clock | purba stops while it waits for somebody to read its output, and its clock stops too. A test that hung then lived 5.0 s under a limit of 1 s, and 1.0 s with the clock in the guard | the guard holds the clock |
| the guard has one job | it now has two | said as a Downside |
| `cases-at-once`, `timeout`, `random-seed`, `pythonpath` and `passed-output` belong to configuration | [the record of configuration](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L86) gives a dial to the part that declares it | the part that uses the value of a dial owns it |
| the outcome reads a line beside it only to apply a suppression | some of those lines end the replays, so something must say which | the line says so itself |
| 60 tests step the zygote, so each move of that seam moves them | 59 do, through 9 calls of `Purba::zygote`, and one helper in `run.rs` serves 51 of them | the reason is what such a test misses |
| three commits changed all three jobs that a new fact touches | `da0cd17b` did too | four |
| [Four unit tests of purba-execution now and then time out](https://github.com/kalonji-tools/purba/issues/1936) goes with the loop | no run shows that the loop ends it | said as a judgement |
| the eight build issues move to the new map | they are seven | seven |
| the build of the time limit waits for the one loop alone | its clock sits in the guard | it waits for the guard too |

It also answered four questions that no research or prototype had tested. A blind rating of 2026-12-29 now covers them, in section 6.

**What the person agreed to.** The person answered three rounds of questions on 2026-12-29, and then asked for a replay of each answer against the research, the prototypes and the ratings. After it, they wrote "agree, guard holds the clock, and rate the four blind".

**What the person did not see yet.** A probe ran after that answer, and found two costs of the clock in the guard:

1. **A failed test can print as `timed out`.** The clock ran on while a case waited for purba to read its result. One rule cures it, and the record below holds it: the clock of a case stands still while the case hands purba what it found.
2. **A run without its guard has no time limit.** The operating system can refuse the guard, and something can kill it. Nothing cures that here, and no line says that the run has no guard.

### 1. Four new records

No title on `main` answers any of the four. The area of each is execution, and the reach of each is `crates/**`. Each text below is that of the record, with its links left out.

#### Execution stays one part, with a module for each job

> **Execution stays one part, with a module for each job.**
> Each job sits in one module, so a change to a job starts there.
> Six builds reshape execution first, and change nothing that a tester sees.
>
> | module | what it holds on `main` | what is decided, and not built |
> |---|---|---|
> | `run` | the loop over the modules and their tests | cases side by side, the order of their lines, the walk of the tree, the turn of the debugger, the text of each case, when a `Shared` stock starts and stops |
> | `process` | each fork, pid, signal and wait | the guard with its clock, the holder, the streams of a test |
> | `worker` | the load, the inputs, the call, the undo, the reader and the replay | the seeds, the task of an async case, the temporary directory |
> | `watch` | the paths, the threads, the file descriptors, the mappings, the warnings and the hooks | the children, the tasks, the filters of a library |
> | `outcome` | the order that decides, the suppressions, the known failure | the extra runs of `not-repeatable`, `timed out` |
> | `frame` | each message between two processes | |
>
> - **One module owns each process of a run.** `process` holds the only list of pids. It forks, signals and ends each holder, the zygote and each test's process. It does the same for each process that reads an expectation alone, and for each process that holds a `Shared` stock. It forks the guard, and holds the code that the guard runs.
> - **The watch orders its own calls.** The worker makes one call around each step of a case. So a new check of the watch changes no line of the worker.
> - **The worker holds the task of an async case.** Fixtures gives it each input and each undo as a step. So a sync case and an async case take one path, and fixtures never calls the test.
> - **The tests of execution call `hand`.** `Purba::zygote` and `Zygote::run` become private. `attach` stays public, for a test that runs Python before a run.
> - **The part that uses the value of a dial owns the dial.** So `cases-at-once`, `timeout`, `random-seed` and `passed-output` belong to execution, and `pythonpath` belongs to assertion.
>
> Other parts hold the jobs that need what they own:
>
> | part | the job |
> |---|---|
> | parsing | reads the imports at the top of a module, for the holder |
> | assertion | puts the folders on `sys.path`, refuses a file that hides a module, and says where a missing module is |
> | fixtures | says which tests take a stock, and runs `start`, `stop` and `fingerprint` |
> | command | starts purba again for the seed |
> | reporting | prints each new line |
>
> **Downside:**
>
> - **Execution stays the largest part.** It held 9,470 of the 28,072 lines of the crates' source at `c565c0bb`.
> - **No gate keeps a job in its module.** The reviewer does.
> - **Two tests of execution lose the step where they stop, and are written again.** That is a judgement, from a table made at `210b709f`.
> - **A test of the whole run reaches a moment in the middle of a run less easily.** On that criterion, the raters gave it 2.67 (3 3 2), and 5.00 (5 5 5) to a test that takes each step.
> - **The raters are weak evidence.** They are three agents of one model, each one recognised purba, and small programs stood in for execution.

Its Considered Options:

- **The decision of an outcome becomes a part of its own.** Each of the 5 commits that changed a file that decides an outcome changed another job of execution too.
- **Execution keeps the files of `main`.** `forked.rs` holds the code of each forked process, and 8 of the 10 `fix` commits up to `c565c0bb` changed it.
- **A module takes the name of a process of the run.** What each process needs, such as the fork and the wait, then has no plain home.
- **Each job owns its processes, as in the prototypes.** Three of them each kept their own pids.
- **The worker orders each call of the watch, as on `main`.** A step that forgets a check then compiles, and no test of the model failed.
- **A list holds each check of the watch, and each check says which steps it covers.** One list has one order, so an order that differs for one step does not fit it.
- **Fixtures holds the task of an async case, as in the prototype.** Fixtures then calls the test.
- **The steps of a zygote stay public, as on `main`.** A test that steps the zygote plays the part of the run, so it misses what the run itself does wrong.

#### purba waits in one loop, and the guard holds the clock

> **purba waits in one loop, and the guard holds the clock.**
> The loop wakes for whatever comes first: a frame of any case, the end of a process, or an interrupt.
>
> - **The guard asks a case to stop at its limit, and kills it 10 s later.** So a purba that waits for somebody to read its output delays no limit.
> - **The clock of a case stands still while the case hands purba what it found.** So a case that failed never prints as `timed out` because purba reads it late.
> - **A case gets its replays as soon as its own result is in, also while an earlier case runs.** The lines still print in the order of the tests.
> - **The same loop runs one case at a time, or several.**
>
> **Downside:**
>
> - **Without its guard, a run has no time limit.** The operating system can refuse the guard, and something can kill it. No line says that the run has no guard.
> - **The guard has two jobs.** It holds the clock, and it ends the run when purba dies.
> - **No prototype ran the one loop.** That it saves the time of the replays is a judgement.
> - **No run on macOS had the clock of a case stand still.**

Its Considered Options:

- **purba reads the cases in the order of the tests, as in the prototype of cases side by side.** A case that ended then gets its replays only after purba reads each case before it.
- **purba's own process holds the clock.** The clock then stops while purba waits for somebody to read its output, and a test that hangs lives on.
- **The clock of a case runs on while the case hands in its result, as in the prototype of the time limit.** Two failed tests then printed as `timed out`.

#### A line beside an outcome travels whole

> **A line beside an outcome travels whole.**
> The module that finds it gives its check, its words, the rows under it, and the case or the module that it charges.
> One kind of frame carries each such line.
>
> - **A line says whether it ends the replays.** The module that finds the fault knows whether a replay after it can still be trusted.
> - **The outcome reads such a line only to apply a suppression, and to see whether it ends the replays.** So a new line changes the module that finds it, and the list of the checks that a suppression reaches.
> - **The error of a thread and the error of an undo are such lines too.** On `main`, the error of an undo travels as the error of a thread.
> - **serde derives how a frame is written and read.** The build picks the crate that writes the format, from the shortlist of this need.
>
> **Downside:**
>
> - **purba links one more crate.**
> - **The types of assertion and of fixtures that a frame carries derive serde too.** They are `Verdict`, `Try`, `Swallowed` and `Changed`.

Its Considered Options:

- **A field of the case's facts for each line, as on `main`.** A new fact changes three jobs, and 4 of the 26 commits did that. Records decide at least five more lines.
- **Each frame is written and read by hand, as on `main`.** That is 546 lines of code, and 8 of the 26 commits changed them.

#### The outcome asks for the next reading

> **The outcome asks for the next reading.**
> From what purba knows of a case, the module `outcome` names the reading that it needs next, or gives the outcome.
>
> - **The loop makes the reading, and gives the module what came back:** a verdict, a refused fork, the end of a process, or an interrupt.
> - **The rules that end the readings sit in that module.** Such a rule is that no reading follows one that left a stock changed.
> - **The extra runs of `not-repeatable` are such readings too.**
> - **A test of that module starts no process.**
>
> **Downside:**
>
> - **purba keeps two ways to read an expectation alone.** The test's process still forks each reader itself, because only that process holds what the expectation reads.
> - **The gain is a judgement.** The blind rating puts no form ahead on how surely a mistake shows. On how few places a change touches, it gave the loop 3.33 (3 3 4) and the module `outcome` 3.00 (3 3 3).
> - **The module works out from what came back which expectation is next.** In the rating, a mistake there passed each old test.

Its Considered Options:

- **`zygote.rs` picks each replay, and `order.rs` decides at the end, as on `main`.** The rules then sit in two files, and the six extra runs of `not-repeatable` add to both. The blind rating did not separate the two forms on its first criterion.

### 2. `pdb.set_trace()` in a process that reads an expectation alone

It does not stop there, as in a replay. So a `pdb.set_trace()` in a helper that a later expectation calls prompts once.

| record | today | with this decision |
|---|---|---|
| [a debugger stops only in the tester's code, L72](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md?plain=1#L72) | `pdb.set_trace()` still stops in a replay and in a process that reads an expectation alone | the streams record settles both, and nothing builds it yet |
| [a test's stdout and stderr are never a terminal, L41](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md?plain=1#L41) | a replay does not stop there | nor does a process that reads an expectation alone |

### 3. Other lines of records that change

[Execution runs the modules of a run, L47](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L47) says that `attach`, `Purba::zygote` and `Zygote::run` stay public. It then says what the first record above says, and so do its Downside and its Confirmation. Until the build of the loop lands, it also says what `main` does.

37 records say that this issue decides which part holds them. Each names its home instead:

| home | records |
|---|---|
| `run` | [cases side by side](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L45), [one case at a time by default](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L102), [the next test and the order of the lines](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L59), [a case with a stock runs alone](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L63), [a load that leaves a process](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md?plain=1#L49), [a load of each test](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/cases-run-one-at-a-time-if-each-test-loads-the-module.md?plain=1#L57), [a refused write](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-interrupts-each-case-that-still-runs-at-a-refused-write.md?plain=1#L43), [a changed file side by side](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/side-by-side-purba-charges-no-case-with-a-changed-file.md?plain=1#L77), [the turn of the debugger](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md?plain=1#L94), [the text of a case](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L91), [a `Shared` stock](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/the-cases-of-a-run-can-share-one-stock.md?plain=1#L112) |
| `process` | [the guard](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md?plain=1#L104), [a time limit](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L45), [60 s](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-case-may-run-for-60-s-by-default.md?plain=1#L76), [the ask and the kill](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md?plain=1#L111), [a first and a second interrupt](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md?plain=1#L85), [the streams of a test](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md?plain=1#L58), [the holder](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md?plain=1#L95) |
| `worker` | [an async test](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-runs-an-async-test-and-designs-it-before-version-1.md?plain=1#L46), [its loop and its task](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md?plain=1#L98), [the seed of `random`](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L72), [each other generator](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-seeds-each-generator-that-a-test-leaves-unseeded.md?plain=1#L84), [the line of the seed](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-run-that-fails-prints-the-seed-that-repeats-it.md?plain=1#L100), [a load that leaves a descriptor](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L99) |
| `watch` | [a process that a load leaves](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L81), [a task that a case leaves](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-cancels-and-names-each-task-that-an-async-case-leaves-and-the-case-keeps-its-outcome.md?plain=1#L102), [the filters of a library](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md?plain=1#L97) |
| `outcome` | [a test that does not repeat](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-test-that-does-not-repeat-is-a-breach-of-its-case.md?plain=1#L124) |
| assertion | [the base folder](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-puts-a-test-modules-base-folder-first-on-sys-path.md?plain=1#L48), [the folders of `pythonpath`](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-puts-the-folders-of-pythonpath-after-the-base-folder.md?plain=1#L43), [a module beside a test](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-test-names-a-module-beside-it-only-by-its-import-line.md?plain=1#L33), [a file that hides a module](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-refuses-a-file-that-hides-another-module.md?plain=1#L51), [where a module is](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-says-where-it-finds-a-module-that-a-test-fails-to-import.md?plain=1#L46), [a folder that does not exist](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error.md?plain=1#L47), [the nearest folder](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md?plain=1#L89) |
| reporting | [the text under a line](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/what-a-case-wrote-prints-under-its-line-below-wrote.md?plain=1#L76), [the count of an interrupted run](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L89) |

`LANDSCAPE.md` keeps its text. [The line of execution links its records, and execution leaves the order of design](https://github.com/kalonji-tools/purba/issues/1792) rewrites the line of execution, and each build rewrites a line that it makes untrue.

### 4. The cut of the builds

29 builds, with one pull request each. One build holds one job, with each record of that job. After the reshape, the builds that keep an outcome honest go first, as [the quality priorities](https://github.com/kalonji-tools/purba/blob/b53ce224/LANDSCAPE.md?plain=1#L18-L22) rank it.

**The reshape.** Each of the six keeps every line that a tester reads.

| build | what moves | waits for |
|---|---|---|
| frames derived | serde derives how a frame is written and read | |
| lines whole | one kind of frame for each line beside an outcome | frames derived |
| one owner of the processes | `process` takes each fork, pid, signal and wait | |
| the outcome asks | the rules of a replay move from `zygote.rs` to `outcome` | |
| one loop | purba waits for any event, and the steps of a zygote go private | one owner, the outcome asks |
| watch and worker | the watch orders its calls, and `forked.rs` splits by job | lines whole |

**The jobs.** A row with a link is an issue that stays.

| build | waits for |
|---|---|
| [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786), and the same for a process that a load leaves | watch and worker |
| [Each case gets a temporary directory of its own, and each fork that reads an expectation alone puts it back](https://github.com/kalonji-tools/purba/issues/1788) | watch and worker |
| [purba walks the tree once between two cases](https://github.com/kalonji-tools/purba/issues/1789) | one loop |
| [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) | the three above |
| [purba takes the fingerprint of each `Samples` and each `Checkpoints` stock before and after each reading](https://github.com/kalonji-tools/purba/issues/1790) | watch and worker |
| the time limit of a test | the guard, one loop |
| the seed of a run, with `random` seeded and a callback of `ctypes` made before the first list of descriptors | watch and worker |
| `not-repeatable` | one loop |
| the filters of a library | watch and worker |
| the base folder and the folders of `pythonpath` | |
| `hides-a-module`, and where a missing module is | the folders |
| the guard | one owner |
| what a test writes and reads | one loop |
| the turn of the debugger, and its line at each stop | what a test writes |
| an interrupt reaches each process, and a second one prints the lines and the count | one owner, what a test writes |
| [The project error of a load that raised names the line at the module's top that ran, and the frame that raised](https://github.com/kalonji-tools/purba/issues/1787) | watch and worker |
| an async test and an async fixture | [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) |
| a task that an async case leaves | an async test |
| a stock that the cases of a run share | the folders, the guard, the time limit |
| cases side by side | what a test writes, the time limit, the interrupt, the debugger |
| the walk of the tree side by side | the walk of the tree, cases side by side |
| [The zygote holds the standard modules that purba's code imports in a case, so that no test's process imports them after its fork](https://github.com/kalonji-tools/purba/issues/1799) | watch and worker |
| the holder | the guard, the time limit, the seed, the filters, the children |

### 5. After the merge

- **[A new map](https://github.com/kalonji-tools/purba/issues/1950) holds the builds.** On 2026-12-29 this map held 61,786 of the 65,536 characters that GitHub takes, and one of its lines had 751 on average. So about five more lines fit, and not 29. The new map is open already, so that each record that waits on a build names an open issue.
- **The seven build issues move to the new map,** with their edges, and this map's Destination says that it ends at the design. [The line of execution links its records, and execution leaves the order of design](https://github.com/kalonji-tools/purba/issues/1792) then waits for this issue alone, and this map closes after it.
- **An open bug of execution goes with a build only where that build removes its cause.** That the loop ends [Four unit tests of purba-execution now and then time out, because another test forks beside them](https://github.com/kalonji-tools/purba/issues/1936) is a judgement. So is it that no build ends [A run in a terminal now and then lives on after its first interrupt](https://github.com/kalonji-tools/purba/issues/1944) or [Two stock classes that one function makes share a key, so a change to one blocks the cases of the other](https://github.com/kalonji-tools/purba/issues/1946).
- **The build of the seed takes the three answers of [2026-12-28](https://github.com/kalonji-tools/purba/issues/1785#issuecomment-8153370828),** and adds the third to its record.
- **The build of the next reading takes the next expectation from the last one that was read, and not from the count of the readings.** Section 6 says why.

### 6. The blind rating

A round compares only with itself.

Three raters changed two copies of each layout of code, and made likely mistakes in more copies. For the names, each rater said which files twelve requests change in each tree. Each rater is a fresh agent of one model. Each score is the mean, with the three raters beside it. The first criterion of a topic stands first.

| what is chosen | layout | first criterion | second | third |
|---|---|---|---|---|
| who orders the calls of the watch | | **a mistake shows by itself** | few places change | soon found |
| | **the watch itself** | 4.00 (4 4 4) | 4.00 (4 4 4) | 5.00 (5 5 5) |
| | a list holds each check | 3.67 (3 4 4) | 3.67 (4 3 4) | 3.00 (3 3 3) |
| | the worker, as on `main` | 2.00 (2 2 2) | 2.33 (2 3 2) | 4.00 (4 4 4) |
| what names a module | | **sure of the file** | few files change | |
| | **its job** | 4.00 (4 4 4) | 4.00 (4 4 4) | |
| | its process | 3.00 (3 3 3) | 3.33 (4 3 3) | |
| | the files of `main` | 2.67 (2 3 3) | 3.33 (3 4 3) | |
| what the tests of execution call | | **a test shows what its name says** | few lines of the tests change | a moment in the middle |
| | **the whole run** | 4.33 (4 5 4) | 5.00 (5 5 5) | 2.67 (3 3 2) |
| | each step, as on `main` | 2.67 (3 2 3) | 3.00 (3 3 3) | 5.00 (5 5 5) |
| who picks the next reading | | **a mistake shows by itself** | few places change | soon found |
| | **the outcome** | 3.00 (3 3 3) | 3.00 (3 3 3) | 4.00 (4 4 4) |
| | the loop, as on `main` | 3.00 (3 3 3) | 3.33 (3 3 4) | 4.00 (4 4 4) |

**What it says of the four answers.** Three of them have the top mean on the first criterion. The fourth, that the outcome picks the next reading, ties. So the rating neither confirms nor contradicts it, and the answer stands on two reasons that are judgements: its rules sit in one file, and a test of them starts no process.

| layout | strong | weak |
|---|---|---|
| the watch orders its calls | one function shows each step and the order, and a forgotten look before the step does not compile | a rule for one step adds a condition, and a look before that comes after the step passes each old test |
| a list holds each check | a new check is one file and one entry | one list has one order, and a check left out of it passes each old test |
| the worker orders the calls | a step reads from top to bottom, and an order for one step is one moved line | a rule for each step is written four times, and nothing tells when one is missing |
| a module takes the name of its job | each act on a process has one file, and the outcome has one home | `process` holds much, so one file for a request can be a large one |
| a module takes the name of its process | the name says which process runs the code | what each process does, such as the fork, has no plain home |
| the files of `main` | a small thing has a file with its name | `zygote.rs` and `forked.rs` are easy to mix up, and the outcome sits in three files |
| a test calls the whole run | it found 5 of 6, 4 of 4 and 8 of 8 faults in the runner, and no line of the old tests changed with the runner | it acts only after an event, so a moment before the first test is out of reach |
| a test takes each step | it reaches each moment, and a failure points at one call | it found 3 of 6, 0 of 4 and 4 of 8 faults, and 14 to 17 lines of the old tests changed with the runner |
| the outcome picks the reading | each rule sits in one function of what came back, and an end carries its outcome | it works out the next expectation from what came back. Counting the readings passed each old test, and was wrong |
| the loop picks the reading | the loop holds the position, and to read all at once is a small change | each rule has two halves in two files |

**Where a layout was written worse than it had to be,** as the raters say:

- The worker's layout names what was alive before a step three times in one scope. In a block for each step, one of its silent mistakes does not compile. A step left out stays silent.
- The tests that step the runner put the failed test last in its module. With it first, one more fault shows.
- The line of `process.rs` in the tree of jobs uses nearly the words of four of the twelve requests. That helps this tree.
- The outcome's layout counts the readings, which makes one of its silent mistakes possible. The loop's layout writes the same three lines for each of three ends.

**Limits.** Each rater recognised purba, and had read one line that says "guard holds the clock", which fits a file of the tree of processes. Two builds at once could mix up their files, so I built each changed copy again, alone, and each one passes. The programs stand in for execution, so a score says nothing of the real code.

[The prompt and the layouts](https://github.com/kalonji-tools/purba/tree/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/layouts), [what each rater wrote, with the letters of each one](https://github.com/kalonji-tools/purba/tree/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/layouts/ratings).

### 7. The facts that the person weighed

| fact | source |
|---|---|
| of the 26 commits on the source of execution from `d4921d8d` to `dc065418`, 5 changed a file that decides an outcome, and each of them changed another job of execution too; it was 17 of 20 for the forks, 9 of 10 for the watch, 8 of 9 for the frames, 4 of 6 for the interrupt and 2 of 2 for the run | the list of the commits, below |
| 4 of those commits changed the fork job, the frames and the outcome: `da0cd17b`, `f8bf0c3b`, `d11b700f` and `d64e92bd` | the same list |
| dispatch ended as a part after 25 of the 28 commits on it changed execution too | [execution runs the modules of a run, L16](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L16) |
| the eight leaks between the jobs, and what each prototype changed | [the review of `main`](https://github.com/kalonji-tools/purba/issues/1827#issuecomment-8163126728) |
| the prototypes kept their pids in three places | [`death.rs` L43-L47](https://github.com/kalonji-tools/purba/blob/9a95e4ba/crates/execution/src/death.rs#L43-L47), [`limit.rs` L36-L49](https://github.com/kalonji-tools/purba/blob/b623e9de/crates/execution/src/limit.rs#L36-L49) and [`shared.rs` L182](https://github.com/kalonji-tools/purba/blob/ccef3219/crates/execution/src/shared.rs#L182) |
| of 62 tests of execution at `210b709f`, 5 need a point that `hand` does not give | [the spec that ended dispatch](https://github.com/kalonji-tools/purba/issues/1686#issuecomment-8005099668) |
| a trivial case took 14.9 ms, and 2.4 ms with the standard modules in the zygote | [the measure of a case](https://github.com/kalonji-tools/purba/issues/1778#issuecomment-8062615409) |
| with 4 cases at once, 40 tests took 621 ms with no replay, and 2,737 ms with one replay for each of 39 tests, because purba reads the cases in order | [`replays.txt` L3, L7](https://github.com/kalonji-tools/purba/blob/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/clock/replays.txt#L3-L7) |
| nobody read purba's output for 4 s, under a limit of 1 s: a hung test lived 1.0 s with the clock in the guard, and 5.0 s with the clock in purba, in 3 of 3 runs | [`stuck.txt` L1-L9](https://github.com/kalonji-tools/purba/blob/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/clock/stuck.txt#L1-L9) |
| the clock in the guard then made two of three failed tests `timed out`; with the clock of such a case still, all three printed as failed | [`stuck.txt` L1-L6](https://github.com/kalonji-tools/purba/blob/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/clock/stuck.txt#L1-L6) |
| once something killed the guard, a hung test still ran 4 s later with the clock in the guard, and lived 1.1 s with the clock in purba | [`stuck.txt` L10-L18](https://github.com/kalonji-tools/purba/blob/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/clock/stuck.txt#L10-L18) |
| the 25 scenarios of the prototype of the time limit print the same lines with each clock, with 1 and with 4 cases at once, apart from times, process ids and the folder of the interpreter | [the outputs](https://github.com/kalonji-tools/purba/tree/4a03d08c209f65ee0d15ab888cef3fa298e12aac/proto/1785/clock/scenarios) |

**Disclosed:**

- **The probe of the clock ran on Linux and CPython 3.14.4 alone.** It is the prototype of [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897) with two switches. No run on macOS had the clock of a case stand still.
- **Nothing ran the one loop.** That it saves the time of the replays is a judgement. So is each edge of section 4, from my reading of the records.
- **Which part owns `passed-output` is my judgement.** The text of a passed case is hidden in the module `run`, so I put its dial there.
- **The answer about serde sits in the record of the line that travels whole,** because the four titles that the person picked have no other place for it.
- **`run`, `process` and the other four are names of modules.** `CONTEXT.md` gets no term.
- **One loop leaves open how the frames of several cases stay apart.** The build of cases side by side picks one pipe for each case, or a case in each frame.
- **An interrupt keeps its signal handler in a file of its own.** `process` takes the pids and the signals to other processes. The handler itself is the concern of interrupt handling.
- **[An older record, L209](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L209) says that execution "builds the rest", with no list.** I found no job in it that no build above holds.
- **The cut has 29 builds.** Round 2 guessed about 20 jobs.

<details><summary>The answers, and what the research and the prototypes say of each</summary>

The person wrote "agree to all six", "agree to all seven and the homes" and "agree" in the three rounds. The last column is the replay.

| round | question | answer | what the findings say |
|---|---|---|---|
| 1 | One part, or several? | one part | the review of `main` confirms it |
| 1 | Who owns the processes? | one module | the review of `main` confirms it: with one pid for each kind of process, [an interrupt stopped one case of four](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512) |
| 1 | How does purba wait? | in one loop, for any event | the time of the replays confirms it |
| 1 | Who holds the clock? | the guard | the probe overturned the first answer, which was purba |
| 1 | Who orders the watch? | the watch itself | the rating confirms it |
| 1 | How does a line beside an outcome travel? | whole | the older blind ratings of lines confirm it: one part finds each line that won |
| 1 | Who picks the next reading? | the outcome | the rating ties |
| 2 | What names a module? | its job | the rating confirms it |
| 2 | Who holds the task of an async case? | the worker | [the prototype of the async case](https://github.com/kalonji-tools/purba/issues/1828) shows that one task holds for the build, the test and the undo; that the worker holds it is a judgement |
| 2 | Who writes the frames? | serde derives them | the shortlist of the need names the crates |
| 2 | What do the tests of execution call? | the call of a run | the rating confirms it |
| 2 | In which order do we build? | the reshape first | nothing tested it |
| 2 | Where do the builds live? | in a map of their own | the size of this map confirms it |
| 2 | Does `pdb.set_trace()` stop in a process that reads an expectation alone? | never | [the prototype of what a test writes](https://github.com/kalonji-tools/purba/issues/1878) did that |
| 3 | How big is one build? | one job | [a record](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/one-pull-request-answers-one-issue.md) decides it |
| 3 | Which records does this talk write? | four | [a record](https://github.com/kalonji-tools/purba/blob/b53ce224/docs/decisions/a-new-question-gets-a-new-record.md) decides it |
| 3 | Which jobs come first? | those that keep an outcome honest | [the quality priorities](https://github.com/kalonji-tools/purba/blob/b53ce224/LANDSCAPE.md?plain=1#L18-L22) decide it |

</details>

<details><summary>The commits on the source of execution, with the jobs that each one changed</summary>

`jobs.sh d4921d8d^ dc065418`. `x:` marks the source of another crate, and `lib` is `lib.rs`, which is no job.

```text
758e1382 fix fork,interrupt,x:fixtures
42101b60 fix watch
7de492ae fix interrupt
b1f01221 fix fork,watch,x:assertion,x:kit
f7f5ba2f fix fork
a21cc9ce fix fork,frames,interrupt,run
9a05a148 fix fork,frames,interrupt,x:assertion
368ec712 fix interrupt,lib,x:purba
af423d38 fix fork,x:assertion,x:fixtures,x:kit
da0cd17b refactor fork,frames,lib,outcome,watch
45b496a1 fix fork
ea40730d refactor fork,lib,watch,x:assertion,x:parsing,x:selection
12f721ed refactor fork,lib,run,x:command,x:dispatch,x:errors,x:reporting,x:selection
f8bf0c3b refactor fork,frames,outcome,x:assertion
d48ec5a7 refactor fork,interrupt,x:assertion
e40c15ed refactor fork,watch,x:assertion
8418f968 fix(execution) fork,frames,x:dispatch
49624ca3 feat fork,frames,watch
965a8b80 feat lib,x:assertion,x:selection
73040e1a feat lib,x:assertion,x:parsing,x:selection
d11b700f feat fork,frames,lib,outcome,watch,x:dispatch,x:kit,x:selection
d64e92bd feat fork,frames,lib,outcome,watch,x:assertion,x:kit,x:selection
0cc2ba39 fix(execution) fork,lib,watch,x:assertion
42b56789 fix(execution) fork,lib,watch,x:assertion
8ca41b5e feat(assertion) frames,x:assertion,x:errors,x:reporting
d4921d8d refactor fork,lib,outcome
```

```bash
#!/usr/bin/env bash
# Each commit from a start to an end that changed the source of execution, with the jobs that it changed.
set -euo pipefail
job() { case $1 in
  crates/execution/src/hand.rs) echo run;;
  crates/execution/src/fork.rs|crates/execution/src/zygote.rs|crates/execution/src/forked.rs) echo fork;;
  crates/execution/src/frame.rs) echo frames;;
  crates/execution/src/order.rs|crates/execution/src/facts.rs|crates/execution/src/step.rs) echo outcome;;
  crates/execution/src/paths.rs|crates/execution/src/descriptors.rs|crates/execution/src/mappings.rs|crates/execution/src/thread.rs|crates/execution/src/warning.rs|crates/execution/src/whence.rs) echo watch;;
  crates/execution/src/interrupt.rs) echo interrupt;;
  crates/execution/src/lib.rs) echo lib;;
  crates/*/src/*) echo "x:$(cut -d/ -f2 <<<"$1")";;
esac; }
git log --no-merges --format='%h %s' --abbrev=8 "$1..$2" -- crates/execution/src | while read -r c subject; do
  jobs=$(git show --no-renames --name-only --format= "$c" -- 'crates/*/src/*' | while read -r f; do job "$f"; done | sort -u | paste -sd,)
  echo "$c ${subject%%:*} $jobs"
done
```

</details>

Assisted-by: Claude:claude-opus-5-6
