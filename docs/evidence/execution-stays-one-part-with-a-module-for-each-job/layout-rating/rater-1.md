# Report on the layouts

Each change could be made in each layout, and each final `./check` passed. The layouts differ in what a mistake shows. Where a rule is written once, a forgotten part cannot happen or does not compile. Where a rule is written once for each step or each arm, a forgotten part often passes every old test. In `testing`, the difference is what a test calls: the whole run, or one part of the runner. In `names`, the difference comes as much from the words beside each file as from the files.

I recognise the project: this looks like purba, a Rust runner of Python tests. The context that I was started with holds a list of titles of notes on it, and one line of a conversation that says "guard holds the clock". That line touches request 1 of `names`. I opened no note and rated only what is here.

**How to read the evidence.** A line number is of the file as I got it (`scratch/orig/`), unless "after" stands beside it. A count such as `+3 -1` is lines added and removed. The mistakes are in `scratch/m/<name>`. "Old test" is a test in `tests.rs`. "Only accept" means that `./check` without `accept` passed and said nothing.

**Two choices of mine.**

- In `rereading`, copy 1, the prompt does not say what a further reading gives when it both differs and changed the stock. I give the error `does not repeat`, in both layouts.
- In `watching`, copy 2, and in `rereading`, copy 2, old tests state the old behaviour, so I changed them. The changes are the same in each layout: one line in `watching`, six in `rereading`.

One run of `./check` on a scratch copy failed in the linker (`cc`). The same run passed the linker when I ran it again, and I did not look for the cause.

## `watching`

### Scores

| layout | mistake | places | finding |
|---|---|---|---|
| R | 2 | 2 | 4 |
| W | 4 | 4 | 5 |
| K | 3 | 4 | 3 |

### Evidence

| layout | criterion | evidence |
|---|---|---|
| R | mistake | `R-before`: without `let born` in the undo, it compiles with no warning and 5 of 5 old tests pass. The undo then reads the list of the call, and accept shows `"[process-left] undo: 42"`, a child of the call. |
| R | places | Copy 1: 9 places in `worker.rs` (+9 -1), a new file, and `main.rs`. Copy 2: one line moves (`worker.rs:38`). |
| R | finding | One file of 41 lines holds each step in the order in which it runs. The undo is the block `worker.rs:35-39`. |
| W | mistake | `W-before` does not compile (`E0425: cannot find value born`). `W-half` gives `warning: unused variable: born`. No step can be forgotten, since `watch.rs:6` serves each step. |
| W | places | Copy 1: 3 places in `watch.rs` (+3 -1), a new file, and `main.rs`. Copy 2: 1 place in `watch.rs` (+3 -1). |
| W | finding | `watch.rs:1` says "which checks look at it, and in which order", which is both changes. The file has 21 lines. |
| K | mistake | `K-half` gives `warning: unused import`, and `K-before` gives `warning: unused variable: w`. `K-step`, a wrong `covers`, and `K-unlisted`, a check that is not in the list, show nothing. |
| K | places | Copy 1: 2 places in `check.rs` (+2 -0), a new file of 27 lines, and `main.rs`. Copy 2: 3 places in `check.rs` (+10 -5). |
| K | finding | `check.rs:16-24` is the list, but you also read the trait (`check.rs:8-14`), `around`, and one check as a model. No place says that the order can depend on the step. |

### What each mistake showed

| mistake | R | W | K |
|---|---|---|---|
| the report of the new check is forgotten | compiler warning (in the undo) | compiler warning | compiler warning; nothing when its import is forgotten too |
| what was alive before the step is not kept | nothing (in the undo) | compile error | compiler warning |
| one step is forgotten | nothing | cannot happen | nothing (wrong `covers`) |
| the hook is put back before the warnings are taken | 1 old test (in the call) | compile error, for the swap of the two parts | 2 old tests |
| the new check stands before the descriptors | only accept | only accept | only accept |
| copy 2: the new order also in another step | 1 old test (in the call) | 3 old tests | 3 old tests |

### Strong and weak points

