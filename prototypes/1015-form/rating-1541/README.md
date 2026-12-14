# The blind rating of where a line tells how a test can suppress a check. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions, beside pytest and oxitest.
The four versions run one runner and the same ported test files: loguru's `test_add_option_format.py` and `test_activation.py`, from [`../rating-1526/benchmark`](../rating-1526/benchmark).
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms), from the version that the rating of a value by position picked.
The versions differ only in where a line tells how a test can suppress a check; each `FORM.md` is the same.
Each rater seeded a case that gives its inputs by position, a test that leaves a file in the tree, and a case with no name, then let the first seed run with a reason, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The lines are those of seed 1 ([`ratings/seeds.txt`](ratings/seeds.txt)). A case with no name gets no words in any version, and neither does a suppressed check.

| version | where the words sit | the words at seed 1 |
|---|---|---|
| none | nowhere | |
| end | at the end of the line of the check, after `; ` | `…incomplete_frame_context=…; a test can suppress it above its def: # purba: suppress[value-by-position] <reason>` |
| under | on a line under the line of the check | `a test can suppress it above its def: # purba: suppress[value-by-position] <reason>` |
| once | one line under the count line of the run | `a test can suppress [value-by-position] above its def: # purba: suppress[<name>] <reason>` |

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
Criterion 9 comes first.

| criterion | pytest | oxitest | none | end | under | once |
|---|--:|--:|--:|--:|--:|--:|
| **9, letting a case run on purpose** | 2.33 (2 · 3 · 2) | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) |
| 8, what the line tells | 2.00 (2 · 2 · 2) | 1.67 (2 · 1 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

Each rater found that the four versions differ only in the lines that tell how to suppress a check, and named where each puts them (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed in fresh copies of the ports ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/seeds.txt`](ratings/seeds.txt)).

**none:**

- Strong: the cleanest lines. For the file left in the tree, the line offers no suppression (rater 1).
- Weak: no printed line says that a test can suppress the check, or how. Each rater wrote the comment from `FORM.md` (3 of 3).

**end:**

- Strong: the comment can be copied as it is, with the name of the check filled in (3 of 3).
- Weak: the line of seed 1 is 214 characters long ✓ (3 of 3; rater 1 counted 220). The six lines of seed 2 each carry the words (raters 1 and 2) ✓. One sentence mixes "name each" and "suppress" (rater 3).

**under:**

- Strong: the comment sits on its own line at the case, ready to copy, with the name filled in (3 of 3).
- Weak: each refused or failed case gets one more line, six for seed 2 (3 of 3) ✓.

**once:**

- Strong: the run prints the words once, and names only the checks that a test may suppress (3 of 3) ✓.
- Weak: the tester fills in `<name>`, and the line is far from the case and names no test (3 of 3). The count line is no longer the last line (raters 2 and 3) ✓.

**Each version with words:**

- "above its def" misleads: each test of the ports has a decorator, and the runner reads a suppression only above the first decorator (raters 1 and 3) ✓.
- For the file left in the tree, the words offer a suppression where the fix is to write the file under the case's temporary directory (raters 1 and 2).

**pytest:** a test lets a case fail with `xfail` on the case and a reason, but it expects a failure, and `-v` cuts the reason short (3 of 3). It says nothing of the file left in the tree (3 of 3).

**oxitest:** it says nothing of seed 1 or of the file left in the tree (3 of 3). A case with no name stops the collection of both files (3 of 3).

## Faults of the runner, not of a version

- A suppression between the decorator and the `def` (raters 1 and 3), or above the line of the case (raters 1 and 2), is ignored with no line ✓. `FORM.md` says "directly above the `def` … or above its first decorator".
- A file left in the tree counts as failed, not refused (rater 2). It fires again when the file already exists with the same content (rater 2).
- The `⚠ suppressed` line still says "name each: …" (raters 2 and 3).
- A refused case prints no `--seed` line, though `FORM.md` says it does (rater 3).
- The count line has no skipped count, as the notes of the port say (3 of 3).

## The files

- Each rater's scores: [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md).
- The exact prompt: [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md). The blind folders: [`ratings/build_blind.sh`](ratings/build_blind.sh).
