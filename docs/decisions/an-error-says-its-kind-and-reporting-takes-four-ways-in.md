# An error says its kind, and reporting takes thirteen ways in

## Context and Problem Statement

An error that execution hands to reporting is a project error or an internal error.
[Reporting renders the exit code, and command returns it](reporting-renders-the-exit-code-and-command-returns-it.md#decision-outcome) puts the rule that counts in one crate.
On `main` at `bc83b7a`, reporting decoded the kind and counted an internal error itself.

| fact | source |
|---|---|
| `Tally::add` counts any error as one blocked test and one project error | [`execution`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/execution/src/lib.rs#L323-L337) |
| reporting counts an internal error itself, and picks the counter of a module | [`reporting`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/reporting/src/lib.rs#L99-L126) |
| reporting and the tests of dispatch and execution read `part()` as the kind | [`reporting`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/reporting/src/lib.rs#L17-L27), [`dispatch`'s tests](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/dispatch/tests/hand.rs#L32-L38), [`execution`'s tests](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/execution/tests/run.rs#L294) |
| reporting has five ways in, and no test calls three of them | [issue-748.md L36, L39-L40](../evidence/an-error-says-its-kind-and-reporting-takes-four-ways-in/error-kind-count-task/issue-748.md) |
| an outcome has a private field and no public constructor. Outside execution, only its `Deserialize` builds one | [`execution`](https://github.com/kalonji-tools/purba/blob/bc83b7a/crates/execution/src/lib.rs#L35-L50) |
| a test that an interrupt leaves unreached has no line, and the count names it | [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) |

## Considered Options

- **Reporting reads `part()` as the kind, picks the counter of an internal error, and takes five ways in.** The rule that counts lives in two crates.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** errors

**An error says its kind, and reporting takes thirteen ways in.**
A new kind and the rule that counts it change in `purba-errors` alone.

- **An error says its kind.** `error.kind()` gives `ErrorKind::Project`, or `ErrorKind::Internal` with the part that found it.
- **Any part builds a project error, through `Error::project`.**

  Selection builds one for a test or a case that it refuses. It builds one for a `case(…)` that names no test of its module, or that has no name of its own. It builds one for a fault of a module's `# purba:` comment, and for each unused suppression. It builds one for each registered tag that no test carries. It builds one for a folder that stage one cannot read, and for a function whose name is near `test`. It builds one for a folder or test file whose path no id can hold.

  Command builds one for a module that does not parse. It builds one for a `pyproject.toml` on the walk that is not TOML, or whose `tool.purba` is not a table. It builds one for a user's file or a system's file that is not TOML. It builds one for a value of one of the three files that a dial refuses, and for a key there that no dial owns.
- **Only execution and `catch` build an internal error.** Clippy refuses a call of `Error::internal` outside execution, as [an outcome and an error live in a crate that links no Python](an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md#decision-outcome) decides. `catch` builds one for a panic that crosses it.
- **The `Tally` of `purba-errors` counts each error by its kind.** Reporting picks no counter.
- **Reporting takes thirteen ways in.** `finish` or `finish_with_rerun` ends the report. The thirteen ways in are these:
  - `case` takes a test with its outcome or its error, each [notice](../../CONTEXT.md#notice) of the test, and each verdict that a suppression turned into a warning. It writes the line, then each notice, then each warning that selection judged, then each warning that execution judged. A notice and a warning count no test.
  - `show_hidden` takes the value of `passed-output`. Command calls it before the first line. It writes no line.
  - `wrote` takes what the last case wrote, and whether CPython itself wrote in it. Command calls it after each other line of that case. It writes the text, unless purba hides it. It counts nothing.
  - `load_wrote` takes what a load that passed wrote, or what the module's own process wrote as it ended. It also takes whether a line of the module stands above it, and whether the text shows when no line stands above it. It writes the text below `wrote:` in the first case, and alone in the second. It counts nothing.
  - `error` takes a test, a folder or a file of configuration, with its error. It counts no blocked test.
  - `error_beside` takes an error that blocks no test, with what its line names, such as a function whose name is near `test`, or a module. It also takes the id or the path that a rerun names for that error. It writes what `error` writes.
  - `stopped` takes a module that stopped before its tests ran, with its error, each thread's error, what the load wrote, and its tests. It writes the error once, then each thread's error, then the text, then each test as blocked.
  - `ended` takes a module whose process ended after one of its tests ran. It also takes the error of that end, a flag that says whether that test's line named it, and each test left. It writes the error once, unless that line named it, then each test as blocked by the end.
  - `blocked` takes a test, with words that name what blocks it, such as the case that left a [stock](../../CONTEXT.md#stock) that the test takes changed. It writes the test as blocked. Command also calls it for each case of a test with cases that keeps a default, after the error of that test.
  - `unreached` takes an [unreached test](../../CONTEXT.md#unreached-test). It writes no line.
  - `notice` takes a [notice](../../CONTEXT.md#notice) of the run. Command calls it before the first line. It writes the notice on its own line. It counts nothing.
  - `left_out` takes a system and the count of the files that its query under `[tool.purba.platform]` leaves out. Command calls it before the first line, after the notice. It writes one line. It counts nothing.
  - `rerun_typed` takes the command that the tester typed, with the seed of the run. The part command calls it when the run cannot write or remove `.purba/failed.q`. It writes that command, and the line that says what the seed repeats. It counts nothing.
- **Reporting's tests reach it through `finish`, `finish_with_rerun`, its private writers, and twelve of the thirteen ways in.** None of them calls `rerun_typed`. An outcome goes through the private `add`. An error, a notice of a case and a warning go through the private `line`, `noticed` and `warned`.

**Downside:**

- **Reporting keeps private ways in for its own tests.** `line`, which `case` calls, maps an outcome to its kind. Only command's tests run that map.

## Confirmation

`mise run test:rust` checks that a tally counts an error of each kind, for a test and for a module.
It checks that an error says its kind.
It checks that reporting prints a project error and an internal error through `line` and through `stopped`, and a project error through `error`.
It checks that `stopped` writes the module's error, then each thread's error, then each test as blocked, and counts the module's error once.

`mise run test:rust` also checks that `ended` writes the error once, unless the line of a case named it, then each test left as blocked.
It checks that `unreached` writes no line, and that the count names `unreached`.
It checks that `case` writes the line, then each notice, then each warning that selection judged, then each warning that execution judged.
It checks that `notice` writes the notice of the run on its own line.
It checks that the notice changes no count and no exit code.
It checks that `left_out` writes its line, and changes no count and no exit code.

`mise run test:rust` checks which text `wrote` and `load_wrote` write, and its form, in `crates/reporting/tests/wrote.rs`.

`mise run lint:wiring` checks that each part that uses `purba-errors` is a part that the line of errors names.
`mise run lint:rust` refuses a call of `Error::internal` outside execution.

## Evidence

- **[error-kind-count-task](../evidence/an-error-says-its-kind-and-reporting-takes-four-ways-in/error-kind-count-task/).** The agent's task [Execution counts each error by its kind, and command's tests check only command's rules](https://github.com/kalonji-tools/purba/issues/748), as it read on 2026-11-03. It names the files that change, and the checks that close it. Its facts on `main` at `bc83b7a` say that reporting has five ways in, and that no test calls three of them.
