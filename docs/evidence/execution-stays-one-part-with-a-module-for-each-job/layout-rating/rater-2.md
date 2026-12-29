# Report

Each change is made in the code, and each `./check … accept` passes. The layouts differ mostly in **what stays silent when you slip**, and in **whether the new rule fits the shape that is there**. A layout that is good for one change of a topic is often the weaker one for the other change, so several scores are the same.

I recognised the project: words such as "zygote" and "guard" match a test runner in the notes that my session loads by itself. The session that started me also passed on a line that says "guard holds the clock", which can hint at tree `M` of `names`. I opened no note, and I rated only what is here, but I was not fully blind.

How to read the evidence:

- A `file:line` is in the files as I got them (kept in `scratch/orig`). "Changed" means the file after my change.
- Each mistake is a scratch copy in `scratch/m`, run with `./check` and no `accept`. "Silent" means no compiler message and no failed test.

---

## `watching`

### 1. Scores

| layout | mistake | places | finding |
|---|---|---|---|
| K | 4 | 4 | 5 |
| R | 4 | 3 | 3 |
| W | 2 | 3 | 4 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| K | mistake | Forget `processes::left`: `warning: unused variable: children` (changed `watch.rs:10`). Forget `processes::alive`: `error[E0425]`. Only forgetting both lines is silent. |
| K | places | Copy 1: 3 lines in `watch.rs`, 1 in `main.rs`, and a new file of 15. Copy 2: 4 lines at one spot (`watch.rs:16`). |
| K | finding | `watch.rs:6-21` holds each check, its steps and its order, in 21 lines. I read one more file, `threads.rs`, to copy it. |
| R | mistake | Forget the entry in the list: `warning: unused import: crate::processes::Processes`. The trait makes you write all three functions. A `covers` copied from `descriptors.rs:11-13` is silent. |
| R | places | Copy 1: 2 lines in `check.rs`, 1 in `main.rs`, and a new file of 27. Copy 2: 11 lines in and 3 out, since `all()` (`check.rs:17`) knows no step. |
| R | finding | The order is in `check.rs:18-23`, but which steps a check looks at is in four other files (`hooks.rs:12`, `threads.rs:12`, `descriptors.rs:12`, `warnings.rs:9`). For copy 2, I read them all to know what looks at an undo. |
| W | mistake | Forget both lines in the undo only: silent. Forget only the undo's `let children`: also silent, because the call's `children` is still in scope. A wrong step name (`Step::Call` in the undo): silent. |
| W | places | Copy 1: 8 lines at 8 spots in `worker.rs`, 1 `use`, 1 in `main.rs`, and a new file of 15. Copy 2: two lines change places (`worker.rs:38-39`), the smallest of the three. |
| W | finding | One file of 41 lines shows everything, and copy 2 is found at once. For copy 1, you must read all four steps to find the 8 spots. |

The old test at `tests.rs:41` asks for the old order, so copy 2 changes that line in each layout.

The mistakes that I made in all three:

| mistake | K | R | W |
|---|---|---|---|
| the new check is left out at one place | warning, or a compile error | warning | **silent** |
| the new check is left out fully, imports too | silent | silent | not run: it needs 9 lines forgotten |
| the hook goes back before the warnings are taken | 2 old tests fail | 2 old tests fail | 1 old test fails |
| the undo's new order lands in the wrong steps | 3 old tests fail | 3 old tests fail | 1 old test fails |

### 3. Strong and weak points

- **K.** Strong: one function shows the steps, the look before, the look after and the order. Weak: each check is split over two or three lines of that function, and an order for one step needs a condition in the middle (`splice` in my change).
- **R.** Strong: a new check for all steps is one file and one entry, and the look before cannot be separated from the look after. Weak: one list gives one order for all steps. A second order needs a second list, and a later check must then be put in both.
- **W.** Strong: what one step does reads from top to bottom, and a rule for one step is a local edit. Weak: a rule for all steps is written four times, and nothing notices a missing one.

### 4. Is a layout written worse than it had to be?

- **W, yes.** `worker.rs:19`, `:26` and `:35` use the name `alive` again in one scope, so a forgotten look in a later step silently uses the earlier one. With `{ }` around each step, the same mistake gives `error[E0425]: cannot find value children in this scope` (I ran it). Forgetting both lines of a step stays silent even then.
- **K and R, slightly.** `main.rs:1`, `#![allow(dead_code, …)]`, hides a check that is written and never used. Without it, the compiler says `function alive is never used` (K) and `struct Processes is never constructed` (R). It would not help W, where the other three steps still use the check.

---

## `rereading`

### 1. Scores

