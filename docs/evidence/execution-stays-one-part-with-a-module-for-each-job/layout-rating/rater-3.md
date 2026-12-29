# Report on the code layouts

Every change works in every layout: each copy passes its own check, with `accept` where the change has it. What differs is what happens when the change is made wrongly, and how much has to move. In `watching`, `rereading` and `testing` no layout is best on every criterion. A mistake in the new check of `watching` is never caught by an old test, in any layout, because no old test leaves a child process. The same holds for the further readings of `rereading`, because no old test has a reading alone that differs from the first reading.

Recognised: yes, this looks like the project `purba`. Notes about it were in my context before I began. So was one line, "guard holds the clock", which fits the `guard.rs` line of tree `M`. I gave it no weight, but the rating of `names` is not fully blind.

Two notes on the runs:

- `./check` is not safe beside another `./check` on the same machine. One run gave me the accept tests of another copy, and one run gave a linker crash. The likely cause is that `rustc` puts its object files in the shared `/tmp`, under one name. I ran every check again, one at a time, with `TMPDIR` inside this folder. The results below come from those runs.
- The mistakes are in `scratch/m/<topic>/<letter>/<copy>-<name>`, with the output beside each one of `watching` and `rereading`. The untouched copies are in `scratch/orig`.

Copy 2 of `watching` breaks one old test in each layout, since `tests.rs:41` states the old order of the undo. I changed that line in the same way in all three.

Line numbers are those of the original files, unless "changed" stands beside them.

---

## `watching`

### 1. Scores

| layout | mistake | places | finding |
|---|---|---|---|
| W | 4 | 4 | 3 |
| K | 2 | 2 | 4 |
| R | 4 | 4 | 5 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| W | mistake | A check with no `before` does not compile (`E0046: missing: before`), and a snapshot after the step cannot be written. A check left out of the list (`check.rs:18`) passes all 5 old tests. |
| W | places | Copy 1: a new file, `mod`, and 2 lines in `check.rs`, for all four steps. Copy 2: `check.rs` +9 −6, with a new parameter on `all`. |
| W | finding | You read the trait, the list, `around` and one `covers` before you know which checks look at an undo. `check.rs` alone does not say it. |
| K | mistake | Four mistakes in the new check gave no warning and 5 passed tests: no check in the undo, no check in the load, `Step::Call` in the undo, and an old `children` in the undo. |
| K | places | Copy 1: 9 separate places in `worker.rs`, 8 of them the same pair of lines four times. Copy 2: one line moves (`worker.rs:38`). |
| K | finding | `worker.rs:35-39` is the undo, in the order in which it runs. For copy 1 you must find four blocks, all in that file. |
| R | mistake | A forgotten snapshot does not compile (`E0425: cannot find value children`), and a forgotten `left` warns (`unused variable: children`). A snapshot after `act(w)` passes with no word. |
| R | places | Copy 1: a new file, `mod`, and 3 lines in `watch.rs`, for all four steps. Copy 2: one place, `watch.rs:16`, +7 −1. |
| R | finding | `watch.rs` is 21 lines, and shows each check, its steps and the order on one page. |

What the same mistake gave, without `accept`:

| mistake | W | K | R |
|---|---|---|---|
| the hook goes back before the warnings are taken | 2 old tests fail | 1 old test fails (call only) | 2 old tests fail |
| half of the new check is forgotten | compile error | a warning, or nothing | compile error, or a warning |
| the new check is forgotten in one step | needs a wrong `covers`: nothing | nothing | needs a condition that is not there |
| the whole new check is not called | nothing, or `unused import` | nothing (one step) | nothing, or `unused import` |
| the snapshot comes after the step | cannot be written | nothing | nothing |
| the new fault is not the last | nothing | nothing | nothing |
| copy 2: the new order in another step too | 3 old tests fail | 1 old test fails | 3 old tests fail |

### 3. Strong and weak points

