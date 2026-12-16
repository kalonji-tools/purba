# The blind rating of the line of a stock's undo that raised, with Python's suggestion and the notes of its exception. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded four faults, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The versions differ only in the line of a `discard`, a `restore` or a fingerprint after `restore` that raised.
Each prints the frame of the raise on a line under it.
The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 3, `UsersDb.fingerprint` calls `db.excute(…)` after `restore` | seed 4, `restore` deletes from `user`, with a note |
|---|---|---|
| bare | `UsersDb.fingerprint raised AttributeError: 'sqlite3.Connection' object has no attribute 'excute' after restore`, and under it `raised in fingerprint() at tests/flaskr/test_blog.py:54` | `UsersDb.restore raised OperationalError: no such table: user`, and under it `raised in restore() at tests/flaskr/test_blog.py:48` |
| main | `… 'excute'. Did you mean: 'execute'? after restore`, and under it the frame of bare | the line of bare, and under it `restore deletes the rows that the case added to users`, then the frame |
| end | `… 'excute' after restore. Did you mean: 'execute'?`, and under it the frame of bare | the same as main |

Seeds 1 and 2 are `App.discard` that calls `os.unlik(…)`, and `UsersDb.restore` that calls `db.excute(…)`.
On them, main and end print the same line: the line of bare with `. Did you mean: 'unlink'?` or `. Did you mean: 'execute'?` at its end.
The runner of the prototype names itself "the runner", where `main` says "purba".

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
Each version and each original faulted on each seed.

| seed | pytest | oxitest | bare | main | end |
|---|--:|--:|--:|--:|--:|
| 1, a `discard` that calls `os.unlik` | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a `restore` that calls `db.excute` | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, a fingerprint after `restore` that calls `db.excute` | 5.00 (5 · 5 · 5) | 2.67 (2 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, a `restore` with a note that raised | 5.00 (5 · 5 · 5) | 2.33 (2 · 3 · 2) | 3.33 (3 · 4 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

pytest has no fingerprint, and oxitest's port has no cleanup of its own and no stock, so the raters ran their nearest code there: pytest on seed 3, oxitest on each seed (3 of 3).
Each rater found that the three versions differ only in `run.py` (3 of 3).
So each rater knew which change it scored.

## Strong and weak points

- **bare.** Strong: the line names the stock and the method, the type of the exception and the line of the raise, and the run exits 1 (3 of 3). Weak: it drops Python's suggestion and the note (3 of 3). On seed 4, the note was the only line that named the table `users` (raters 1 and 3).
- **main.** Strong: the suggestion and the note, each note on a line of its own above the frame (3 of 3). Weak: on seed 3, ` after restore` follows the question mark: `Did you mean: 'execute'? after restore` (3 of 3).
- **end.** Strong: the same as main (3 of 3). Weak: on seed 3, ` after restore` sits inside Python's text, before the suggestion, and can read as part of the exception's message (3 of 3).
- **The three versions.** Weak: the `⚠` line sits among long readings of the page, which print where a check holds (raters 1 and 3). The `⚠` line names no case of its own (rater 2). A `restore` that raised blocks no later case; only a fingerprint does (rater 3).
- **pytest.** Strong: the source, a caret at the call, the suggestion, the note and the line (3 of 3). Weak: seed 1 prints about 355 lines, and its summary cuts the message (3 of 3).
- **oxitest.** Weak: a teardown that raised leaves `32 passed` and exit 0; the line gives no type, no line, no suggestion and no note; seeds 2 and 3 print the same words (3 of 3).

main and end tie on each seed. Each rater named a weak point of each on seed 3, and scored both 5.

The pastes write `/tmp/users-<key>.db` whatever `TMPDIR` says (3 of 3). Each rater removed the files its runs made.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "python" of the rating of a line with the suggestion](../rating-1561/forms/python); the rules are its `FORM.md`; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| bare | `undo_raised` of that runner, with the frame on a line under it, as [the rating of the undo lines](../rating-1534) has it |
| main | bare, with Python's suggestion after the text of the exception and before ` after restore`, and each line of each note under the line, above the frame |
| end | main, with the suggestion after ` after restore` |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place; each passes 32 |
| the pastes | `PASTE_stock.py` and `PASTE_fixture.py` of [`../rating-1534/ratings/`](../rating-1534/ratings) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
