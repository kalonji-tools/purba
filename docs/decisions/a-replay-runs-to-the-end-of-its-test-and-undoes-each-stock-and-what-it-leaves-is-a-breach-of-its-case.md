# A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case

## Context and Problem Statement

In [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), the zygote forks a [replay](../../CONTEXT.md#replay) for each later expectation when a Python thread is alive at the first expectation.
It also forks them when the case holds a file descriptor that it opened, or a shared mapping that it made.
It forks them too when execution cannot copy the case's temporary directory, and no child of the case is alive.
[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says what purba builds, undoes and checks for a case.
No record says what a replay builds, undoes and checks, or how it ends.

| fact | source |
|---|---|
| on `main`, a replay ends at its reading: `REPLAYS` sends the verdict and ends the process by `_exit`, which runs no `with` exit and no `finally` | [`lib.rs` L421-L424](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/lib.rs#L421-L424), [`zygote.rs` L1074-L1090](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L1074-L1090), [L731-L735](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L731-L735) |
| an expectation is an assert at the end of the test's body, or at the end of the body of a `with` that comes just before such asserts, with only other expectations or tuple asserts after it, so only another expectation, a tuple assert or the exit of that `with` can follow a replay's reading | [`CONTEXT.md` L103](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md?plain=1#L103) |
| a replay reads only its own expectation, and passes by each other one | [`load.rs` L625-L640](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/assertion/src/load.rs#L625-L640), [L1015-L1025](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/assertion/src/load.rs#L1015-L1025) |
| on `main`, a replay whose reading reaches an assert ends there by `_exit`, and the case's own process records `assert-in-reading` and runs on | [`load.rs` L375-L398](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/assertion/src/load.rs#L375-L398) |
| purba asks for no replay of a case that has an error, and for no later replay after a replay that sends an error | [`order.rs` L151-L158](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/order.rs#L151-L158), [`zygote.rs` L462-L501](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L462-L501) |
| purba compares two readings of one expectation by their verdicts, holds, fails or raises, and not by the values that they read | [`order.rs` L293-L309](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/order.rs#L293-L309) |
| with the test's `with conn:` still open, a `restore` from a second connection of `sqlite3` raised `OperationalError('database is locked')`; after the `with` exit, the same `restore` left 0 rows | [issuecomment-7674168424.md L20, L49-L50](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/replay-undo-decision/issuecomment-7674168424.md) |
| `open(path, "x")` raises `FileExistsError` when the file exists | [issuecomment-7676564736.md L15-L16](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/replay-undo-record-probe/issuecomment-7676564736.md) |
| each breach after a case names that case, and not a later case | [the record of a stock's undo, L38](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L38) |
| purba takes the fingerprint of each stock before and after each reading | [the same, L89](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L89) |
| a stock left changed, a temporary directory that purba cannot remove, and a file left in the tree are each a project error of the case, which keeps its outcome | [the same, L121-L123](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L121-L123) |
| in the process of a case, Python unwinds the test first, so its `finally` runs, and fixtures then undoes each stock | [fixtures undoes only a stock, even after a first interrupt, L46-L49](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L46-L49) |
| a server that a case starts with `subprocess.Popen` outlives the run, and a later case cannot bind its port | [issuecomment-7671162121.md L3, L84](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/outliving-server-probe/issuecomment-7671162121.md) |
| a case with a suppressed check gets the outcome that it would get without that check | [a suppression is an outcome and not a switch, L59](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L59) |
| purba never shows `unknown`, the verdict of a strict check that cannot guarantee clean, as clean | [purba is always strict, L41](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-is-always-strict.md?plain=1#L41) |
| a project error that the test's step or a replay gave takes the case's line, in row 2 of the order of the kinds record | [a failure's kind is what the part that first sees it observes, L67](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L67) |
| a walk of a purba checkout with its build takes 269 ms to 387 ms | [the record of a stock's undo, L19](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L19) |
| `main` has no code of a stock, of a temporary directory for each case, of the walk of the tree, or of the check of a process left alive | `git grep -n -i -E 'stock\|checkpoint\|fingerprint\|Samples' 74bd5cb6 -- crates python` finds nothing; `git grep -n -i -E 'TMPDIR\|tempdir\|subreaper\|left-in-tree\|left-alive\|temporary-directory\|os\.walk\|walkdir' 74bd5cb6 -- crates python` finds only `CARGO_TARGET_TMPDIR` in tests |

## Considered Options

- **purba trusts the replay's undo.** A later case that reads the change fails, and its line names the later case, and not the case that changed the stock.
- **A replay reuses the case's temporary directory, which purba removes after the last replay.** The replay's act meets the files of the case. An `open(…, "x")` raises, and the case gets `not-repeatable`.
- **A replay writes into the `TMPDIR` of the run.** Its files stay there, and no walk sees them.
- **A replay ends at its reading, and purba walks the tree after each replay.** purba would charge the case with a file that the `with` exit removes, since that exit does not run in such a replay.
- **purba walks the tree after the case's process only.** A file that a replay leaves stays in the tree, and no line names it.
- **purba walks the tree once, after the last replay.** The replays run on a file that the case's process left.
- **purba does not see a process that a replay leaves alive, as on `main`.** The process outlives the run, and holds its port.
- **A replay ends by `_exit` after the undo and the check, with no join and no `atexit` function.** A cleanup that the test registers with `atexit` would not run, and the walk would charge its file to the case.
- **A replay whose reading reaches an assert ends there, as on `main`.** Its undo does not run, and no line names a stock that its act left changed.
- **A breach that a replay leaves takes the case's line, as a project error of a replay does on `main`.** The same breach after the case keeps the case's outcome.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, fixtures

**A [replay](../../CONTEXT.md#replay) runs to the end of its test and undoes each [stock](../../CONTEXT.md#stock), and what it leaves is a breach of its [case](../../CONTEXT.md#case).**
A breach in a replay names the case, as each breach after a case names that case, and not a later case.

```mermaid
sequenceDiagram
  participant purba
  participant tree as the tree where the run starts
  participant case as the case's process
  participant replay as a replay of a later expectation
  purba->>tree: walk 1, unless the walk after the previous case still holds
  purba->>case: a temporary directory of its own
  case->>case: build each stock, run the test, undo each stock
  case->>purba: the facts of the case
  purba->>case: remove its directory
  purba->>tree: walk 2
  Note right of tree: a file made, changed or removed is a breach of the case, and asks for no replay
  loop each expectation after the first
    purba->>replay: a temporary directory of its own
    replay->>replay: build each stock again, and run the act again
    replay->>replay: read its one expectation, pass by each other one, run the with exit
    replay->>replay: undo each stock, take the fingerprint after each restore
    replay->>replay: list each child left alive, join each thread, run atexit
    replay->>purba: what it read, and each breach
    purba->>replay: remove its directory
  end
  purba->>tree: walk 3
  Note right of tree: a file made, changed or removed is a breach of the case
```

- **A replay builds each stock again.** A replay is a fork of the zygote, so the values of the case's process are gone. It opens and marks each `Checkpoints` stock, samples each `Samples` stock, and runs the act of the test again. It takes a `Shared` stock that its case took, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **A replay reads its one expectation, passes by each other one, and runs to the end of its test.** So the `with` exit of the test runs before the undo, as in the case's process. A `restore` under a `with` that still holds the stock can wait, and raise. A replay that finds the cause of two readings that differ can also read the expectations before its own, as [a test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) says.
- **A replay whose reading reaches an assert runs on to the end of its test.** It records `assert-in-reading`, as the case's own process does, so its undo and its checks still run.
- **A replay ends the way the case's process ends.** Fixtures restores each `Checkpoints` stock and discards each `Samples` stock. Execution then lists each child of the replay's process. The replay joins each thread that is not a daemon, runs its `atexit` functions, and ends.
- **purba takes the fingerprint of each `Samples` and each `Checkpoints` stock before and after the replay's reading, as it does for each reading.** A reading of a replay that changed a stock is a breach of the case.
- **purba compares the fingerprint after the replay's `restore` with the one that it took as the replay opened the stock.** Two that differ are a `stock-left-changed` breach of the case, which keeps its outcome. purba blocks each later case that takes the stock.
- **Each replay gets a temporary directory of its own.** `TMPDIR` and `tempfile` point to it. purba removes the directory of the case before the first replay, and the directory of each replay as that replay ends. A directory that purba cannot remove is a `temporary-directory-left` breach of the case. When it is the directory of the case, purba asks for no replay.
- **A child that the replay's process leaves alive is a `process-left-alive` breach of the case.** purba ends it, as it ends each child that the case's process leaves.
- **purba walks the tree after the case's process, and after the last replay.** [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says which walk is the one before the case. A file that the case's process made, changed or removed is a `file-changed-in-tree` breach of the case, and purba asks for no replay. A file that a replay made, changed or removed is a `file-changed-in-tree` breach of the case too. Side by side, neither holds: no walk sits between the case and its replays, as [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) says.
- **A case gets at most one line for a process left alive, one for a temporary directory that stays, and one for a changed file.** When the case has the line of a kind, a replay that leaves the same kind adds none. A case can get several lines for its tasks. [purba cancels and names each task that an async case leaves, and the case keeps its outcome](purba-cancels-and-names-each-task-that-an-async-case-leaves-and-the-case-keeps-its-outcome.md#decision-outcome) says when a replay adds none.
- **A suppressed breach asks for each replay.** A case with a suppressed check gets the outcome that it would get without that check. purba never shows `unknown` as clean.
- **The line of a breach in a replay names the case and the expectation that the replay read.** With one case at a time, only the walk after the last replay sees a file that a replay left. So its line names the case alone. When [each test loads its module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome), purba walks after each replay, so the line names the expectation. [A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome) gives its layout.
- **purba asks for no replay of a case whose own undo left a stock changed.** Its breach is an error of the case. A replay would open the changed stock, and its reading could differ from the reading in order for that reason alone.
- **A changed stock, a temporary directory or a process that a replay leaves asks for no later replay, as an error of a replay does.** Each stays a breach of the case, which keeps its outcome, as after the case.

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds when the zygote forks a replay.
[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds what purba builds, undoes and checks for a case.
[purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) holds `process-left-alive`.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) gives the case its line, and its order 2 leaves out what a replay leaves.

**Downside:**

- **Each replay runs the act on the stock again.** It adds an open, a mark, a `restore` and their fingerprints.
- **A case whose undo left a stock changed reads its later expectations in order only.**
- **A case whose process left its temporary directory reads its later expectations in order only.** With one case at a time, so does a case whose process made, changed or removed a file in the tree.
- **Under a suppression, or when cases run side by side, the replays run on the file that the case left.**
- **After a replay that leaves a changed stock, a temporary directory or a process, purba reads each later expectation in order only.**
- **A replay runs the rest of its test, its `with` exit, the join of each thread that is not a daemon, and its `atexit` functions.** Past its reading, it takes as long as the case's process. So a case with a slow thread waits for it again in each replay, as [cost.txt L2-L3](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/cost.txt) shows. A module of quick tests shows no clear change, in [cost.txt L4-L5](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/cost.txt).
- **purba makes and removes a temporary directory for each replay.**
- **A replay waits until its time limit for a thread that ends only after a reading that the replay passes by.** In [screens.txt L1-L7](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/screens.txt), a thread puts three values in a queue that holds one value, and each expectation takes one value out. The replay takes out only one, so the thread never ends. The case is then `timed out`, as [at its time limit, purba asks a case to stop](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says.
- **A raise after the reading of a replay gives no line.** The replay passes by each other expectation. So a cleanup that asks what each of them did can raise in the replay alone, as in [screens.txt L9-L13](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/screens.txt).
- **A replay that ends its own process after its reading counts as one that raised.** An `os._exit` in the exit of a `with` does that. When only the replay reaches it, the case gets `[readings-differ]`, as in [screens.txt L15-L20](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/screens.txt), or `[not-repeatable]`.
- **What a replay leaves gets no line when its case already has a line of that kind.** It shows in a later run, after the tester mended the first one.
- **With one case at a time, purba walks the tree once more for a case with replays.** When [each test loads its module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome), purba walks after the load of each replay, and after its end. Otherwise the load of the next replay would hide what the replay before it changed.
- **With one case at a time, the later replays run on a file that only a replay leaves.** Only the walk after the last replay sees it, so the line cannot say which replay left it. When [each test loads its module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome), the line names the expectation of the first replay that left it.

## Confirmation

`mise run test:wheel` checks in `tests/stock.bats` that a replay builds each stock again, undoes each, and takes the fingerprint after each `restore`.
It checks that a case whose undo left a stock changed gets no replay.
It checks that a stock that a replay leaves changed blocks each later case of the stock.
It checks that purba then asks for no later replay.
It checks both for the undo after a build that stops in a replay.

`mise run test:wheel` checks in `tests/shared_stock.bats` that a replay takes the `Shared` stock of its case.
It checks there that no later replay follows a case or a replay that changed the stock.

`mise run test:wheel` checks in `tests/stock_reading.bats` that a stock that changed in the reading of a replay is a breach of the case.

`mise run test:wheel` checks in `tests/temporary_directory.bats` that each replay gets a temporary directory of its own.
It checks that after a directory that purba cannot remove, purba asks for no replay, unless the test suppresses the breach.

`mise run test:wheel` checks in `tests/replay_to_the_end.bats` that a replay runs the exit of each `with` of its test, joins its threads and runs its `atexit` functions.
It checks there the line of a process, a file and a directory that only a replay leaves.
It checks there that a case gets one line of a process, also when the case and a replay each leave a process.
It checks there that purba also walks the tree after an extra run, and after a replay that leaves a process alive.

## Evidence

- **[to-the-end-probe](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/to-the-end-probe/).** The agent's probe of a replay that runs to the end of its test, on 2026-12-31. `probe.sh` runs three modules on the wheel of `3a1841b9`. `cost.sh` times two modules on that wheel, and on the wheel of `main` at `b751dbd9`. Both ran on CPython 3.14.4 on Linux.
- **[replay-undo-decision](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/replay-undo-decision/).** The agent's resolution of [Does fixtures undo each stock after a replay, and check the undo?](https://github.com/kalonji-tools/purba/issues/1498), as it read on 2026-12-13. Its probe runs a `restore` from a second `sqlite3` connection, inside the test's `with conn:` and after its exit.
- **[replay-undo-record-probe](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/replay-undo-record-probe/).** The agent's probe on the pull request [docs(decisions): record what a replay undoes and checks](https://github.com/kalonji-tools/purba/pull/1513), as it read on 2026-12-13. It runs two scripts, each in an empty folder, on CPython 3.13.18 and SQLite 3.53.3 on Linux.
- **[outliving-server-probe](../evidence/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case/outliving-server-probe/).** The agent's probe on the pull request [docs(decisions): record that fixtures undoes only a stock](https://github.com/kalonji-tools/purba/pull/1496), as it read on 2026-12-13. It runs two cases on a wheel built from `3088186f`, then asks the kernel whether the server still lives.