- **W.** Strong: a new check is one file and one line in a list, and the trait asks for both halves of it. Weak: the steps of a check stand in its own file, so no place shows what looks at one step. An order that differs for one step does not fit a list that has one order.
- **K.** Strong: each step reads from top to bottom, and an order for one step is one moved line. Weak: a check for every step is written four times, and nothing tells when one of the four is missing or names the wrong step.
- **R.** Strong: one page for every step, and a new check is two lines there. Weak: the two halves of a check are far apart, and nothing asks for the right side of `act(w)`. Each exception for one step adds an `if` to the one function.

### 4. Written worse than it had to be?

- **K: yes.** `worker.rs:26` and `worker.rs:35` bind `alive` again in the same scope as `worker.rs:19`. So a forgotten snapshot takes the value of the step before. I put each step in a block of its own and forgot the same line: `E0425`, a compile error. This would raise K on `mistake`. The missing step and the wrong step would stay silent.
- **W: a little.** `threads.rs:11-13` and `warnings.rs:8-10` write out `covers` as `true`. A default in the trait would do that, so each such file is 3 lines longer than needed.
- **R: no.**
- **All three:** `main.rs:1` has `allow(dead_code)`. Without it, a check that is never called gives `struct Processes is never constructed` in W, and `function left is never used` in R. K gets no help from it when only one step is forgotten. So the line hides a strength of W and R.

---

## `rereading`

### 1. Scores

| layout | mistake | places | finding |
|---|---|---|---|
| D | 3 | 4 | 4 |
| T | 3 | 3 | 4 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| D | mistake | A new `Stop` with no arm does not compile (`E0004`). Further readings in an inner loop that keeps only `Back::Read` lose a refusal and an interrupt, and all 6 old tests pass. |
| D | places | Copy 1: two files, `run.rs` +23 −3 and `outcome.rs` +5. Copy 2: `run.rs` only, 4 new lines of code; the four arms stay. |
| D | finding | `run.rs:10-32` shows the loop and each end of it. For copy 1 you also read `Stop` and `decide` in `outcome.rs`. |
| T | mistake | Every reading passes the one `match` (`outcome.rs:15`), so no rule can be forgotten for a further reading. But `backs.len() + 1` (`outcome.rs:24`), left as it is, then skips expectations, and all 6 old tests pass. |
| T | places | Copy 1: `outcome.rs` only, +14 −5. Copy 2: two files, `outcome.rs` +18 −18 and `run.rs` +4 −1; most of `next` is written again. |
| T | finding | One function, `outcome.rs:14-36`, holds each rule, and `run.rs` is 14 lines. For copy 2 you must see that `backs.last()` means "one at a time". |

What the same mistake gave, without `accept`:

| mistake | D | T |
|---|---|---|
| copy 1: a stock change of a further reading does not end the readings | nothing | nothing |
| copy 1: two further readings in place of three | nothing | nothing |
| copy 1: a further reading that differs gives no error | nothing (`stop` not set) | a warning (`unused variable: agree`) |
| copy 1: never goes to the next expectation | 2 old tests fail | 2 old tests fail |
| copy 1: the next expectation still comes from the count | not in this layout | nothing |
| copy 2: a stock change does not end the readings | 1 old test fails | 1 old test fails |
| copy 2: something later wins over the reading that ends | 1 old test fails for each `break` | 3 old tests fail (only the last one is looked at) |
| copy 2: a case with one expectation is not left out | nothing: an empty call | the tests hang, until I stopped them after 15 s |

Copy 2 needs the same 6 lines of the old tests changed in both layouts. I gave each of the three tests a later answer that would change the outcome if it counted.

### 3. Strong and weak points

- **D.** Strong: the loop is plain, so to read all at once is a small change. The type `Stop` makes the compiler ask for the words of each new end. Weak: a new way to end needs a variant, an arm, a `stop =` and a `break`, in two files. A second place that calls the reader must repeat every rule.
- **T.** Strong: what comes next is one function of what came back, and a new rule for one more reading stays in one file. `run.rs` did not change in copy 1. Weak: the function works out where it is from the length and the end of a list. When `next` asks for nothing new, the loop of `run.rs` never ends.

### 4. Written worse than it had to be?

