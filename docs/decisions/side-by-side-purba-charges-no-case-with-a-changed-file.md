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
| with one line for each file, a case that made 500 files gave 500 project errors | [`each.txt` L20 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/folder-line-prototype/each.txt) |
| where eight cases in turn wrote one file, its last change named only the last of them, and the time when it was made named the one that made it and three cases beside it | [`folder.txt` L445-L458 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/folder-line-prototype/folder.txt) |
| on criterion 8, what the line tells, 5 best, on five files and the raters' own tests: one line for each folder scored 4.00, 4.00, 4.00, 4.00, 2.67 and 3.33; one for each kind of change 4.00, 4.00, 4.00, 2.00, 4.00 and 2.67; one for each set of cases 3.00, 3.00, 4.00, 2.00, 3.00 and 2.33; one for each file 2.00, 3.33, 3.00, 2.67, 2.67 and 2.33; pytest and oxitest 1.00 to 2.00 | [`means.txt` L2-L37 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-folder-line-rating/means.txt) |
| one line for each kind of change hid a folder of 14 files; two raters of three deleted only the files that it named, and the next run told them to put back files that they should delete | [`rater2.md` L29-L30 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-folder-line-rating/rater2.md), [`rater3.md` L18 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-folder-line-rating/rater3.md) |
| in `delete them`, one rater of three read that `them` can mean the tests | [`rater1.md` L46 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/first-folder-line-rating/rater1.md) |
| a case that appends a row to a file in the tree, and then reads it, passed at N=1 with one row in the file; at N=2 its replays read more rows, and it got a `not-repeatable` line too | [`replay.txt` L2-L19](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/replay-probe/replay.txt) |
| in 920 runs on macOS 26.7.3, the cases that the time of the file named held the writer each time | [`macos-folder.txt` L1, L484-L514 at `d281331e`](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/folder-line-prototype/macos-folder.txt) |

## Considered Options

- **purba charges each case that ran while the file changed.** At 4 cases at once, it charged the writer and 3 tests that wrote nothing. For a write by a child process, the count of charged tests changed from run to run.
- **purba runs each charged case again, alone, between two walks.** On the prototype, the second run of a test that appends a row to a file appended the row again. The file held 2 rows at N=4 and 1 row at N=1.
- **purba charges the case that ran alone at the file's last change.** With the clocks of the prototype, that was the wrong case in 59 of 88 runs.
- **An audit hook names the cases that opened the file.** It names a case that opened the file and wrote nothing, and sees no write by `sqlite3` or by a child process.
- **A walk after each case.** It made a run of 40 trivial tests in a tree of 59,816 files 46 times as long, and still charges no single case.
- **The line says `run with --cases-at-once 1` and no more.** Each of three raters said that it can mean that the tests must not run together.
- **The line does not say to put the file back.** Where a test makes a file only if the file is not there, the second run then names nobody.
- **The line of a removed file names each case between the two walks.** One removed file then names each case of a module that runs none alone.
- **One line for each file.** A case that made 500 files gave 500 project errors.
- **One line for the files of each set of cases, or for each kind of change.** Each can hide a folder behind `and 17 more` or `and 18 more`. With one line for each kind of change, two raters of three then deleted only the files that the line named.
- **The line of a made file names the cases that ran at its last change.** Where several cases write one file, that names the last writer, and not the case that made it.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**Side by side, purba charges no case with a changed file.**
The time of a file's last change names the cases that ran then, and cannot tell which of them wrote the file.
With one case at a time, the walk names the case, so the line sends the tester to such a run.

- **purba walks the tree before the first of the cases that run side by side starts, and after the last of them ends.** Each line for files that were made, changed or removed between the two walks is one project error of the module.
- **In each folder, the files that were made share one line, those that changed share another, and those that were removed share a third.** A folder that held no file before the cases ran shares one line with each folder below it. So does a folder that they emptied. The lines of changed and removed files come first, in the order of their paths. The lines of made files follow, in the order of their paths.
- **The line names at most three files, and then the cases that ran as they changed, in the order of the tests:**

  ```text
  test_append.py project error: [file-changed-in-tree] written.txt changed while test_quiet_4, test_quiet_5, test_quiet_6, test_writer ran: put it back, then run with --cases-at-once 1 to see which test changed it
  test_make.py project error: [file-changed-in-tree] prices.json was made while test_quiet_4, test_quiet_5, test_quiet_6, test_price ran: delete it, then run with --cases-at-once 1 to see which test made it
  test_remove.py project error: [file-changed-in-tree] kept.txt was removed: put it back, then run with --cases-at-once 1 to see which test removed it
  test_site.py project error: [file-changed-in-tree] site/a/index, site/a/style, site/b/index and 1 more in site/ were made while test_quiet_1, test_quiet_2, test_quiet_3, test_writer ran: delete the files, then run with --cases-at-once 1 to see which tests made them
  ```

  The person picked the words for one file after two blind ratings, and the line for each folder after two more.
