# The blind rating of the names in brackets of six strict checks of stocks and files. Never merge.

Three raters, each in a fresh context, scored the form with each of its two sets of names, beside pytest and oxitest.
The two sets of names run one runner, `run.py` of this folder's parent, and the same ported test files.
The second set is that runner and `FORM.md`, rewritten by [`names.sed`](names.sed).
Each rater seeded six breaches in each version, and let one pass with a reason, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
Criterion 8 comes first.

| criterion | pytest | oxitest | picked names | weighed names |
|---|--:|--:|--:|--:|
| **8, what the line tells** | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.33 (5 · 4 · 4) | 4.33 (5 · 4 · 4) |
| 9, letting a breach pass | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

| the breach | picked | weighed |
|---|---|---|
| the fixture of a stock subclasses no `Fingerprints` | `stock-without-fingerprints` | `no-fingerprints` |
| a reading changed a stock | `stock-changed-in-reading` | `reading-changed-stock` |
| the fingerprint after `restore` differs from the first | `stock-left-changed` | `stock-not-restored` |
| a case sets a parameter of the fixture of a stock | `stock-parameter-set` | `stock-set-by-case` |
| the runner cannot remove the temporary directory of a case | `temporary-directory-left` | `directory-not-removed` |
| a case made or changed a file in the tree where the run starts | `file-left-in-tree` | `tree-changed` |

Each rater gave the two sets the same score, and judged the gap between them smaller than one point (3 of 3).

## The strong and the weak points of each set of names

A ✓ marks a claim that a fresh probe confirmed, in fresh copies of rater 3's work, each with a `TMPDIR` of its own ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**Picked:**

- Strong: three names keep their subject. `stock-without-fingerprints` says what lacks them, `temporary-directory-left` says which directory, and `file-left-in-tree` says what is left (rater 1 on two of the three, raters 2 and 3 on all three).
- Strong: in the test file, `suppress[file-left-in-tree]` tells a reader that the test leaves a file in the folder of the run (raters 1, 2 and 3).
- Weak: `[stock-parameter-set]` says "parameter", and the words after it say "input" (rater 3).

**Weighed:**

- Strong: `stock-not-restored` names the step that the line points at, `restore` (raters 1, 2 and 3).
- Strong: `stock-set-by-case` names what must change, the case (raters 1 and 3).
- Strong: `tree-changed` matches the trigger, "made or changed", more closely (raters 1 and 2).
- Weak: three names drop their subject: `no-fingerprints` (of what?), `directory-not-removed` (which directory?), `tree-changed` (which tree?) (raters 2 and 3; rater 1 on two of the three).
- Weak: in the test file, `suppress[tree-changed]` leans on its reason to say that a file is involved (raters 1 and 3).
- Weak: `stock-set-by-case` can read as "the case passed the stock itself" (rater 2).

**pytest and oxitest** printed `28 passed` and exited 0 under each of the six seeds ✓ (3 of 3), so neither has a breach to let pass (3 of 3).

## Faults of this runner and this kit, not of a name

No fresh probe checked these, unless marked.

- No line of a breach says that its check can be suppressed, or how. The comment is only in `FORM.md` (3 of 3).
- The words after `[stock-parameter-set]` say "a case cannot set it", though a test may suppress the check (raters 1 and 2).
- A stock left changed shows no difference between the two fingerprints (3 of 3), as in the 1438 rating.
- A stock left changed becomes the checkpoint of the next run, which then passes (3 of 3), as the porter of the 1438 rating found.
- pyright reads `use(DbmFile, name=…)` as a value of the wrong type, and not as the breach (3 of 3); ty does too (raters 1 and 3).
- A comment with no `purba:`, or with a blank line under it, is ignored with no hint (rater 2).
- The port's `restore` puts back every key, so seed 3 needed a narrowed `restore` first (3 of 3). Rater 3 made the dbm file of that seed by hand before its run, so its copy passes in a fresh `TMPDIR` ✓. [`../probes-1461/`](../probes-1461) shows the line of that breach in each set of names ([`../runs/probes-1461.txt`](../runs/probes-1461.txt)).
- oxitest keeps a `TempDir` that it cannot remove, with no line (3 of 3), though its docstring says that it deletes it (raters 2 and 3).
- `KEY.txt` gave the weighed set the letter Q for each rater. The draw was kept.

## How it ran

| what | where |
|---|---|
| the form | `run.py`, `cases.py` and `FORM.md` of this folder's parent at this commit; the weighed set is those files rewritten by [`names.sed`](names.sed) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, dogpile.cache at `dc9f4233`; pyright and ty through `uvx` |
| the originals and the ports | [`../rating-1438/benchmark/`](../rating-1438/benchmark): the names change no line of a port that passes, so the ports of the 1438 rating serve both sets; each passes 28 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`../probes-1461/check.sh`](../probes-1461/check.sh) before the raters; [`ratings/redteam.sh`](ratings/redteam.sh) after them |