- **D: a little.** `run.rs:19-30` and `outcome.rs:5-9` copy three variants of `Back` into `Stop`, one by one, with a `break` in each arm. One arm that keeps the `Back` itself would do for all three. It changes no score, since the new error of copy 1 needs a place of its own in any case.
- **T: yes, one line.** `outcome.rs:24`, `let later = backs.len() + 1`, takes the next expectation from a count. The index is in the last entry, `backs.last()`, which line 15 already reads. With `index + 1` the silent mistake of copy 1 could not happen. This would raise T on `mistake`.

---

## `testing`

### 1. Scores

| layout | proof | places | middle |
|---|---|---|---|
| H | 4 | 5 | 2 |
| P | 3 | 3 | 5 |

### 2. Evidence

| layout | criterion | evidence |
|---|---|---|
| H | proof | 8 of 8 faults that I put in the runner made a test fail. But the new test of copy 2 still passes on the runner of copy 1, where its moment is wrong: `event t, running 1`. |
| H | places | Copy 1 changed 0 lines of `tests.rs`. |
| H | middle | The only way in is `on`, after an event. The moment before the first test cannot be reached, and with two tests at a time `u` already runs when the event of `t` comes. |
| P | proof | 4 of the same 8 faults passed every test. `each_test_of_a_module_runs_in_one_process` (`tests.rs:51`) passes when the runner starts a process for each test. |
| P | places | Copy 1: 4 calls of `opened.run` did not compile (`tests.rs:20, 55, 56, 64`); +13 −4 lines. |
| P | middle | The new test is run, end, run, with no callback. On the changed runner I also ended the process during a test and before the first test: both tests passed. |

The faults in the runner, with the old tests and the new test of copy 2:

| fault in the runner | H | P |
|---|---|---|
| `run` does not close the process | fails | **passes** |
| `run` says nothing of a module that raises | fails | **passes** |
| `run` stops a module at its first failed test | fails | **passes** |
| `run` starts a process for each test | fails | **passes** |
| `close` does nothing | fails | fails |
| a load that raises leaves its process | fails | fails |
| `Ended` names one test too few | fails | fails |
| a test that passes gives failed | fails | fails |

On the changed runner of copy 1, a `wait` that takes the newest test fails old tests in both layouts. A runner that still runs one test at a time passes every old test in both; only `accept` shows it.

Both new tests of copy 2 pass, and with `fault` only the new test fails: H gives `Ran("u", Passed)`, P gives `Ran(Passed)`.

### 3. Strong and weak points

- **H.** Strong: the tests say what a run hands on, so the inside of the runner can change under them. They cover the loop of `run`. Weak: a moment in the middle needs a callback and a claim about when events come. That claim can go false while the test still passes.
- **P.** Strong: each moment is a line of the test, and a failure names the step. Weak: 7 of the 9 old tests do not go through `run`, so its loop has little cover. A change of `Opened` breaks the tests, and `Gave`, `Opened`, `open`, `run` and `close` must be `pub` for them.

### 4. Written worse than it had to be?

- **P: yes, on `places`.** `tests.rs:55, 56, 64` call `opened.run` directly beside the helper at `tests.rs:20`. One helper that runs one test would make copy 1 one place in place of four.
- **P: yes, on `proof`.** `tests.rs:51` takes the name of a behaviour of the whole run, and `tests.rs:34` does too, but each tests only `Opened`. The helper `events` (`tests.rs:70`) is there and could have carried both. This is a choice of these tests, and not only of the layout.
- **H: no.**

---

## `names`

### 1. Scores

| tree | sure | places |
|---|---|---|
| F | 3 | 3 |
| Y | 4 | 4 |
| M | 3 | 3 |

### 2. Evidence

| tree | criterion | evidence |
|---|---|---|
| F | sure | 6 of 12 requests have a `?` (3, 5, 8, 9, 10, 11). No line says who decides on one more reading. |
| F | places | 5 requests change one file. Requests 2 and 9 change four files each. |
| Y | sure | 4 of 12 requests have a `?` (2, 5, 9, 11). "forks, signals, waits for and ends each process" answers 1, 3, 8 and 12. |
| Y | places | 7 requests change one file, and none changes more than three. |
| M | sure | 7 of 12 requests have a `?` (2, 3, 5, 6, 8, 9, 11). No line says who waits for a process. |
| M | places | 5 requests change one file. Requests 3, 6, 9 and 11 change three files each, since each process has its own file. |

