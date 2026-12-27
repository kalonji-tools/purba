## Findings

The rating is on [`proto/1848-task-return-words` at `9e79d1c6`](https://github.com/kalonji-tools/purba/tree/9e79d1c6/proto/1848), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/9e79d1c6/proto/1848/README.md) holds the whole report. Three raters, each in a fresh context, scored four versions of cashews' `test_add_prefix.py` at 7.6.0 on criterion 8, "what the line tells", for three seeds. The two purba versions run one port, and differ only in the words of the line of a task that the test left, which the runner cancels as the test returns:

- **A**, the words as rated: `tests/cashews/test_add_prefix.py:92 started a task of warm, which was pending at the end of the case and is cancelled`, a wheel of `73502334`.
- **B**, words of the test's return: `tests/cashews/test_add_prefix.py:92 started a task of warm, which was pending when the test returned and is cancelled`, a wheel of `aa8a7f92`.

The line of a task that the runner cancels after the undo of the stocks, such as a fixture's, says "at the end of the case" in both.

**A round compares only with itself.**

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/9e79d1c6/proto/1848/ratings/means.txt)). A mean leaves out a "no fault".

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2. a test starts `cache.set` in a task, and never awaits it | 1.00 (no fault · 1 · 1) | 1.00 (no fault · 1 · 1) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 3. a fixture inits a cashews `Memory` and never closes it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

On seeds 1 and 2, each rater scored B one point above A. On seed 3, where A and B print the same line, each rater gave both the same score.

### Strong and weak points

- **pytest.** Weak: each seed passes and exits 0, with no line about a task (3 of 3).
- **oxitest.** Strong: it counts a task left pending, in a box `leaked 1 task(s) (cancelled)` (3 of 3). Weak: the box names no test, task or line, and each run exits 0; seed 2 gets no box (3 of 3).
- **A.** Strong: each line names the case, the line that started the task, and the coroutine, and the run exits 4 (3 of 3). Weak: for a task of the test, "at the end of the case" does not say when the runner cancelled it; one phrase serves a task of the test and a task of a fixture, so it does not tell them apart (3 of 3).
- **B.** Strong: what A has, and "when the test returned" says when the runner cancelled the task; its two phrases tell a task of the test from a task of a fixture (3 of 3). Weak: neither A nor B names the fixture or says what to change, and both name the task of seed 2 by cashews' class, `CommandsTagsWrapper.set` (3 of 3).

### Found, and not about a form of this rating

- **Under pytest and oxitest, the task of seed 2 runs during or after the undo of the fixture, and its write lands. Under purba, the runner cancels it as the test returns, before it runs** (3 of 3). Rater 1 scored pytest and oxitest "no fault" on seed 2 for that reason; raters 2 and 3 scored it 1, because the write lands after the test's checks.
- **A case prints `passed`, then `project error` on the next line** (3 of 3).
- **`FORM.md` names a flag `--seed N`, which purba refuses** (rater 3).
- **A probe of rater 1 gave `16 cases: 14 passed, 2 blocked; 4 project errors`, and no line marked a case as blocked.** Not reproduced.
