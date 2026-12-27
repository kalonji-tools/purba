# The blind rating of the words of the test's return. Never merge.

Three raters, each in a fresh context, scored four versions of cashews' `test_add_prefix.py` at 7.6.0 on criterion 8, "what the line tells", for each of three seeds.
The two purba versions run one port, the port of [the rating of an async fixture](../1829/ports/candidate), and differ only in the words of the line of a task that the test left, which the runner cancels as the test returns:

- **A**, the words as rated in [the rating of the line of a task left](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/README.md): `tests/cashews/test_add_prefix.py:92 started a task of warm, which was pending at the end of the case and is cancelled`. A wheel of `73502334`.
- **B**, words of the test's return: `tests/cashews/test_add_prefix.py:92 started a task of warm, which was pending when the test returned and is cancelled`. A wheel of `aa8a7f92`.

The line of a task that the runner cancels after the undo of the stocks, such as a fixture's, says "at the end of the case" in both.
pytest with pytest-asyncio is the original, and oxitest 4.0.0 is a port.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score, rater 1 · rater 2 · rater 3 ([`ratings/means.sh`](ratings/means.sh), [`ratings/means.txt`](ratings/means.txt)).
A mean leaves out a "no fault".

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. a test starts a task that writes after 50 ms, and never awaits it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2. a test starts `cache.set` in a task, and never awaits it | 1.00 (no fault · 1 · 1) | 1.00 (no fault · 1 · 1) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 3. a fixture inits a cashews `Memory` and never closes it | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

On seeds 1 and 2, each rater scored B one point above A. On seed 3, where A and B print the same line, each rater gave both the same score.
oxitest refuses seed 1 as written, because its strict mode refuses a function at a module's top whose name has no `_`. Each rater scored oxitest on the nearest form it accepts: the helper nested in the test, or named with a leading `_` (3 of 3).

## Strong and weak points

- **pytest.** Weak: each seed passes and exits 0, with no line about a task (3 of 3).
- **oxitest.** Strong: it counts a task left pending, in a box `leaked 1 task(s) (cancelled)` (3 of 3). Weak: the box names no test, task or line, and each run exits 0 (3 of 3); seed 2 gets no box (3 of 3).
- **A.** Strong: each line names the case, the line that started the task, and the coroutine, and the run exits 4 (3 of 3). Weak: for a task of the test, "at the end of the case" does not say when the runner cancelled it, which was as the test returned (3 of 3; rater 1 on seed 2 alone); one phrase serves a task of the test and a task of a fixture, so it does not tell them apart (3 of 3).
- **B.** Strong: what A has, and "when the test returned" says when the runner cancelled the task (3 of 3); its two phrases tell a task of the test from a task of a fixture (3 of 3). Weak: neither A nor B names the fixture or says what to change (3 of 3), and both name the task of seed 2 by cashews' class, `CommandsTagsWrapper.set`, where the test wrote `cache.set` (3 of 3).

## Found, and not about a form of this rating

- **Under pytest and oxitest, the task of seed 2 runs during or after the undo of the fixture, and its write lands. Under purba, the runner cancels it as the test returns, before it runs** (3 of 3). Rater 1 scored pytest and oxitest "no fault" on seed 2 for that reason. Raters 2 and 3 scored it 1, because the write lands after the test's checks; rater 3 found that under oxitest it lands after the fixture closed the backend.
- **A case prints `passed`, then `project error` on the next line** (3 of 3). [The rating of the line of a task left](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/README.md) found the same.
- **`FORM.md` names a flag `--seed N`, which purba refuses** (rater 3). `purba --help` is an invocation error too (3 of 3), as [a run takes one query, and no flag, L40 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L40) decides.
- **A probe of rater 1 gave `16 cases: 14 passed, 2 blocked; 4 project errors`, and no line marked a case as blocked.** Not reproduced.

## How it ran

| what | where |
|---|---|
| the runner | purba: wheels of `73502334` (A) and `aa8a7f92` (B), each built in a fresh clone by [`../1829/ratings/build-wheel.sh`](../1829/ratings/build-wheel.sh), on `proto/693-stray-task`; oxitest: the wheel of `731c2b3f` that [the rating of an async fixture](../1829/ratings/build-oxitest.sh) built |
| the rules | [`rules/FORM_A.md`](rules/FORM_A.md) and [`rules/FORM_B.md`](rules/FORM_B.md): `FORM_B.md` of [the rating of the line of a task left](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/rules/FORM_B.md), whose section "Tasks left" now names the cancel as the test returns; the two differ in one example line |
| the ports | [`../1829/ports/`](../1829/ports): loguru's format file and cashews' file, ported for that rating; A and B run the same purba port |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-asyncio 1.5.0, loguru 0.8.0 and cashews 7.6.0, with each purba wheel in a venv of its own; the original and oxitest share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | in [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md); [`ratings/seedprobe.out`](ratings/seedprobe.out) shows each seed on A and B before the raters ran ([`ratings/seedprobe.sh`](ratings/seedprobe.sh)) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

Where the rating departs from the spec:

- **The seven criteria got no score.** A and B run the same port, as the spec says.
- **oxitest is scored on a form near seed 1,** because its strict mode refuses the seed as written. Each rater named the form it ran.