### 3. Strong and weak points

- **F.** Strong: small files with one subject, so 1, 4 and 7 are sure at once. `facts.rs` and `order.rs` say where a new fault goes. Weak: the names `fork.rs` and `forked.rs` are easy to mix up, and a new fault passes through four files. "Asks for each reading alone" (`zygote.rs`) and "decides" (`order.rs`) leave request 10 open.
- **Y.** Strong: all work on processes has one home, and so has the decision on the next reading. Weak: `process.rs` holds much, so its one file per request can be a large one. `worker.rs` and `process.rs` share a case, and who cleans up after a killed case is open.
- **M.** Strong: the tree shows which process runs which code, so 1, 5 and 9 start from a clear file. `main/outcome.rs` answers 4 and 10. Weak: a rule for every process has no home. `reader.rs` and `replay.rs` both serve one expectation, so request 6 needs a guess.

### 4. Written worse than it had to be?

- **Y: its tree leaves things out, which helps it.** The line of `process.rs` names "the guard, the holder, each zygote, case and reader". No line names the process that holds a shared fixture, which F and M both list (`shared.rs`), or the loading of the libraries (`holder.rs` in F and M). With those lines Y could need more files or more guesses.
- **M: yes, `frame.rs`.** "each message that crosses between two processes, and the fork itself" puts two subjects in one file, under the name of the first. A file for the fork and the wait would answer request 3, and make 12 easier to find.
- **F: yes, the line of `order.rs`.** It does not say which file decides on one more reading. Y and M say "which reading it needs next" in so many words, so request 10 is a guess in F by its words, and not only by its files.

### 5. The files for each request

A `?` stands for the whole cell: at least one file in it is a guess. "new" is a file that is not in the tree.

| request | F | Y | M |
|---|---|---|---|
| 1. 5 s to end | `limit.rs` | `process.rs` | `guard.rs` |
| 2. `process-left` | new `children.rs`, `forked.rs`, `facts.rs`, `order.rs` | `watch.rs`, new `watch/children.rs`, `outcome.rs` ? | `case/watch.rs`, `main/outcome.rs` ? |
| 3. `pidfd` | `fork.rs`, `zygote.rs` ? | `process.rs` | `main.rs`, `holder.rs`, `zygote.rs` ? |
| 4. warning and failed assert | `order.rs` | `outcome.rs` | `main/outcome.rs` |
| 5. temporary directory | `forked.rs`, `zygote.rs` ? | `worker.rs`, `process.rs` ? | `case.rs`, `zygote.rs` ? |
| 6. seed of `random` | `forked.rs` | `worker.rs` | `case.rs`, `reader.rs`, `replay.rs` ? |
| 7. reverse order | `hand.rs` | `run.rs` | `main.rs` |
| 8. second Ctrl-C | `interrupt.rs`, `death.rs` ? | `interrupt.rs`, `process.rs` | `main/interrupt.rs`, `guard.rs` ? |
| 9. time of a case | `forked.rs`, `frame.rs`, `zygote.rs`, `hand.rs` ? | `worker.rs`, `frame.rs`, `run.rs` ? | `case.rs`, `frame.rs`, `main.rs` ? |
| 10. six more readings | `zygote.rs`, `order.rs` ? | `outcome.rs` | `main/outcome.rs` |
| 11. four cases at a time | `hand.rs`, `zygote.rs`, `limit.rs` ? | `run.rs`, `process.rs` ? | `main.rs`, `zygote.rs`, `guard.rs` ? |
| 12. empty stdin | `fork.rs` | `process.rs` | `frame.rs` |

Why each `?`:

- 2: Y and M do not say whether the outcome reads each fault by its kind. In F, `facts.rs` says it.
- 3: F and M do not say which file waits for a process.
- 5: a case that is killed cannot remove its own directory, and no tree says who cleans up after it.
- 6: in M two files read or replay one expectation.
- 8: F and M do not say whether the handler ends each process, or ends the runner and lets the other process end the rest.
- 9: no tree says who measures the time, or whether the outcome holds it.
- 10: F does not say who decides on a further reading.
- 11: no tree says whether the wait and the time limit already serve more than one case.