- **R, strong:** you read a step from top to bottom, with no condition. A step can have its own order for the price of one moved line.
- **R, weak:** each check of each step is two lines far from each other. The names `alive` of three steps live in one function, so a forgotten line takes the list of an earlier step.
- **W, strong:** one place for each check and one place for the order. The compiler ties the line before the step to the line after it.
- **W, weak:** what one step does is spread over conditions (`watch.rs:7`, `:9`, `:13`, `:17`). My copy 2 adds one more condition, and a `splice`.
- **K, strong:** a new check changes no line of `around`. The trait makes you answer for which steps it looks.
- **K, weak:** the order is the order of a list of `Box<dyn Check>`, whose items have no name. My copy 2 therefore moves a check by its index: `checks.swap(0, 2)`. That the hook comes after the warnings is only a comment (`hooks.rs:19-20`), and the list is in another file.

### Is a layout written worse than it had to be?

- **R, yes.** `worker.rs:19`, `:26` and `:35` name `alive` three times in one function. A block or a function for each step would make a forgotten line a compile error, as it is in `load`. A part of the low `mistake` score comes from this.
- **W, a little.** `watch.rs:13-15` and `:17-19` use an `if let` for each check that does not look at each step. It is only longer.
- **K, a little.** `covers` (`check.rs:10`) has no default, so `threads.rs:11-13` and `warnings.rs:8-10` each spend three lines on `true`. `hooks.rs:21-28` returns a `Vec` for at most one fault.
- **Each layout:** `main.rs:1` allows `dead_code`. This hides a check that is written and not used. Without it, `K-unlisted` gives `struct Children is never constructed`. It hurts K most, since only K has a list to forget.

## `rereading`

### Scores

| layout | mistake | places | finding |
|---|---|---|---|
| T | 3 | 3 | 4 |
| D | 3 | 3 | 4 |

### Evidence

| layout | criterion | evidence |
|---|---|---|
| T | mistake | `T1-changed` and `T2-stock` each fail an old test, and `T2-last` fails 3. `T1-position`, which keeps the rule of `outcome.rs:24`, passes 6 of 6 old tests, and accept shows `[1, 1, 1, 1]` for `[1, 1, 1, 1, 2]`. |
| T | places | Copy 1: one file, 3 places (+26 -5), and `run.rs` stays. Copy 2: two files, `outcome.rs` (+18 -18) and `run.rs` (+4 -1). |
| T | finding | `outcome.rs:1` says "What a case needs next: one more reading, or its outcome". Each rule is in one function of 23 lines, but you must work out that the count of `backs` is a position. |
| D | mistake | `D1-noarm` does not compile (`E0004 ... Some(Stop::Differs(_)) not covered`). `break` in place of `break 'readings` fails an old test in 3 of 5 arms. In the arms `Ended` and `Differs` it shows nothing. |
| D | places | Copy 1: two files, `run.rs` (+33 -20, or +21 -8 without the indent) and `outcome.rs` (+5 -0). Copy 2: one file, 2 places (+6 -3). |
| D | finding | `run.rs:10-32` is a plain loop, so the place of each reading is plain. For copy 1 you also need `Stop` and `decide` in the other file. |

### What each mistake showed

| mistake | T | D |
|---|---|---|
| copy 1: a reading that changed the stock does not end the readings | old test and compiler warning | old test |
| copy 1: one other rule ends only the readings of this expectation | cannot happen | old test for `Refused` and `Interrupted`; only accept for `Differs`; for `Ended` accept passes too |
| copy 1: the next expectation comes from the count of the readings | only accept | cannot happen |
| copy 1: the new end has no outcome | not tried: a `Decided` holds its outcome | compile error |
| copy 2: a changed stock does not end what counts | old test | old test and compiler warning |
| copy 2: only the last one that came back is looked at | 3 old tests | cannot happen |
| copy 2: the case with one expectation is forgotten | the old test never ends (stopped after 10 s) | only accept: one call with nothing to read |

### Strong and weak points

- **T, strong:** a rule that ends the readings gives the outcome where it is found, so its two halves cannot come apart. `next` is a plain function of data. In copy 1 the code that reads did not change.
- **T, weak:** `next` rebuilds from the list where the run stands. When a case can read an expectation more than once, that takes a filter over the list. A mistake in it can be a run that never ends.
- **D, strong:** the loop holds the position, so "read again" is a loop in a loop. Copy 2 changed only the head of that loop, and `decide` did not change.
- **D, weak:** each rule has two halves, a `Stop` with a `break`, and an arm in `decide`. The compiler checks the arm, and nothing checks the `break`.

