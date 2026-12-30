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
