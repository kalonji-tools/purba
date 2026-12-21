# The blind rating of the layout of the lines of a breach: the case at the head of each line, a row that names the check of a replay, and a line for each process left alive. Never merge.

Three raters, each in a fresh context, scored the lines of a breach in each of four versions, beside pytest and oxitest.
The four versions run one runner, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded four faults, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The versions differ only in the layout of the line of a breach.
The lines are those of [`ratings/probe.txt`](ratings/probe.txt); a rater's own edit moves the line numbers and the pids.

| version | seed 1, a `restore` that raises in the replay of `test_update` | seed 3, two processes that each case leaves alive |
|---|---|---|
| main | `⚠ test_update project error: UsersDb.restore raised OperationalError: database is locked`, and under it `as the runner read assert post['title'] == 'updated' alone`, then `raised in restore() at tests/flaskr/test_blog.py:47` | a line for each process: `⚠ test_index project error: [process-left-alive] the case left a process alive (pid 94502: python -m http.server 0 --bind 127.0.0.1), which is ended` |
| indented | the lines of main, with no case name on the `⚠` line, which sits two spaces deeper, and the rows under it four spaces deeper | the lines of main, with no case name |
| tail | the line of main, with `, as the runner read assert post['title'] == 'updated' alone` at its end, and the frame under it | the lines of main |
| joined | the lines of main | a line for each case: `⚠ test_index project error: [process-left-alive] the case left 2 processes alive (pid 94621: python -m http.server 0 --bind 127.0.0.1; pid 94622: a fork of the case's process), which are ended` |

Seed 2, a replay of `test_create` that leaves a row, shows the differences of seed 1.
On seed 4, an `open` that raises in the replay of `test_update`, the case takes the line of that raise, `! test_update › inputs`, in each version; only tail puts the check that the replay read on that line.
The runner of the prototype names itself "the runner", where `main` says "purba".

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the raters who scored it, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)); "–" is a cell that a rater left with no score.

