# Side by side, purba charges no case with a changed file

## Context and Problem Statement

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) charges a [case](../../CONTEXT.md#case) with each file that changed between the walk before it and the walk after it.
[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets several cases run while a file changes.
No title on `main` says which of them purba charges.
That is a judgement.

| fact | source |
|---|---|
| at N=4, the rule that charges each case that ran at the file's last change charged the writer and 3 tests that wrote nothing; for a write by a child process, it charged 4, 4 and 2 cases in three runs | [`issuecomment-8126278775.md` L15, L18, L25](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/issuecomment-8126278775.md) |
| an audit hook named a test that opened the file and wrote nothing, and nobody for a write by `sqlite3` or by a child process | [`issuecomment-8126278775.md` L16-L18, L40](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/issuecomment-8126278775.md) |
| in a tree of 59,816 files, 40 trivial tests at N=4 took 179 ms with no walk, 572 ms with one walk around the module and 8,224 ms with a walk after each case | [`issuecomment-8126278775.md` L47](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/issuecomment-8126278775.md) |
| a second run of the charged cases wrote the row again, so the file held 2 rows at N=4 and 1 row at N=1 | [`issuecomment-8089245929.md` L24](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/joint-prototype/issuecomment-8089245929.md) |
| in 1,437 runs at N=4, with the start of each case from the wall clock, a file's last change named the writer among the cases in 937, only other cases in 413 and nobody in 87; it named one case in 88 runs, and the wrong one in 59 of them | [`issuecomment-8164125036.md` L189-L221](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-decision/issuecomment-8164125036.md) |
| in the same runs, with each start one tick earlier, a file's last change named the writer among the cases in 1,424 and only other cases in 13; it named one case in 6 runs, and the writer each time | [`issuecomment-8164125036.md` L189-L221](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-decision/issuecomment-8164125036.md) |
| of 215,118 writes, none got a time from before a start that the clock of the files gave, and 151,476 got one from before the start that the wall clock gave | [`issuecomment-8164125036.md` L268](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-decision/issuecomment-8164125036.md) |
| on criterion 8, what the line tells, 5 best: a line that ends with `run with --cases-at-once 1` scored 3.33, 3.33 and 2.33 on three kinds of change, and one that adds `to see which test changed it` 4.00, 4.00 and 3.33; three raters of three said that the first can mean that the tests must not run together | [`issuecomment-8163997920.md` L13-L14, L29](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-line-rating/issuecomment-8163997920.md) |
| in a second round, the line that the person picked, which first says `put it back` or `delete it`, scored 4.00, 4.00, 3.33 and 4.00 on four kinds of change; a line with no such step, no module and no check scored 3.67, 3.67, 2.33 and 2.00, and pytest and oxitest 1.00 each; a score does not say which of the three moved it | [`issuecomment-8164083665.md` L28-L31, L45](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-line-rating/issuecomment-8164083665.md) |
| a second run with one case at a time named the test in 2 of 6 kinds of change, and in 6 of 6 once the folder was as before the first run | [`again.txt` L1-L18 at `07f285ae`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-run-probe/again.txt), [`put-back.txt` L1-L18 at `07f285ae`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-run-probe/put-back.txt) |
| one case at a time, where a test copied a file with `shutil.copy2` or set its time with `os.utime`, the file's `mtime` named nobody, and its `ctime` named that test | [`issuecomment-8161783424.md` L29, L148-L153](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-answers/issuecomment-8161783424.md) |
| with no time of a last change, one walk around the module named each of its 8 cases | [`issuecomment-8126278775.md` L31](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/issuecomment-8126278775.md) |

## Considered Options

- **purba charges each case that ran while the file changed.** At 4 cases at once, it charged the writer and 3 tests that wrote nothing. For a write by a child process, the count of charged tests changed from run to run.
- **purba runs each charged case again, alone, between two walks.** On the prototype, the second run of a test that appends a row to a file appended the row again. The file held 2 rows at N=4 and 1 row at N=1.
- **purba charges the case that ran alone at the file's last change.** With the clocks of the prototype, that was the wrong case in 59 of 88 runs.
- **An audit hook names the cases that opened the file.** It names a case that opened the file and wrote nothing, and sees no write by `sqlite3` or by a child process.
- **A walk after each case.** It made a run of 40 trivial tests in a tree of 59,816 files 46 times as long, and still charges no single case.
- **The line says `run with --cases-at-once 1` and no more.** Each of three raters said that it can mean that the tests must not run together.
- **The line does not say to put the file back.** Where a test makes a file only if the file is not there, the second run then names nobody.
- **The line of a removed file names each case between the two walks.** It can name each case of a module.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**Side by side, purba charges no case with a changed file.**
The time of a file's last change names the cases that ran then, and cannot tell which of them wrote the file.
With one case at a time, the walk names the case, so the line sends the tester to such a run.
No build lands the line yet, so a file that changes while cases run side by side gets none.

- **purba walks the tree before the first of the cases that run side by side starts, and after the last of them ends.** Each file that was made, changed or removed between the two walks is a project error of the module.
- **The line names the file, and the cases that ran at its last change, in the order of the tests:**

  ```text
  test_append.py project error: [file-changed-in-tree] written.txt changed while test_quiet_4, test_quiet_5, test_quiet_6, test_writer ran: put it back, then run with --cases-at-once 1 to see which test changed it
  test_make.py project error: [file-changed-in-tree] prices.json was made while test_quiet_4, test_quiet_5, test_quiet_6, test_price ran: delete it, then run with --cases-at-once 1 to see which test made it
  test_remove.py project error: [file-changed-in-tree] kept.txt was removed: put it back, then run with --cases-at-once 1 to see which test removed it
  ```

  The person picked these words after two blind ratings.
- **The line keeps this form when it names one case.** purba does not charge a case that ran alone only by chance.
- **A removed file has no time of a last change, so its line names no case.**
- **The line prints below the lines of the cases that ran side by side, and offers no suppression.** purba cannot say above which test a suppression goes.
- **purba reads the start of a case from the clock that stamps the files, and compares it with the `ctime` of the file.** A start from another clock can come after the time of a file that the case then wrote. `shutil.copy2` and `os.utime` set the `mtime`, and not the `ctime`. A case ends when its last replay ends.
- **purba walks before and after a case that it runs alone, and charges that case as it does when cases run one at a time.**
- **A test that a suppression of `file-changed-in-tree` sits above runs alone,** so its suppression applies as it does when cases run one at a time. A `suppress-module[file-changed-in-tree]` makes each test of its module run alone.

**Downside:**

- **The tester runs purba a second time to learn which test changed the file.**
- **A file that one case made and a later one removed gives no line.**
- **The replays of a case run on a file that the case left.** No walk sits between the case and its replays. So an expectation can read another value than it reads when cases run one at a time. No probe ran such a case.
- **The line can name cases when a process outside the run wrote the file.**
- **A module whose tests each suppress the check saves nothing when the count rises.**
- **The names of the cases carry no module of their own.** The line starts with the module.
- **No build of purba read a start from the clock that stamps the files.** A script tried it in plain Python on Linux. Nothing ran on macOS.

## Confirmation

`mise run test:wheel` checks in `tests/cases_at_once.bats` that a case under a suppression of `file-changed-in-tree` runs alone.
It checks there that purba charges no later case with a file that changed while cases ran side by side.
No command checks the line yet.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.
[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says what a walk records, which folders it passes by, and which case it charges when cases run one at a time.
[A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome), [cases run one at a time if a load leaves a process alive](cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md#decision-outcome) and [cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) name the other cases that purba runs alone.

These records name an exception that this record makes:

- [A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome)
- [The refusal of a check in the practice tier says where a test suppresses it](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#decision-outcome)
- [purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome)
- [A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome)
- [purba is always strict](purba-is-always-strict.md#decision-outcome)
- [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome)
- [A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome)

[Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806) decided this record.
[Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859) measured it.
[How do raters who know nothing of the design score the words for a file that changed or was removed, while cases ran side by side and one at a time?](https://github.com/kalonji-tools/purba/issues/1939) rated its lines.

## Evidence

- **[changed-file-decision](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-decision/).** The agent's spec on [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `c565c0bb`. The person agreed to it. It holds the answers of each round, and two probes with their scripts. `beside.py` ran on the wheel of `cb90301e`, and `clock.py` ran in plain Python, both on Linux with CPython 3.13.13.
- **[walk-prototype](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/).** The agent's findings on [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859), as they read on 2026-12-28. A mark at its top says that one claim in it is too wide. A prototype logs when each case starts and ends, and prints which cases each candidate charges.
- **[joint-prototype](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/joint-prototype/).** The agent's findings on [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812), as they read on 2026-12-28. Its prototype runs each charged case again.
- **[changed-file-line-rating](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-line-rating/).** The agent's findings of the first round and its resolution of [How do raters who know nothing of the design score the words for a file that changed or was removed, while cases ran side by side and one at a time?](https://github.com/kalonji-tools/purba/issues/1939), as they read on 2026-12-28. Three raters scored each round blind, beside pytest and oxitest. No build printed the lines of purba.
- **[second-run-probe](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-run-probe/).** Two scripts and their output, from the branch `proto/1939-tree-line-rating` at `07f285ae`. Each runs a module at N=4 and then with one case at a time, on the wheel of `cb90301e`, on Linux with CPython 3.13.13. `put-back.sh` puts the folder back between the two runs.
- **[walk-answers](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-answers/).** The agent's table of the answers on [Does purba walk the tree once around a module at N=1 too, and charge by a file's last change?](https://github.com/kalonji-tools/purba/issues/1860), with its probes, as it read on 2026-12-28. A mark at its top says that one claim in it is too wide. The probes ran on Linux with CPython 3.13.13, on a wheel of `cb90301e`.
