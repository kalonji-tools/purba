# A line beside an outcome travels whole

## Context and Problem Statement

A [case](../../CONTEXT.md#case) can get a line beside its [outcome](../../CONTEXT.md#outcome), as for a thread that raised or an undo that raised.
The process of the case finds the fault, and purba's process prints it.
[Each fact about a run is found once, by the part that sees it, and crosses as plain data](each-fact-is-found-once-by-the-part-that-sees-it.md#decision-outcome) says which part finds a fact.
No title on `main` says in what form such a line crosses.

| fact | source |
|---|---|
| a new fact of a case changes three jobs of execution: the code that gathers it, the frame and the outcome | [`issuecomment-8163126728.md` L61-L62](../evidence/a-line-beside-an-outcome-travels-whole/jobs-review/issuecomment-8163126728.md) |
| 4 of the 26 commits on the source of execution from `d4921d8d` to `dc065418` changed all three | [`issuecomment-8181019507.md` L335-L360](../evidence/a-line-beside-an-outcome-travels-whole/shape-decision/issuecomment-8181019507.md) |
| purba's process turns the error of an undo into the error of a thread, and records decide at least five more lines that nothing builds | [`issuecomment-8163126728.md` L72-L74](../evidence/a-line-beside-an-outcome-travels-whole/jobs-review/issuecomment-8163126728.md) |
| 9 of those 26 commits changed `frame.rs`, which wrote and read each frame by hand | [`issuecomment-8181019507.md` L335-L360](../evidence/a-line-beside-an-outcome-travels-whole/shape-decision/issuecomment-8181019507.md) |
| `frame.rs` holds 546 lines of code at `dc065418` | `git show dc065418:crates/execution/src/frame.rs`, piped into `awk '/#\[cfg\(test\)\]/{exit} !/^[[:space:]]*(\/\/\|$)/'` and `wc -l` |
| `postcard` writes the facts of a case that passed in 38 bytes, `rmp-serde` in 54 and `serde_json` in 290 | [`issuecomment-8187271532.md` L28](../evidence/a-line-beside-an-outcome-travels-whole/frame-bytes-spec/issuecomment-8187271532.md) |
| `postcard` had 930,030 downloads a day and `rmp-serde` 454,815, and the repository of `rmp-serde` had its last commit on 2025-12-23 | [`issuecomment-8187271532.md` L25-L26](../evidence/a-line-beside-an-outcome-travels-whole/frame-bytes-spec/issuecomment-8187271532.md) |
| one person publishes `postcard` | [`issuecomment-8187271532.md` L45](../evidence/a-line-beside-an-outcome-travels-whole/frame-bytes-spec/issuecomment-8187271532.md) |
| the newest version of `postcard` is a release candidate of 2.0 | [`postcard` 2.0.0-rc.5](https://docs.rs/crate/postcard/2.0.0-rc.5) |
| `postcard` does not return the bytes left after a message | [`from_bytes` of `postcard` 1.2.0](https://docs.rs/postcard/1.2.0/postcard/fn.from_bytes.html) |

## Considered Options

- **A field of the case's facts for each line.** A new fact changes three jobs. Records decide at least five more lines, and each one costs that change.
- **Execution writes and reads each frame by hand, as at `dc065418`.** An author then keeps the code of each frame in `frame.rs` by hand. About a third of the commits in the table changed that file.
- **`serde_json` writes the bytes of a frame.** It scored relief 2, and would join. The architect said: "I prefer not to use json for this section of the system". It writes more bytes than `postcard` does for the facts of a case that passed.
- **`rmp-serde` writes the bytes of a frame.** It scored relief 2, and would join. It had about half the downloads of `postcard`. Its repository had no commit after 2025-12-23.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**A line beside an outcome travels whole.**
The module that finds the fault gives the check, the words and the rows under the line. It also names the case or the module that the line charges.
One kind of frame carries each such line.

- **A line says whether it ends the replays.** The module that finds the fault knows whether purba can still trust a [replay](../../CONTEXT.md#replay) after it.
- **The module `outcome` reads such a line to apply a [suppression](../../CONTEXT.md#suppression), and to see whether it ends the replays.** So a new line changes the module that finds it, and the list of the checks that a suppression reaches.
- **`outcome` also drops a replay's line of a kind that its case already has.** [A replay runs to the end of its test](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) names each kind. `outcome` holds the list of their checks.
- **The error of a thread and the error of an undo are such lines too.**
- **serde derives the code that writes and reads a frame, and `postcard` writes its bytes.** `postcard` ignores the bytes left after a message, so `frame` refuses them.
- **An error crosses as its parts, and `Error` derives no serde.** So code that asks serde for an `Error` does not compile.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) names the modules.
[The outcome asks for the next reading](the-outcome-asks-for-the-next-reading.md#decision-outcome) holds the other rules that end the replays.
[A crate joins when its relief exceeds its pain](a-crate-joins-when-its-relief-exceeds-its-pain.md#decision-outcome) holds the rule for the crate.

**Downside:**

- **purba links two more crates, `postcard` and `cobs`.**
- **The types of assertion and of fixtures that a frame carries derive serde too.** They are `Verdict`, `Reads`, `Try`, `Swallowed`, `Changed`, `Want` and `Print`.
- **One person publishes `postcard`.** Only `frame` calls it.
- **The next version of `postcard`, 2.0, is a release candidate.**
- **`postcard` writes the kind of a message as [a number](https://postcard.jamesmunns.com/wire-format.html).** So a damaged frame can read as another message.

## Confirmation

`mise run test:rust` runs these tests in `crates/execution/src/frame.rs`:

- `each_message_reads_back_as_itself` writes each message as a frame, and reads it back as itself.
- `a_frame_that_holds_no_message_reads_as_an_internal_error` reads a frame with a byte left over, and other frames that hold no message.

It also runs these tests in `crates/execution/src/run.rs`:

- `a_line_says_itself_whether_purba_asks_for_a_replay_after_it` sends a line that ends the replays, and one that does not.
- `a_replay_keeps_what_each_line_charges_and_names_its_expectation_under_it` sends a line that charges the test, and one that charges the module.

No command refuses code that writes or reads a frame by hand, or an `Error` that derives serde. The reviewer looks for each.

No command refuses a second kind of frame for such a line. The reviewer looks for one.

`mise run test:rust` checks in `crates/execution/src/outcome.rs` that a suppression reaches a line beside the outcome.

[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided this record.
[serde derives how execution writes and reads each frame](https://github.com/kalonji-tools/purba/issues/1954) picked `postcard`.

## Evidence

- **[jobs-review](../evidence/a-line-beside-an-outcome-travels-whole/jobs-review/).** The agent's answer on [Where does each job of execution on `main` reach into another, and what has that cost?](https://github.com/kalonji-tools/purba/issues/1827), as it read on 2026-12-29. It reads the source at `c565c0bb`, the commits and the diffs of the prototypes. Nothing ran for it.
- **[shape-decision](../evidence/a-line-beside-an-outcome-travels-whole/shape-decision/).** The agent's spec on [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785), as it read on 2026-12-29. A script in it lists the commits, with the jobs that each one changed.
- **[frame-bytes-spec](../evidence/a-line-beside-an-outcome-travels-whole/frame-bytes-spec/).** The agent's spec on [serde derives how execution writes and reads each frame](https://github.com/kalonji-tools/purba/issues/1954), as it read on 2026-12-29. It measures three crates in a trial where serde derives each frame, on a clone of `e197d628`.