| seed | pytest | oxitest | main | indented | tail | joined |
|---|--:|--:|--:|--:|--:|--:|
| 1, a `restore` that raises in the replay of `test_update` | 5.00 (5 · 5 · 5) | 2.67 (2 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a replay of `test_create` that leaves a row | 1.00 (– · 1 · 1) | 1.00 (– · 1 · 1) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, two processes that each case leaves alive | 1.00 (– · 1 · 1) | 1.00 (– · 1 · 1) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 4, an `open` that raises in the replay of `test_update` | 5.00 (5 · 5 · 5) | 3.67 (3 · 4 · 4) | 4.33 (4 · 4 · 5) | 4.33 (4 · 4 · 5) | 4.33 (4 · 4 · 5) | 4.33 (4 · 4 · 5) |

In each rater's table, the four versions got the same score on each seed (3 of 3).
Each rater found that the four versions differ only in `run.py` (3 of 3).
So the layouts differ only in the strong and weak points below.

pytest and oxitest have no replay, so on seeds 1, 2 and 4 each rater ran its nearest fault there, in the only run of the case (3 of 3).
On seeds 2 and 3, pytest and oxitest printed nothing and exited 0, and each rater found the row or the processes still there (3 of 3).
Rater 1 marked those cells "no fault"; raters 2 and 3 scored them 1.

## Strong and weak points

- **The four versions.** Strong: on seeds 1, 2 and 4, the lines name the stock, the method, the exception, the line that raised, and the check that the replay read (3 of 3). On seed 2, the rows show the expected and the read fingerprints, and `test_update` is blocked with the reason (3 of 3). Weak: on seed 3, no line names the fixture that started the processes, and the worker shows only as "a fork of the case's process" (3 of 3); no line names the line that started them (raters 1 and 3). On seed 4, the count line says `1 refused · 1 project error` for one fault, the case's two held checks are gone, and the hint of the seed of `random` prints (3 of 3). The line is marked refused (`!`), and its text says "project error" (rater 2). The rows under `what` sit 21 spaces in, past the column of the label (rater 2). The line of seed 4 points at the test's `def` (rater 1), and the line of seed 2 at the `def` of `restore` (rater 3).
- **main.** Strong: readable lines of 106 characters (rater 1), with the case name on each `⚠` line (rater 3). Weak: a `grep ⚠` loses the check that the replay read (rater 1). On seed 3, 24 lines repeat, one for each process (raters 2 and 3).
- **indented.** Weak: no `⚠` line names its case (3 of 3). Under `test_login_required`, six lines cannot be tied to its three cases (rater 2). A `grep ⚠` gives neither the case nor the check (rater 1). On seed 3, the `⚠` line sits indented under `✓ test_create › count == 2`, though the processes have nothing to do with that check (rater 1).
- **tail.** Strong: the `⚠` line alone carries the case, the stock and the method, the exception and the check that the replay read, so a `grep ⚠` finds them all (rater 1). The line itself names the replay (rater 3), and reads well on seed 2 (rater 2). Weak: the line is about 150 characters long (raters 1 and 3), and wraps (rater 1). On seeds 1 and 4, the words follow the exception's message after a comma, and blur where the message ends (rater 2).
- **joined.** Strong: on seed 3, one line for each case, 12 lines and not 24 (3 of 3), and the count of project errors equals the number of cases (raters 1 and 3). Weak: it still names no fixture (3 of 3). The same run counts 24 project errors in the other three versions and 12 in this one (rater 1).
- **pytest.** Strong: on a raise in a fixture's setup or teardown, the source, the marked line, the type and the phase (3 of 3). Weak: silent on seeds 2 and 3, with exit 0; on seed 3 the run stalls about 60 s after its last line, and leaves 12 servers running (3 of 3).
- **oxitest.** Strong: it names the fixture and the test (3 of 3). Weak: no type and no line (3 of 3). A teardown that raises leaves `32 passed` and exit 0 (3 of 3). It is silent on seeds 2 and 3 (3 of 3). Its hint points to an exception "above" that it does not print (raters 1 and 3).

Each rater ended the servers that seed 3 left in pytest and oxitest (3 of 3).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "main" of the rating of the line of a stock's undo that raised](../rating-1575/forms/main); the rules are its `FORM.md`; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the replay | added to each version: once the case's process has ended, a process for each check after the first builds each input and stock again, runs the act again, reads only that check, runs to the end of the test, undoes each stock, takes the fingerprint after `restore`, and ends each process it left; it replaces the fork of the base that read a check alone, after the act, in the case's process |
| a process left alive | added to each version: the check of [the runner of the rating of the line of a process left alive](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2748-L2820), in the case's process and in each replay, with `project error:` before its words |
| a stock left changed | each version prints `main`'s words, as a project error of the case that keeps its verdict ([`tests/stock.bats` L44-L62](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/stock.bats#L44-L62)); the base failed the case, in words of its own |
| main | the `⚠` line starts with its case, `⚠ <case> project error: <reason>`, and its rows sit 7 spaces in; the first row under a line that a replay gives names the check that the replay read |
| indented | the `⚠` line of the base: no case name, and its rows 11 spaces in; the check that a replay read on the first row, as in main |
| tail | main, with the check that the replay read at the end of the line |
| joined | main, with the processes that a case leaves alive on one line, joined by "; " |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh), that of [the rating of the undo lines](../rating-1534)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place; each passes 32 |
| the pastes | `PASTE_stock.py` and `PASTE_fixture.py` of [`../rating-1534/ratings/`](../rating-1534/ratings) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version; [`ratings/probe.txt`](ratings/probe.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

A build that stops in a replay takes the line of its case, as on `main`.
The runner marks that line refused (`!`), as it marks a build that stops in the case, where `main` counts the case blocked.
A case with a project error gets no replay, so seed 3 gives no line of a replay.
