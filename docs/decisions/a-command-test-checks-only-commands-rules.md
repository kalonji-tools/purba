# A command test checks only command's rules

## Context and Problem Statement

Command starts a run, and every other part takes part in it.
A test of command that compares the whole stdout also checks what reporting prints and what each other part finds.
A change to another part then edits the tests of command.

| fact | source |
|---|---|
| the count line is pinned 8 times in the tests of command | [`crates/command/tests/run.rs`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/command/tests/run.rs) |
| 6 of 16 tests of command check a rule of another part: CPython's errors, ruff's messages and the hook's name | [`crates/command/tests/run.rs`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/command/tests/run.rs) |
| no record requires a test of command to compare the whole stdout | [issue-748.md L43](../evidence/a-command-test-checks-only-commands-rules/error-count-task/issue-748.md) |

## Considered Options

- **A test of command compares the whole stdout.** A change to reporting's count line fails each test of command that pins it.

## Decision Outcome

**Reach:** `crates/command/tests/**`

**Area:** command

**A command test checks only command's rules.**
Each rule fails the tests of the part that owns it.

- **A test of command checks a rule that command owns.** Command owns these rules:
  - It reads the arguments and the `PURBA_*` variables.
  - It says whether purba starts again, and with which `PYTHONHASHSEED`.
  - It sets the order of the lines, and reporting writes them.
  - It stops the run at an invocation error.
  - It runs no test after a stop.
  - It stops the run, with no line and no count, at an interrupt before selection ends.
  - It returns the exit code.
  - It writes `.purba/failed.q` under the root when a case fails or raises, or a test is blocked. It also writes that file when a case or a test file has an error. It writes the seed of the run to `.purba/failed.seed`. It writes a `.gitignore` of `*` beside them.
  - It removes `.purba/failed.q` and `.purba/failed.seed` after a run with nothing to write.
  - It refuses a seed that the tester gives for `.purba/failed.q`, when `.purba/failed.seed` holds a seed, but not that one.
  - It ends the run with an invocation error, and no count, when it cannot write or remove `.purba/failed.q`.
  - It leaves `.purba/failed.q` unchanged after an interrupt, and after a stop before the tests. When the interrupted run read that file and prints its seed, command adds the seed to `.purba/failed.seed`, if that file exists.
- **A test of command checks the test and the kind of each line, and the exit code.** It pins no reason and no count line.
- **The tests of each other part check that part's rules.** `crates/assertion/tests/load.rs` checks CPython's errors at the load, and `crates/parsing/tests/parse.rs` checks ruff's messages.
- **`crates/command/tests/checks.rs` checks a rule of selection and execution.** Command alone reaches both, as [a concern's shared names may live in a part](a-concerns-shared-names-may-live-in-a-part.md#decision-outcome) asks.

**Downside:**

- **A test of command reads the kind of a line in reporting's words.** A change to those words still edits the tests of command.
- **No test of command sees a wrong reason or a wrong count.** Reporting's own tests, and the tests of each part that finds an error, must see it. `tests/*.bats` sees it on the installed wheel.

## Confirmation

`mise run test:rust` checks, through command, the order of the lines, what stops the run, what runs after a stop, and the exit code.
It checks the file of the failures too.
No check refuses a test of command that pins a reason or a count line.
A change of the word `tests` in reporting's count line fails no test of command.

## Evidence

- **[error-count-task](../evidence/a-command-test-checks-only-commands-rules/error-count-task/).** The agent's task [Execution counts each error by its kind, and command's tests check only command's rules](https://github.com/kalonji-tools/purba/issues/748), as it read on 2026-11-03. Its facts come from the code on `main` at `bc83b7a`, and its last fact comes from the records.
