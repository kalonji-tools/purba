# A prototype of the temporary directory of a case, and a blind rating of its two lines

The issue is [#1788](https://github.com/kalonji-tools/purba/issues/1788). This branch starts at `5e9e9722`, and is never merged.

## The prototype

[`crates/execution/src/worker/directory.rs`](../../crates/execution/src/worker/directory.rs) holds the directory. purba makes one for each process of a case, and removes it once that process ended. The process of the case points `TMPDIR` and `tempfile` at it, and puts it back after each fork that reads an expectation alone.

| variable | what it picks |
|---|---|
| `PURBA_PROTO_LEFT` | the words of `[temporary-directory-left]` |
| `PURBA_PROTO_BACK` | the name and the words of a put-back that fails |
| `PURBA_PROTO_LOCKS` | when it is set, a folder that only a reading locked stands for one that another user owns, so the put-back fails there |

## The rating

Three raters, each in a fresh context, score each line on criterion 8, "what the line tells".

| form | the line after a case whose directory purba cannot remove |
|---|---|
| `cannot-remove` | `[temporary-directory-left] purba cannot remove the temporary directory of the case, <directory>: vault/key: Permission denied` |
| `the-case-left` | `[temporary-directory-left] the case left vault/key in its temporary directory <directory>, and purba cannot remove it: Permission denied` |
| `way-out` | the same, and then `; let the test make it removable before it ends` |

| form | the line in place of the outcome, when the put-back fails |
|---|---|
| `not-put-back` | `[temporary-directory-not-put-back] purba cannot put the case's temporary directory back after it read <expectation> alone: html/page: Permission denied` |
| `changed-in-reading` | `[temporary-directory-changed-in-reading] <expectation> changed the case's temporary directory as purba read it alone, and purba cannot put html/page back: Permission denied` |
| `reading-not-undone` | `[reading-not-undone] purba read <expectation> alone, and cannot undo what that did to html/page in the case's temporary directory: Permission denied; change it in the act` |

pytest 9.2.0 and oxitest 4.0.0, with `--serial`, stand beside them. Each rater gets the words and the names in other pairs.

| file | what happens in it |
|---|---|
| `test_vault.py` | the act locks a folder that holds a file |
| `test_export.py` | the act runs a container that leaves a folder of root |
| `test_report.py` | the second expectation runs that container, so both lines print |
| `test_ledger.py` | the same inside a `with` that removes the folder, so only the line of the put-back prints |
| `test_mine.py` | two tests that the rater writes |

## The files

`blind.sh` builds the folders and draws the letters, which `KEY.txt` holds. `RATER_PROMPT.md` is the prompt. `bin/docker` is the stand-in for the container. `screens.sh` prints each screen of purba into `screens/`. `means.sh` reads `ratings/`. Each ran on Linux with CPython 3.14.4.

## The scores

`means.sh` prints these means. The three raters gave each form the same score on each file, though each of them saw the words and the names in other pairs.

| what stays | vault | export | report | mine |
|---|---|---|---|---|
| `way-out` | 4 | 3 | 3 | 4 |
| `the-case-left` | 3 | 3 | 3 | 3 |
| `cannot-remove` | 2 | 2 | 2 | 2 |
| pytest, oxitest | 1 | 1 | 1 | 1 |

| a put-back that fails | report | ledger | mine |
|---|---|---|---|
| `reading-not-undone` | 4 | 4 | 4 |
| `changed-in-reading` | 3 | 3 | 3 |
| `not-put-back` | 2 | 2 | 2 |
| pytest, oxitest | 1 | 1 | 1 |

All three raters report these faults in the forms that lead:

- `way-out` names the file that stays, and the lock is on its folder. A `chmod` on the file changed nothing.
- `way-out` says "before it ends". A line after the last assert blocks the test with `[assert-before-expectation]`, so the change has to come before the asserts.
- `way-out` asks to make the file removable, which a user cannot do to a file of root. Removing it through the container worked.
- The name `[reading-not-undone]` tells little without its sentence. The sentence of `changed-in-reading` states the cause more clearly, and has no next step.

## The limits

- The raters are one model, and the contexts they start in hold notes on purba. The screens name their runner.
- `bin/docker` leaves files that the user of the test can still unlock. The prompt tells the raters to treat them as files of root.
- No rater ran a suite of a real project, and the kit has no port of loguru.
- Nothing ran on macOS.

`ratings/` holds each report word for word, and `own-seeds/` holds each rater's notes and own tests.

## The second round

The faults above led to two rewritten lines. Three fresh raters scored them beside the two leaders, with pytest and oxitest. [`round-2/`](round-2) holds the prompt, the letters, the reports, and each rater's notes and own tests.

| form | the line |
|---|---|
| `fix-in-the-act` | the words of `the-case-left`, and then `; remove it in the act, or unlock its folder there`. It says `unlock it there` when what stays is itself the locked folder. |
| `cause-and-step` | the name and the words of `changed-in-reading`, and then `; make that change in the act` |

`means.sh round-2` prints these means. pytest and oxitest have 1 everywhere.

| what stays | vault | export | report | mine |
|---|---|---|---|---|
| `fix-in-the-act` | 4.33 | 3.33 | 3.33 | 4.00 |
| `way-out` | 3.33 | 2.67 | 2.67 | 3.00 |

| a put-back that fails | report | ledger | mine |
|---|---|---|---|
| `cause-and-step` | 4.00 | 4.00 | 4.00 |
| `reading-not-undone` | 3.33 | 3.33 | 3.33 |

No rater gave a rewritten line a lower score than its leader on any file. These faults stay in the rewritten lines:

- `fix-in-the-act` gives two steps, and each cause needs the other one. A user cannot unlock a folder of root, and cannot remove a file from a locked folder. The line does not say who owns the file.
- `fix-in-the-act` names one entry, also when more of them stay.
- `cause-and-step` says "cannot put html/page back", which sounds as if the file was there before the reading.
- The name `temporary-directory-changed-in-reading` says more than the error. A reading may change the directory, as long as purba can undo it.

The limits of the first round hold here too.
