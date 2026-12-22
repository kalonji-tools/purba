## Task

**Make execution count each error by its kind, give reporting three ways in, and let command's tests check only command's rules.**
Files: `crates/execution/src/lib.rs`, `crates/reporting/src/lib.rs`, `crates/command/src/lib.rs`, `crates/purba/src/lib.rs`, `crates/execution/tests/tally.rs`, `crates/execution/tests/run.rs`, `crates/execution/tests/panic.rs`, `crates/dispatch/tests/hand.rs`, `crates/command/tests/run.rs`, `crates/assertion/tests/load.rs`, `crates/parsing/tests/parse.rs`, `tests/fault.bats`, `tests/fault/test_probe.py`, `CONTEXT.md`, `LANDSCAPE.md`, `docs/decisions/reporting-renders-the-exit-code-and-command-returns-it.md`, `docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md`, `docs/decisions/a-module-that-binds-a-name-purba-adds-is-a-project-error.md`, `docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md`, two new records

**Done when**
- the Done when of [#747](https://github.com/kalonji-tools/purba/issues/747) holds;
- with the arm of `Tally` that counts an internal error removed, a test in `crates/execution/tests/tally.rs` fails;
- with the word `tests` of the count line changed in `crates/reporting/src/lib.rs`, every test in `crates/command/tests/run.rs` still passes.

## Agreed

The count and the kind of an error:
- Execution holds the whole rule that counts, internal errors included, as `reporting-renders-the-exit-code-and-command-returns-it.md` chose. Reporting picks no counter.
- `Error` says its kind through `error.kind()`, an `ErrorKind` of `Project` or `Internal { part }`. `part()` goes. Only execution builds an internal error.
- Execution gives a public way to build a project error from text. Command builds one for a test that selection refuses and for a module that does not parse.
- Reporting has three ways in, and `finish`: a test with its outcome or error, a module with its error, and a test blocked by its module. Its tests use them, and call the private `add` only for an outcome, which no part outside execution can build.
- The count notes a refused write. `exit_code` orders 125 before 3, and command returns that code with the write error. `_main` keeps 3 for an error before any report exists.
- `reporting-writes-each-line-as-dispatch-hands-it-the-test.md:33` is rewritten so that a refused write keeps a 125 the run met.
- A new record says that an error says its kind and that reporting takes three ways in.
- The arrow from command to execution in `LANDSCAPE.md` reads "a call to catch, and a project error".
- `CONTEXT.md` gains **Count** and **Kind**, with no `_Avoid_` line.
- [#747](https://github.com/kalonji-tools/purba/issues/747) rides along in the same pull request.

Command's tests:
- A command test checks a rule command owns: reading the arguments, the order of lines, what stops the run, what runs after a stop, and the exit code it returns. A new record says so.
- A command test that stays compares the test and the kind of each line, and the code. It pins no reason and no count line.
- The CPython errors of `:277` and `:298` move into `crates/assertion/tests/load.rs`. `:322` goes, and `a-module-that-binds-a-name-purba-adds-is-a-project-error.md:52` names `load.rs`.
- The three ruff messages of `:236` move into `crates/parsing/tests/parse.rs`. Command keeps one test of a module that does not parse, with a test and with none.
- `:350` and `:375` stay, as the only command tests of a module that did not load and of a test whose own error blocks it.

The commits of the count and the kind come before the commits of command's tests. The agent writes all the code.

## Facts

On `main` at `bc83b7a`:
- `Tally::add` counts any error as one blocked test and one project error (`crates/execution/src/lib.rs:326-337`). Reporting counts an internal error itself (`crates/reporting/src/lib.rs:120-126`), and picks the counter of a module (`:99-103`). Both came with [A panic inside a test stops only that test](https://github.com/kalonji-tools/purba/issues/729).
- `reporting-renders-the-exit-code-and-command-returns-it.md:23` says "a new kind and the rule that counts it change in one crate".
- Reporting has five ways in. `error` and `not_parsed` take any `Display`, and count it as a project error. Three places read `part()` as the kind: `crates/reporting/src/lib.rs:18-26`, `crates/dispatch/tests/hand.rs:33-38` and `crates/execution/tests/run.rs:294`.
- No test calls `Report::line`, `Report::not_loaded` or `Report::not_parsed`. Reporting's tests call its private `add` 7 times and `module` 2 times.
- The count line is pinned 13 times in reporting, and 24 times outside it: `crates/command/tests/run.rs` 8, `tests/fault.bats` 8, `tests/skeleton.bats` 4, `tests/kinds.bats` 4.
- `crates/assertion/tests/load.rs` holds no test of an error from `compile()`. The ruff messages at `crates/command/tests/run.rs:241`, `:246` and `:256` appear in no other file.
- No record requires a command test to compare the whole stdout.

## Out of scope

- The bats files, except a case for #747. Their records require a check on the installed wheel.
- An error from purba's own call while a module loads. [A test module named builtins.py replaces builtins, and purba's own load fails](https://github.com/kalonji-tools/purba/issues/662) holds the one known case.

Assisted-by: Claude:claude-opus-5-5