### Is a layout written worse than it had to be?

- **T, yes.** `outcome.rs:24`, `let later = backs.len() + 1;`, takes the position from the count, though each entry of `backs` holds its index. From the index of the last entry, the silent mistake `T1-position` would not be there to make.
- **D, yes.** `run.rs:19-30` writes the same three lines for each of three arms. One function that gives `Result<Reading, Stop>` would leave one place that ends the loop, and copy 1 would not need five `break 'readings`.
- **The tests hurt D only.** `tests.rs:64-66` puts `Back::Ended(9)` at the last expectation, so `reader.read == [1, 2]` holds even when the end does not stop the readings. `accept.rs:31-40` leaves out `Ended`. T cannot have that mistake, so only D pays for it.

## `testing`

### Scores

| layout | proof | places | middle |
|---|---|---|---|
| P | 4 | 5 | 3 |
| H | 3 | 3 | 5 |

### Evidence

I put six faults into the runner as I got it. Each one is in `scratch/m/<layout>-<fault>`.

| fault in the runner | P | H |
|---|---|---|
| `stopfail`: a module stops after a test that failed | `a_test_after_a_failed_one_still_runs` fails | nothing |
| `reopen`: each test gets a process of its own | `each_test_of_a_module_runs_in_one_process` fails | nothing |
| `noclose`: a run leaves the process of a module | `a_run_that_ended_leaves_no_process` fails | nothing |
| `raiseleft`: a load that raises leaves its process | an old test fails | an old test fails |
| `nobreak`: the run goes on after the end of a module | an old test fails | an old test fails |
| `endkeeps`: a test that ends its module leaves the process | nothing | nothing |

| layout | criterion | evidence |
|---|---|---|
| P | proof | 5 of the 6 faults fail a test whose name says that behaviour. After copy 1, `a_test_after_a_failed_one_still_runs` still passes, but its second test now begins before the first one failed. |
| P | places | Copy 1 changed 0 lines of `tests.rs`. The new test of copy 2 also passes on the runner of copy 1. |
| P | middle | Only `on` gives a test a moment to act: `runner::run(&[a], &mut \|event\| { ... system::end ... })`. After copy 1 the next test already runs at each event between two tests, so "while no test runs" can no longer be reached there. |
| H | proof | 3 of the 6 faults pass 9 of 9 tests, though two of those tests have the name of the behaviour (`tests.rs:34`, `:51`). |
| H | places | Copy 1 changed 4 places of `tests.rs` (+10 -4). The new test of copy 2 on the runner of copy 1 gives `error[E0599]: no method named run`. |
| H | middle | The new test of copy 2 is five lines in the order of what happens. After copy 1, a test can end the process between `start` and `wait` (`H-middle`, passes). |

In both layouts, the new test of copy 2 passes, and with `fault` it is the only test that fails. With copy 1 done, `one`, a runner that runs one test at a time, passes each old test in both layouts.

### Strong and weak points

- **P, strong:** a test shows what a user of the runner gets. The parts of the runner can change shape, and the tests stay.
- **P, weak:** a failure names the run and not the part. A test can act only between two events. In copy 2 a comment had to say why no test runs at that moment.
- **H, strong:** a test says each step itself, so it can stop at each of them. A failure points at one part.
- **H, weak:** the test plays the part of `run`, so what `run` does wrong is not seen. Two types and three functions of the runner are `pub` that P keeps private: `Gave`, `Opened`, `open`, `run` and `close`. My new test shows that the test left gives `Ended`, and not that the run names it.

### Is a layout written worse than it had to be?

- **H, yes, on `proof`.** `tests.rs:51-58` has the name `each_test_of_a_module_runs_in_one_process`, but it gives the same `opened` to both tests itself, so the name is true whatever `run` does. The layout already tests `run` twice (`tests.rs:77`, `:87`). If `tests.rs:78` put the failed test first, and one of the two looked at `system::alive()` at the end, `stopfail` and `noclose` would show.
- **H, a little, on `places`.** `tests.rs:55`, `:56` and `:64` call `opened.run` and not a helper. With one helper, copy 1 would change one place.
- **P, no.** I found no line that makes it worse than it had to be.

## `names`

### Scores

