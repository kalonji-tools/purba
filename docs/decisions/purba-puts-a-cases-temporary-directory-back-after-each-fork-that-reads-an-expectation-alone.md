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
| read alone by a fork, a file in `tempfile`'s folder that both expectations write by its name gives `failed` with the readings 2 and 3, and one that only the second writes gives `readings-differ` | [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830) |
| read alone by a replay, the second test gives `readings-differ` too, since the replay runs after the case and meets its file | the same |
| read alone by a fork, a `bytearray` that both expectations write gives `readings-differ` | [the probe of the question](https://github.com/kalonji-tools/purba/issues/1621) |
| a temporary directory for each case changes neither test, since the case and its forks share it | a judgement of [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830), which ran with no directory for each case |
| each case gets a temporary directory of its own, that `TMPDIR` and `tempfile` point to, and `73040e1a` has no code of it | [the record of a stock's undo, L119 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119); `git grep -n -i -E 'TMPDIR\|tempdir\|temporary-directory' 73040e1a -- 'crates/*/src/*'` finds nothing |
| among the events that name the folder, a Python audit hook gets an `open` event for a write by Python, and no `open` event for a write by `sqlite3` or by a child process | [`audit.py` of the spec](https://github.com/kalonji-tools/purba/issues/1622#issuecomment-7882840298) |
| after `chdir` into a directory, a `rename` of that directory, and a copy at its old path, `getcwd()` gives the new path, and a relative path reads the directory that moved | [the probe of a working directory](https://github.com/kalonji-tools/purba/pull/1642#issuecomment-7884485320), rows `move` |
| after `chdir` into a folder of a directory, a removal of each entry of the directory, and a copy into it, `getcwd()` raises `FileNotFoundError`; after a `chdir` back to the old path, a relative path reads the copy | the same, rows `in_place` and `in_place_then_chdir` |
| `temporary-directory-left` sits in the tier where a suppression turns a breach into a warning, and the test runs; a check whose suppression would let an outcome stand on what purba did not check is never suppressed; a check has no name when purba cannot call the test, or build a case of it | [the record of a suppression, L54-L57 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54-L57) |
| a reading that changed a stock is a project error in place of the outcome | [the record of a stock's undo, L151 at `73040e1a`](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L151) |
| for each later expectation, a replay costs about 8 ms more than a fork that reads it alone, and runs the act again | [the probe of the descriptor rule, 4](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852) |

## Considered Options

- **The fork ends before it opens a file to write, and the case reads each later expectation by replay.** A hook of Python's audit events sees an `open` by Python. It sees no `open` for a write of `sqlite3` or of a child process. Each later expectation then costs a replay. A replay meets a file outside its own temporary directory after the case wrote it, and can get a false `readings-differ` there.
- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code.
- **After each fork, move the directory aside, and put a copy at its path.** A working directory inside the directory moves with it. So a case whose working directory sits inside its temporary directory reads the fork's write by a relative path. The directory that moves aside is one more to remove after each fork.
- **Empty the directory, copy the first copy back into it, and do not change the working directory.** A working directory in a folder of the directory is gone when execution empties the directory. Its `getcwd()` raises `FileNotFoundError`, and a relative path finds nothing.
- **Keep each folder that the first copy holds, and copy each file back.** A descriptor of a folder stays. A folder that a fork removes comes back new, and a working directory in it is gone. No probe measured either.
- **A case whose working directory is in a folder of its directory reads each later expectation by replay.** Each later expectation then costs a replay.
- **A put-back that fails gives `temporary-directory-left`.** A suppression of that name turns the breach into a warning. The case then keeps the outcome that it read after the fork.
- **A put-back that fails is a project error with no name.** The record of a suppression keeps that for a test that purba cannot call, or a case that it cannot build.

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
- **A link in the directory stays a link, and execution does not follow it.**
- **A case whose directory execution cannot copy reads each later expectation by [replay](../../CONTEXT.md#replay)**, as a case whose list of mappings execution cannot read does.
- **A put-back that fails is a project error in place of the outcome, under a name of its own that no suppression reaches.** A put-back fails when execution cannot empty the directory, fill it again, or change the working directory back. The readings in order would then read a directory other than the one that the act left. So the case gets no outcome, as a case whose reading changed a stock gets none. Execution forks no more for the case. [A blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) picks the name before the build.
- **A case that reads its later expectations by replay forks none, so execution copies no directory.**

| the test | read alone by a fork | read alone by a fork, with the directory put back |
|---|---|---|
| a file in the case's temporary directory, written by its name, both expectations write | `failed`, readings 2 and 3 | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| the same file, only the second expectation writes | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |

**Downside:**

- **Each fork costs a copy of the directory.** Execution copies a large file that the act wrote once before the first fork, and again after each fork. No probe measured the copy.
- **A file that a fork writes outside the case's temporary directory still reaches the reading in order.** In the tree, the walk after the case finds it as `file-left-in-tree`. Elsewhere, nothing sees it.
- **A path that the module builds from `tempfile` as the zygote loads it points outside the case's directory.**
- **A descriptor of a folder in the directory, held across the first expectation, reaches a removed folder after each put-back.** No probe measured it.
- **No probe ran the rule, and no probe read a file in the temporary directory of a case.** The column of the directory put back is unmeasured. The column of a fork rests on a file in `/tmp`, which the case and its forks share too.

## Confirmation

No check runs it yet.
The design in depth of execution builds it, with the temporary directory of each case.
`mise run test:wheel` will check each row of the table.

[A reading that writes a file by its name fails a right test](https://github.com/kalonji-tools/purba/issues/1622) decided the rule.