| layout | mistake | places | finding |
|---|---|---|---|
| D | 3 | 3 | 4 |
| T | 3 | 3 | 4 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| D | mistake | Forget the arm in `decide`: `error[E0004]: non-exhaustive patterns`. A `break` without the label: an old test fails. Forget `stop = Some(Stop::Differs(index))` and keep the `break`: silent. |
| D | places | Copy 1: 23 lines in and 8 out without the indent, over 2 files: the loop, each `break`, the check, the `Stop` variant, its arm. Copy 2: 6 in and 2 out, at one spot (`run.rs:10-11`). |
| D | finding | The loop at `run.rs:10` is clearly the place. For copy 1 you also need `outcome.rs:14-21`, and must see that a changed stock ends the readings with no `Stop` (`run.rs:15-17`). |
| T | mistake | An ending is one `return` that carries its outcome, so no half of it can be forgotten. But leaving `backs.len() + 1` (`outcome.rs:24`) in copy 1 is silent, and then later expectations are not read. |
| T | places | Copy 1: 25 lines in and 8 out, in one function of one file. Copy 2: 20 in and 17 out over 2 files, since `next` reads only the last answer (`outcome.rs:15`) and then many come at once. |
| T | finding | Each rule is in `next` (`outcome.rs:14-36`), and `run.rs` is 14 lines. You must first work out how the state follows from `backs`. |

The mistakes that I made:

| mistake | D | T |
|---|---|---|
| a further reading that changed the stock does not end the readings | silent | silent |
| what follows the further readings: a lost `stop` (D), a wrong next index (T) | silent | silent |
| one call: the stock rule is forgotten | old test fails | old test fails |
| one call: a case with one expectation still calls the reader | silent | the old tests never end (stopped after 20 s) |
| one call: the last answer still decides | the loop has no such mistake | 4 old tests fail |

`accept` finds each silent mistake of these tables, here and in `watching`. The request leaves one case open: a further reading that differs and also changed the stock. I made it the error in both layouts, and no test looks at it.

In copy 2, three old tests asked that no later reading is made. The change makes that false, so I changed them in the same way in both layouts. Each now gives a later answer that would change the outcome if it counted.

### 3. Strong and weak points

- **D.** Strong: a plain loop, and reading many at once is almost no change. The compiler asks for an arm for each new ending. Weak: an ending is two statements in one file and one arm in another, and a loop in a loop needs a label on each `break`.
- **T.** Strong: `next` is a function of data only, all rules are in it, and `run.rs` stayed as it was in copy 1. Weak: it works out where it is from the list of answers each time, so a new kind of reading breaks what the list means. A `Read` of nothing makes `run` go round for ever.

### 4. Is a layout written worse than it had to be?

- **D, yes.** `Stop` (`outcome.rs:5-9`) repeats three variants of `Back`, and `run.rs:19-30` only copies one into the other. One arm that keeps the `Back` would do, with one `break` in place of three. That makes D's `places` in copy 1 look worse.
- **T, yes.** `outcome.rs:24`, `let later = backs.len() + 1;`, counts the answers in place of taking the index of the last one plus 1. That index is in the list already. This line alone makes the silent mistake of copy 1.
- **Both, equally.** `CHANGED` (`tests.rs:6`) holds, as the first reading of its expectation does (`tests.rs:79`). So the old test named "…changed_the_stock_counts…" does not show that it counts: when I drop that reading, all old tests pass in both.

---

## `testing`

### 1. Scores

| layout | proof | places | middle |
|---|---|---|---|
| P | 2 | 3 | 5 |
| H | 5 | 5 | 3 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| P | proof | I put 4 faults in `runner::run`, and no old test failed. `a_test_after_a_failed_one_still_runs` passes with a runner that stops after a failed test, because the loop that it checks is its own (`tests.rs:20`). |
| P | places | Copy 1: 4 lines out and 10 in. `Opened::run` was called at `tests.rs:20`, `:55`, `:56` and `:64`, and none of them compiled any more. |
| P | middle | Copy 2 is two calls with `system::end` between them, in 9 lines. The test holds the moment itself, so it is certain that no test runs then. |
| H | proof | The same 4 faults: each made one old test fail, and it was the test whose name says it. |
| H | places | Copy 1: no line of `tests.rs` changed. |
| H | middle | Copy 2 works through the `on` callback, in 11 lines. A test can only act right after an event, so the moments before the first test, or between a start and a wait, are out of reach. |

The four faults, on the runner as I got it:

| fault in `runner::run` | P | H |
|---|---|---|
| stops a module after a failed test | silent | `a_test_after_a_failed_one_still_runs` fails |
| a new process for each test | silent | `each_test_of_a_module_runs_in_one_process` fails |
| never closes the process | silent | `a_run_that_ended_leaves_no_process` fails |
| does not hand on `Event::Stopped` | silent | `a_module_that_raises_as_it_loads_leaves_no_process` fails |

With `fault`, only the new test fails in each layout. P gives `left: Ran(Passed)`, `right: Ended`. H gives `left: [Ran("t", Passed), Ran("u", Passed)]`, `right: [Ran("t", Passed), Ended("a", ["u"])]`.

I also ran each new test of copy 2 on the runner of copy 1. H's still passes, but there the second test already runs when the process ends, so "while no test runs" is no longer true, and nothing says so. P's does not compile, which makes you look at it again.

### 3. Strong and weak points

- **P.** Strong: it reaches any moment, and a failure points at one call. Weak: it checks the parts and hardly the loop that joins them. The runner must also make `Gave`, `Opened`, `open`, `run` and `close` public for it.
- **H.** Strong: it checks what a user of the runner gets, and it survives a new inside. Weak: it depends on when `on` is called, and a test can keep its colour while its moment changes.