| tree | sure | places |
|---|---|---|
| Y | 3 | 4 |
| M | 2 | 3 |
| F | 4 | 4 |

### Evidence

| tree | criterion | evidence |
|---|---|---|
| Y | sure | 6 of 12 requests have a `?`. No line says who waits for a process or who ends the processes of the run after a Ctrl-C. Two lines read an expectation alone: `reader.rs` and `replay.rs`. |
| Y | places | 19 files for 12 requests, and 6 requests change one file only. |
| M | sure | 7 of 12 requests have a `?`. `order.rs`, `facts.rs` and `step.rs` ("what a load or a call met") share the outcome, and no line says who decides on the next reading. |
| M | places | 21 files for 12 requests, and 6 requests change one file only. A new fault reaches three files. |
| F | sure | 3 of 12 requests have a `?`. `process.rs` says "forks, signals, waits for and ends each process of the run", which answers requests 1, 3, 8 and 12. |
| F | places | 18 files for 12 requests, and 7 requests change one file only. |

### The files for each request

"new" is a file that the tree does not have yet.

| request | Y | M | F |
|---|---|---|---|
| 1. 5 s to end | `guard.rs` | `limit.rs` | `process.rs` |
| 2. `process-left` | `case/watch.rs` | new, `forked.rs`, `facts.rs` **?** | new in `watch/`, `watch.rs` |
| 3. `pidfd` | `frame.rs`, `main.rs` **?** | `fork.rs`, `zygote.rs` **?** | `process.rs` |
| 4. warning and failed assert | `main/outcome.rs` | `order.rs` | `outcome.rs` |
| 5. temporary directory | `case.rs`, `zygote.rs` **?** | `forked.rs`, `zygote.rs` **?** | `worker.rs`, `process.rs` **?** |
| 6. seed of `random` | `reader.rs`, `replay.rs` **?** | `forked.rs` | `worker.rs` |
| 7. reverse order | `main.rs` | `hand.rs` | `run.rs` |
| 8. second Ctrl-C | `main/interrupt.rs`, `main.rs` **?** | `interrupt.rs`, `zygote.rs` **?** | `interrupt.rs`, `process.rs` |
| 9. time of a case | `case.rs`, `frame.rs`, `main.rs` **?** | `forked.rs`, `frame.rs`, `zygote.rs`, `hand.rs` **?** | `worker.rs`, `frame.rs`, `run.rs` **?** |
| 10. six more readings | `main/outcome.rs` | `order.rs` **?** | `outcome.rs` |
| 11. four cases at a time | `main.rs`, `zygote.rs` **?** | `hand.rs`, `zygote.rs` **?** | `run.rs`, `process.rs` **?** |
| 12. empty stdin | `frame.rs` | `fork.rs` | `process.rs` |

Requests 5, 9 and 11 have a `?` in each tree. There the request leaves something open: who deletes the directory when a case dies, who measures the time, and who waits for four cases.

### Strong and weak points

- **Y, strong:** a file is a process, so "which process does this" gives the file. The outcome has one home.
- **Y, weak:** what many processes do has no plain home. The fork stands in `frame.rs`, whose name says messages.
- **M, strong:** a small thing has a file with its name: `limit.rs`, `fork.rs`, `order.rs`, `warning.rs`.
- **M, weak:** the two sides of a process are in `zygote.rs` and `forked.rs`, and the outcome is in three files, so a request often crosses files.
- **F, strong:** each act on a process is in one file, the outcome has one home, and each check has its own file beside the order of the checks.
- **F, weak:** `process.rs` takes 3 requests alone, and a part of 3 more. The tree finds the file, but it does not say where in a large file to look.

### Is a layout written worse than it had to be?

- **M, yes.** `M.txt:7`, `order.rs`, says "the order that decides the outcome of a case; the suppressions". `Y.txt:4` and `F.txt:13` also say "which reading it needs next", which is request 10. M has no such words on any line, so its `?` there comes from the text and not from the files. `M.txt:9`, "what a load or a call met", says too little to use.
- **Y, yes.** No line says who waits for a process or who signals it (requests 3 and 8). `Y.txt:15` hides the fork behind the name `frame.rs`.
- **F has the better text.** `F.txt:3` lists the verbs of requests 1, 3, 8 and 12 nearly word for word. A part of its `sure` score comes from that line.
