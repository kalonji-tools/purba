# purba puts a case's temporary directory back after each fork that reads an expectation alone

## Context and Problem Statement

At the first expectation, the test's process forks once for each later expectation, to read that expectation alone, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says.
A fork shares the file system with the process that forked it.
So a fork that reads an expectation alone can write a file that the reading in order then reads.
A file that a reading writes by its name gives the case no descriptor and no shared mapping at the first expectation.
So neither [a case that holds a file descriptor it opened reads its later expectations by replay](a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md#decision-outcome) nor [a case that holds a shared mapping it made reads its later expectations by replay](a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md#decision-outcome) gives the case a replay.
Each case gets a temporary directory of its own, as [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says.

| fact | source |
|---|---|
| at the first expectation, the test's process forks once for each later expectation, one fork at a time, before any reading, and forks none when a Python thread is alive, or the case holds a file descriptor that it opened or a shared mapping that it made | [`load.rs` L859-L906 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L859-L906) |
| read alone by a fork, a file in `tempfile`'s folder that both expectations write by its name gives `failed` with the readings 2 and 3, and one that only the second writes gives `readings-differ` | [issuecomment-7841311830.md L5, L11-L12](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/shared-mmap-probes/issuecomment-7841311830.md) |
| read alone by a replay, the second test gives `readings-differ` too, since the replay runs after the case and meets its file | [issuecomment-7841311830.md L1, L5, L12, L15](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/shared-mmap-probes/issuecomment-7841311830.md) |
| read alone by a fork, a `bytearray` that both expectations write gives `readings-differ` | [issue-1621.md L33, L35-L180](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/shared-mmap-probes/issue-1621.md) |
| a temporary directory for each case changes neither test, since the case and its forks share it | a judgement of [issuecomment-7841311830.md L1, L17](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/shared-mmap-probes/issuecomment-7841311830.md), which ran with no directory for each case |
| each case gets a temporary directory of its own, that `TMPDIR` and `tempfile` point to, and `73040e1a` has no code of it | [the record of a stock's undo, L119 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119); `git grep -n -i -E 'TMPDIR\|tempdir\|temporary-directory' 73040e1a -- 'crates/*/src/*'` finds nothing |
| among the events that name the folder, a Python audit hook gets an `open` event for a write by Python, and no `open` event for a write by `sqlite3` or by a child process | [issuecomment-7882840298.md L214, L250-L254](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/file-by-name-spec/issuecomment-7882840298.md) |
| after `chdir` into a directory, a `rename` of that directory, and a copy at its old path, `getcwd()` gives the new path, and a relative path reads the directory that moved | [issuecomment-7884485320.md L9, L13-L14, L54-L56](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/working-directory-probe/issuecomment-7884485320.md), rows `move` |
| after `chdir` into a folder of a directory, a removal of each entry of the directory, and a copy into it, `getcwd()` raises `FileNotFoundError`; after a `chdir` back to the old path, a relative path reads the copy | [issuecomment-7884485320.md L9, L16, L20, L48-L51, L59-L61, L87-L90](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/working-directory-probe/issuecomment-7884485320.md), rows `in_place` and `in_place_then_chdir` |
| `temporary-directory-left` sits in the tier where a suppression turns a breach into a warning, and the test runs; a check whose suppression would let an outcome stand on what purba did not check is never suppressed; a check has no name when purba cannot call the test, or build a case of it | [the record of a suppression, L54-L57 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54-L57) |
| a reading that changed a stock is a project error in place of the outcome | [the record of a stock's undo, L151 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L151) |
| for each later expectation, a replay costs about 8 ms more than a fork that reads it alone, and runs the act again | [issuecomment-7836877852.md L24, L469-L475](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/open-file-probe/issuecomment-7836877852.md) |
| of the three lines of a put-back that fails, the raters gave `reading-not-undone` 4.00, `changed-in-reading` 3.00 and `not-put-back` 2.00 on each file | [means.txt L22-L36, from `means.sh` at `b8d944e9`](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/directory-lines-rating/means.txt#L22-L36), criterion 8 |
| the raters then gave `cause-and-step` 4.00 and `reading-not-undone` 3.33 on each file | [means-round-2.txt L18-L29, from `means.sh` at `b8d944e9`](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/directory-lines-rating/means-round-2.txt#L18-L29), criterion 8 |
| with two forks, a case that writes 1,000 files of 1 KB took 74 ms with no put-back and 141 ms with one; a case that writes one file of 200 MB took 656 ms and 862 ms | [cost.txt L4-L7](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/put-back-probe/cost.txt#L4-L7), the median of 11 runs |
| from the first copy on, a file has a new time of its last change; after a put-back, it also has a new time of its birth and a new inode number, and no extended attribute; a descriptor of a folder in the directory lists nothing | [kept.txt L11-L41, L52-L82](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/put-back-probe/kept.txt#L11-L41) |

## Considered Options

- **The fork ends before it opens a file to write, and the case reads each later expectation by replay.** A hook of Python's audit events sees an `open` by Python. It sees no `open` for a write of `sqlite3` or of a child process. Each later expectation then costs a replay. A replay meets a file outside its own temporary directory after the case wrote it, and the case can get `not-repeatable` there.
- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code.
- **After each fork, move the directory aside, and put a copy at its path.** A working directory inside the directory moves with it. So a case whose working directory sits inside its temporary directory reads the fork's write by a relative path. The directory that moves aside is one more to remove after each fork.
- **Empty the directory, copy the first copy back into it, and do not change the working directory.** A working directory in a folder of the directory is gone when execution empties the directory. Its `getcwd()` raises `FileNotFoundError`, and a relative path finds nothing.
- **Keep each folder that the first copy holds, and copy each file back.** A descriptor of a folder stays. A folder that a fork removes comes back new, and a working directory in it is gone. No probe measured either.
- **A case whose working directory is in a folder of its directory reads each later expectation by replay.** Each later expectation then costs a replay.
- **A put-back that fails gives `temporary-directory-left`.** A suppression of that name turns the breach into a warning. The case then keeps the outcome that it read after the fork.
- **A put-back that fails is a project error with no name.** The record of a suppression keeps that for a test that purba cannot call, or a case that it cannot build.
- **`[temporary-directory-not-put-back] purba cannot put the case's temporary directory back after it read <expectation> alone: <path>: <why>`.** The line says what purba could not do, and not what changed the directory.
- **`[reading-not-undone] purba read <expectation> alone, and cannot undo what that did to <path> in the case's temporary directory: <why>; change it in the act`.** All three raters found that the name tells little without its sentence.
- **A case with a live child reads each later expectation by replay.** [A replay does not run to the end of its test yet](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#confirmation). So a child that a `with` of the test would end outlives the run, and holds its port.
- **Execution empties the directory and unlocks no folder.** A case whose `with` locks a folder and unlocks it at its end then gets no outcome.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion

**After each fork that reads an expectation alone, execution puts the case's temporary directory back as it was before the first fork.**
A fork shares the file system with the process that forked it.
A fork that reads an expectation alone would write a file that the reading in order then reads.
The first copy, copied back into the directory, undoes each write of the fork in it.
It undoes a write by Python, by C code or by a child process that ended.

- **purba refuses no expectation for a file that it writes.** A reading that depends on the reading before it gets `readings-differ`, as a reading of a `bytearray` does.
- **Before the first fork, execution copies the directory beside it.** After each fork ends, execution empties the directory, and copies that first copy into it. Then execution changes the working directory back to its path before the fork. So the directory, and the path of the act's working directory, stay. Execution removes the first copy when it removes the directory.
- **A link in the directory stays a link, and execution does not follow it.** Nor does it follow a link that stands in the place of the directory.
- **Each entry keeps its user, its group, its mode, and the times of its last read and its last write.** Execution unlocks each folder that it empties, and the copy then locks it again.
- **A case whose directory execution cannot copy reads each later expectation by [replay](../../CONTEXT.md#replay), unless a child of the case is alive.** A case whose list of mappings execution cannot read reads them by replay too. Execution copies no file with a second name or a hole, and no pipe, socket or device. It copies nothing of another user, and nothing that it cannot read. The case also replays when execution cannot enter its working directory again.
- **A case with a live child gets no put-back.** The child can hold a file of the directory open, and a put-back removes each file.
- **A put-back that fails is a project error in place of the outcome, under `temporary-directory-changed-in-reading`, which no suppression reaches.** A put-back fails when execution cannot empty the directory, fill it again, or change the working directory back. The readings in order would then read a directory other than the one that the act left. So the case gets no outcome, as a case whose reading changed a stock gets none. Execution forks no more for the case. The line is `<file>::<name> project error: [temporary-directory-changed-in-reading] <expectation> changed the case's temporary directory as purba read it alone, and purba cannot put <path> back: <why>; make that change in the act`.
- **A case that reads its later expectations by replay forks none, so execution copies no directory.**

| the test | read alone by a fork | read alone by a fork, with the directory put back |
|---|---|---|
| a file in the case's temporary directory, written by its name, both expectations write | `failed`, readings 2 and 3 | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| the same file, only the second expectation writes | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |

**Downside:**

- **Each fork costs a copy of the directory.** Execution copies a large file that the act wrote once before the first fork, and again after each fork. With two forks, 1,000 files of 1 KB add about 70 ms, and one file of 200 MB adds about 200 ms.
- **A file that a fork writes outside the case's temporary directory still reaches the reading in order.** In the tree, the next walk finds it as `file-changed-in-tree`, unless it sits in a folder that the walk passes by. Elsewhere, only the fingerprint of a stock sees it.
- **Beside a live child, a file that a fork writes in the directory still reaches the reading in order.** So a wrong test can pass there. Where the child ends at about the first expectation, the outcome can differ between two runs.
- **A process that is no child of the case, such as a container, loses each file that it holds open in the directory.** So a right test that reads what such a process writes there fails.
- **A path that the module builds from `tempfile` as the zygote loads it points outside the case's directory.**
- **A descriptor of a folder in the directory, held across the first expectation, reaches a removed folder after each put-back.** So a right test that lists the folder by it fails.
- **The first copy gives each file a new time of its last change.** Execution reads the file, and then puts back the time of its last read.
- **A put-back also gives a file a new time of its birth, and can give it a new inode number.** On Linux, the file loses its extended attributes too. So a right test with two expectations can fail when one of them reads such a fact.

## Confirmation

`mise run test:wheel` checks in `tests/temporary_directory.bats` each row of the table, and what a put-back keeps.
It checks there which files ask for a replay, and the line of a put-back that fails.

[A reading that writes a file by its name fails a right test](https://github.com/kalonji-tools/purba/issues/1622) decided the rule.

## Evidence

- **[shared-mmap-probes](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/shared-mmap-probes/).** The agent's task [A reading that writes an anonymous shared mmap fails a right test](https://github.com/kalonji-tools/purba/issues/1621), and the agent's probe on it, as they read on 2026-12-18. The task runs a test on `main` at `42b56789` whose reading writes a shared `mmap`. The probe reads six tests alone by a fork and by a replay, on the wheel of that commit.
- **[file-by-name-spec](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/file-by-name-spec/).** The agent's spec on [A reading that writes a file by its name fails a right test](https://github.com/kalonji-tools/purba/issues/1622), as it read on 2026-12-20. Its `audit.py` lists the audit events that name a folder, when Python, `sqlite3` and a child process each write a file in it. A mark at its start says that four spec corrections replace part of it.
- **[working-directory-probe](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/working-directory-probe/).** The agent's probe on the pull request [docs(decisions): put the case's directory back after each fork](https://github.com/kalonji-tools/purba/pull/1642), as it read on 2026-12-20. It puts a working directory back in four ways after a fork, and reads `getcwd()` and two files after each, on CPython 3.12.14.
- **[open-file-probe](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/open-file-probe/).** The agent's probe on [Does purba refuse an open file, socket, pipe or mmap that two checks read?](https://github.com/kalonji-tools/purba/issues/1601), as it read on 2026-12-18. It forks and replays tests whose later expectations read an open file, a socket, a pipe or an `mmap`, on the wheel of `479c8f5d`.
- **[directory-lines-rating](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/directory-lines-rating/).** The report of two blind ratings of the lines of a temporary directory, as at `b8d944e9`, and the means of each. Three agents, each in a fresh context, scored three lines of a put-back that fails. Three others then scored the best of them beside a rewritten one. The report names the forms, the files and the limits.
- **[put-back-probe](../evidence/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone/put-back-probe/).** The agent's probe for the pull request [feat(execution): give each case a temporary directory of its own](https://github.com/kalonji-tools/purba/pull/2011), on CPython 3.14.4 on Linux. The wheel of `f328f799` puts nothing back, and the wheel of `937d462d` puts the directory back. Its `cost.sh` times a case with two later expectations on both wheels. Its `kept.sh` reads facts of a file and of a folder on both wheels, on tmpfs and on ext4, which `stat` calls `ext2/ext3`.