- **The line of a made file names the cases that ran when the file was made.** A later case can write to a file that an earlier one made. A file that a case moved in can have a time at which no case ran. The line then names the cases that ran at its last change.
- **The line keeps this form when it names one case.** purba does not charge a case that ran alone only by chance.
- **A removed file has no time of a last change, so its line names no case.** A file whose time matches no case adds no case to its line.
- **The line prints below the lines of the cases that ran side by side, and offers no suppression.** purba cannot say above which test a suppression goes.
- **purba reads the start of a case from the clock that stamps the files.** It compares that start with the time when the file was made, or with its `ctime`. A start from another clock can come after the time of a file that the case then wrote. `shutil.copy2` and `os.utime` set the `mtime`, and not the `ctime`. A case ends when its last replay ends.
- **purba walks before and after a case that it runs alone, and charges that case as it does when cases run one at a time.** A case with no other one beside it, as between two cases that each take a stock, runs alone.
- **A test that a suppression of `file-changed-in-tree` sits above runs alone,** so its suppression applies as it does when cases run one at a time. A `suppress-module[file-changed-in-tree]` makes each test of its module run alone.

**Downside:**

- **The tester runs purba a second time to learn which test changed the file.** The `rerun` line of the run does not say to put the files back first.
- **The line can name cases that wrote nothing, and leaves out a case that only wrote to a made file later.** Where a later case replaces a whole file, the line names the cases that ran then.
- **A case that writes into eight folders that held files gives eight project errors.** The raters scored a test file with such a case. One line for each folder got 2.67 there, and one line for each kind of change got 4.00.
- **The line of a folder can name each case of the module.** Each file that was made or changed adds the cases that ran then.
- **A file in a folder that a case locks gets no line.** purba cannot read that folder.
- **A file that one case made and a later one removed gives no line.**
- **The replays of a case run on a file that the case left.** No walk sits between the case and its replays. So an expectation can read another value than it reads when cases run one at a time. The case can then get a `not-repeatable` line that it does not get at N=1.
- **The line can name cases when a process outside the run wrote the file.**
- **A module whose tests each suppress the check saves nothing when the count rises.**
- **The names of the cases carry no module of their own.** The line starts with the module.
- **No run measured a folder on a network drive, whose clock can differ.**

## Confirmation

`mise run test:wheel` checks in `tests/cases_at_once.bats` that a case under a suppression of `file-changed-in-tree` runs alone.
It checks there the line of each kind of change, which files share a line, and which cases it names.
It checks there that purba charges no later case with a file that changed while cases ran side by side.
It checks in `tests/interrupt.bats` that the line prints after one interrupt, and not after a second one.
`mise run test:rust` checks in `crates/execution/src/run/tree.rs` which folder stands for a file, and which cases a time names.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution.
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
[Side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/issues/1974) built it, and decided which files share a line.

## Evidence

- **[changed-file-decision](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-decision/).** The agent's spec on [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `c565c0bb`. The person agreed to it. It holds the answers of each round, and two probes with their scripts. `beside.py` ran on the wheel of `cb90301e`, and `clock.py` ran in plain Python, both on Linux with CPython 3.13.13.
- **[walk-prototype](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-prototype/).** The agent's findings on [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859), as they read on 2026-12-28. A mark at its top says that one claim in it is too wide. A prototype logs when each case starts and ends, and prints which cases each candidate charges.
- **[joint-prototype](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/joint-prototype/).** The agent's findings on [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812), as they read on 2026-12-28. Its prototype runs each charged case again.
- **[changed-file-line-rating](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/changed-file-line-rating/).** The agent's findings of the first round and its resolution of [How do raters who know nothing of the design score the words for a file that changed or was removed, while cases ran side by side and one at a time?](https://github.com/kalonji-tools/purba/issues/1939), as they read on 2026-12-28. Three raters scored each round blind, beside pytest and oxitest. No build printed the lines of purba.
- **[second-run-probe](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-run-probe/).** Two scripts and their output, from the branch `proto/1939-tree-line-rating` at `07f285ae`. Each runs a module at N=4 and then with one case at a time, on the wheel of `cb90301e`, on Linux with CPython 3.13.13. `put-back.sh` puts the folder back between the two runs.
- **[walk-answers](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/walk-answers/).** The agent's table of the answers on [Does purba walk the tree once around a module at N=1 too, and charge by a file's last change?](https://github.com/kalonji-tools/purba/issues/1860), with its probes, as it read on 2026-12-28. A mark at its top says that one claim in it is too wide. The probes ran on Linux with CPython 3.13.13, on a wheel of `cb90301e`.
- **[first-folder-line-rating](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/first-folder-line-rating/).** The first blind rating of which files share a line, from `proto/1974/rating/` on the branch `proto/1974-changed-beside` at `d281331e`. Three raters scored three shapes, pytest and oxitest. It holds the prompt, the key, the means and the three reports. The raters ran the wheel of `9b66e6cb`.
- **[second-folder-line-rating](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/second-folder-line-rating/).** The second one, from `proto/1974/rating/round-2/` at `d281331e`. Three other raters scored four shapes, pytest and oxitest, on five files that the agent wrote and a test of their own. The raters ran the wheel of `86367836`. The screens of both ratings print `purba`, so each is only partly blind.
- **[folder-line-prototype](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/folder-line-prototype/).** Files of `proto/1974/` on the same branch at `d281331e`. `README.md` names the command and the commit of each one, and the limits of both ratings. The runs on Linux took CPython 3.14.4. `macos-folder.txt` comes from a run of CI on macOS 26.7.3.
- **[replay-probe](../evidence/side-by-side-purba-charges-no-case-with-a-changed-file/replay-probe/).** A module whose first test appends a row to a file and leaves a thread alive, so that replays read its later expectation. `replay.txt` holds its run at N=1 and at N=2, on the wheel of `7b64cba0`, on Linux with CPython 3.14.4.
