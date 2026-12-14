# The blind rating of the words that tell a tester where a suppression goes. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner and the same ported test files: loguru's `test_add_option_format.py` and `test_activation.py`, from [`../rating-1526/benchmark`](../rating-1526/benchmark).
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms), from the version that the rating of where a line tells how to suppress a check picked, [`../rating-1541/forms/under`](../rating-1541/forms/under).
The versions differ only in the words that say where the suppression goes; each `FORM.md` is the same.
In each version, a `# purba: suppress[…]` above no test refuses its file, as on `main`.
Each rater seeded a case that gives its inputs by position, whose test carries a decorator, and a test with no decorator that leaves a file in the tree, then let each seed run with a reason and counted the runs, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The lines are those of [`ratings/seeds.txt`](ratings/seeds.txt). Seed 1's test has its decorator on line 160 and its `def` on line 161; seed 2's test has its `def` on line 159.

| version | the words at seed 1 | the words at seed 2 |
|---|---|---|
| its-def | `a test can suppress it above its def: # purba: suppress[value-by-position] <reason>` | `… above its def: # purba: suppress[file-left-in-tree] <reason>` |
| line-n | `a test can suppress it above line 160: # purba: suppress[value-by-position] <reason>` | `… above line 159: # purba: suppress[file-left-in-tree] <reason>` |
| first-decorator | `a test can suppress it above its first decorator: # purba: suppress[value-by-position] <reason>` | `… above its def: # purba: suppress[file-left-in-tree] <reason>` |

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | its-def | line-n | first-decorator |
|---|--:|--:|--:|--:|--:|
| **9, letting a test run on purpose** | 1.33 (1 · 1 · 2) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

The runs that each rater counted, the first run of the seed included:

| seed | its-def | line-n | first-decorator |
|---|--:|--:|--:|
| 1, the test has a decorator | 3 · 3 · 3 | 2 · 2 · 2 | 2 · 2 · 2 |
| 2, the test has none | 2 · 2 · 2 | 2 · 2 · 2 | 2 · 2 · 2 |

Each rater found that the three versions differ only in the line of `run.py` that writes the words (3 of 3).
So each rater knew which change it scored.
"above its def" could score 5 only where a rater put the comment above the decorator from those words.
At seed 1, each rater first put it between the decorator and the `def` (3 of 3), and scored the version 3.

## The strong and the weak points of each version

A ✓ marks a claim that [`ratings/seeds.txt`](ratings/seeds.txt) or [`ratings/redteam.txt`](ratings/redteam.txt) confirms in fresh copies of the ports.

**its-def:**

- Strong: right for the test with no decorator (3 of 3).
- Weak: wrong for a test with a decorator (3 of 3), and each test of the ports has one (raters 1 and 2). A comment between the decorator and the `def` refuses the file, and the run drops the 33 cases of `test_activation.py` (3 of 3) ✓.
- Weak: the words disagree with `FORM.md`, which says "above its first decorator" (rater 2).

**line-n:**

- Strong: an exact line to go to, and each rater put both comments right at the first try (3 of 3).
- Weak: the number is right only for the file as it was, and goes stale after an edit above it (3 of 3, unprobed). It does not say why the line is 160 and not the `def` (rater 1).
- Weak: the block of seed 1 holds three numbers: the case at 176, the test's header at 161, and the words at 160 (rater 2).

**first-decorator:**

- Strong: right with and without a decorator (3 of 3). It uses the words of `FORM.md`, and holds when lines shift (rater 3).
- Weak: the tester finds the decorator, and the test's header names the line of the `def`, 161 (3 of 3).

**Each version:** the suppression covers each case of the test, and sits about 16 lines above the case it is for. Only the reason links the two (3 of 3).

**pytest:** it prints nothing for either seed, and a tester has no place for a reason that it reads (3 of 3). The nearest change to seed 1, a swap of the fixture's `params`, only reorders the cases (raters 1 and 3).

**oxitest:** it has no check for a value by position or a file left in the tree (3 of 3). It refuses seed 2 for its assert with no message, and its only switch is `strict` for the whole project (3 of 3). In `abort` mode, one assert stops the whole run (raters 1 and 2).

## Faults that come from main, not from a version

- The fault of a comment between the decorator and the `def` reads `line 161 suppresses above no test` ✓. It does not say where the comment goes (3 of 3). These are `main`'s words, [`purba_comment.rs` L444 at `78a647e0`](https://github.com/kalonji-tools/purba/blob/78a647e0/crates/selection/src/purba_comment.rs#L444).
- `FORM.md` says "directly above the `def` of a test or above its first decorator", which reads as allowing a comment between the decorator and the `def` (rater 3). [The record of a suppression, L48 at `78a647e0`](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48), has the same words.

## Faults of the runner, not of a version

- A file left in the tree fails its case (`✗`), though the case's own check holds (rater 1), and a value by position refuses its case (`!`) (rater 2).
- The file fires again on a rerun, though it already exists with the same content (raters 2 and 3).

## The files

- Each rater's scores: [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md).
- The exact prompt: [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md). The blind folders: [`ratings/build_blind.sh`](ratings/build_blind.sh).