### 4. Is a layout written worse than it had to be?

- **P, yes, twice.**
  - `tests.rs:78` puts the failed test last in its module. With it first, P's own test of a whole run finds "stops after a failed test" (I ran it). No test of P asks for `Event::Stopped` either, though its helper `events` (`tests.rs:70`) could. So part of the low `proof` is these tests and not the layout.
  - `tests.rs:55`, `:56` and `:64` repeat the call that a helper could hold. With one helper, copy 1 would change about one spot.
- **H, no.** One small point: `tests.rs:62` ignores the events, so "leaves no process" would also pass for a run that did nothing.

---

## `names`

### 1. Scores

| tree | sure | places |
|---|---|---|
| F | 4 | 4 |
| M | 3 | 3 |
| Y | 3 | 4 |

### 2. Evidence

| tree | criterion | evidence |
|---|---|---|
| F | sure | 3 of 12 requests have a `?`. Line 3 says "forks, signals, waits for and ends each process", which answers 1, 3, 8 and 12. |
| F | places | 18 files over the 12 requests. |
| M | sure | 6 of 12 have a `?`. No line says who waits for a process, and both `reader.rs` and `replay.rs` are "for one expectation". |
| M | places | 21 files over the 12 requests. A rule for each process touches one file for each process (3, 8). |
| Y | sure | 7 of 12 have a `?`. No line names the list of the checks (2), or says who decides how often an expectation is read (10). |
| Y | places | 19 files over the 12 requests. |

### 3. Strong and weak points

- **F.** Strong: one file for each job, and each line says what the job is. Weak: `process.rs` and `worker.rs` answer many requests because they hold much. You know the file soon, but the tree cannot show how much you then read in it.
- **M.** Strong: the file is the process, so "in which process does this happen" is answered by the name. `case/watch.rs` is one file for a new check. Weak: what all processes share has no clear home.
- **Y.** Strong: small jobs have a clear file (`limit.rs`, `fork.rs`, `order.rs`). Weak: `hand.rs`, `facts.rs` and `step.rs` say little by name, and `zygote.rs` is not the code in the zygote: that is `forked.rs`.

### 4. Is a layout written worse than it had to be?

- **M, yes.** `M.txt:15` puts "the fork itself" at the end of the line of `frame.rs`, a file about messages. I found it only by reading each line. No line says who waits for a process, which costs M request 3.
- **Y, yes.** `Y.txt:7` leaves out who decides the next reading, which `F.txt:13` and `M.txt:4` do say. That costs Y request 10. No line says where the list and the order of the checks are, which `F.txt:6` does say. That costs Y request 2.
- **F, no.** But request 3 uses F's own words ("waits for a process", `F.txt:3`), which helps F.

### 5. The files for each request

"new" is a file that I would add. `?` means that I had to guess.

| request | F | M | Y |
|---|---|---|---|
| 1 time to end | `process.rs` | `guard.rs` | `limit.rs` |
| 2 `process-left` | `watch.rs`, new `watch/processes.rs` | `case/watch.rs` | new `processes.rs`, `forked.rs` `?` |
| 3 `pidfd` | `process.rs` | `main.rs`, `zygote.rs`, `case.rs` `?` | `fork.rs`, `zygote.rs` `?` |
| 4 warning and failed assert | `outcome.rs` | `main/outcome.rs` | `order.rs` |
| 5 temporary directory | `worker.rs`, `process.rs` `?` | `case.rs`, `zygote.rs` `?` | `forked.rs`, `zygote.rs` `?` |
| 6 seed of `random` | `worker.rs` | `reader.rs`, `replay.rs` `?` | `forked.rs` |
| 7 reverse order | `run.rs` | `main.rs` | `hand.rs` |
| 8 second Ctrl-C | `interrupt.rs`, `process.rs` | `main/interrupt.rs`, `main.rs`, `guard.rs` `?` | `interrupt.rs`, `zygote.rs` `?` |
| 9 time of a case | `worker.rs`, `frame.rs`, `outcome.rs` `?` | `case.rs`, `frame.rs`, `main/outcome.rs` `?` | `forked.rs`, `frame.rs`, `facts.rs` `?` |
| 10 six more readings | `outcome.rs` | `main/outcome.rs` | `zygote.rs` `?` |
| 11 four cases at a time | `run.rs`, `process.rs` `?` | `main.rs`, `zygote.rs` `?` | `hand.rs`, `zygote.rs` `?` |
| 12 empty stdin | `process.rs` | `frame.rs` | `fork.rs` |

The guess in 5 is the same for each tree: who removes the directory when the case is ended from outside. In 9, it is which file holds what "stands beside" the outcome. In 11, it is whether the side that forks can already hold several cases.

---

## What I did not do

- One run of `./check` failed at the link step (`linking with cc failed`), for a scratch copy of W. The same copy built on the next run, and I did not look for the cause.
- The mistakes are ones that I chose. Another person makes others.
- `scratch/` holds the files as I got them and the copies with a mistake. You can delete it.
