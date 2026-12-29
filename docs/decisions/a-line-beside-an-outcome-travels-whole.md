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
| 9 of those 26 commits changed `frame.rs`, which writes and reads each frame by hand | [`issuecomment-8181019507.md` L335-L360](../evidence/a-line-beside-an-outcome-travels-whole/shape-decision/issuecomment-8181019507.md) |
| `frame.rs` holds 546 lines of code at `dc065418` | `git show dc065418:crates/execution/src/frame.rs`, piped into `awk '/#\[cfg\(test\)\]/{exit} !/^[[:space:]]*(\/\/\|$)/'` and `wc -l` |

## Considered Options

- **A field of the case's facts for each line, as on `main`.** A new fact changes three jobs. Records decide at least five more lines, and each one costs that change.
- **Execution writes and reads each frame by hand, as on `main`.** An author then keeps the code of each frame in `frame.rs` by hand. About a third of the commits in the table changed that file.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**A line beside an outcome travels whole.**
The module that finds the fault gives the check, the words and the rows under the line. It also names the case or the module that the line charges.
One kind of frame carries each such line.

- **A line says whether it ends the replays.** The module that finds the fault knows whether purba can still trust a [replay](../../CONTEXT.md#replay) after it.
- **The module `outcome` reads such a line only to apply a [suppression](../../CONTEXT.md#suppression), and to see whether it ends the replays.** So a new line changes the module that finds it, and the list of the checks that a suppression reaches.
- **The error of a thread and the error of an undo are such lines too.** On `main`, purba's process turns the error of an undo into the error of a thread.
- **serde derives the code that writes and reads a frame.** The build picks the crate that writes the bytes of a frame, from the shortlist of `hand-outcome` in `.config/shortlists.toml`.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) names the modules.
[The outcome asks for the next reading](the-outcome-asks-for-the-next-reading.md#decision-outcome) holds the other rules that end the replays.
[A crate joins when its relief exceeds its pain](a-crate-joins-when-its-relief-exceeds-its-pain.md#decision-outcome) holds the rule for the crate.

**Downside:**

- **purba links one more crate.**
- **The types of assertion and of fixtures that a frame carries derive serde too.** They are `Verdict`, `Try`, `Swallowed` and `Changed`.

## Confirmation

No command checks it yet.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided this record.

## Evidence

- **[jobs-review](../evidence/a-line-beside-an-outcome-travels-whole/jobs-review/).** The agent's answer on [Where does each job of execution on `main` reach into another, and what has that cost?](https://github.com/kalonji-tools/purba/issues/1827), as it read on 2026-12-29. It reads the source at `c565c0bb`, the commits and the diffs of the prototypes. Nothing ran for it.
- **[shape-decision](../evidence/a-line-beside-an-outcome-travels-whole/shape-decision/).** The agent's spec on [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785), as it read on 2026-12-29. A script in it lists the commits, with the jobs that each one changed.
