# The blind rating of the lines that refuse a default on a test with cases, and a case with the inputs of an earlier case. Never merge.

Three raters, each in a fresh context, scored the two forms of both lines beside pytest and oxitest.
Both forms are the form with no default, on the same runner and the same ports. They differ only in the words of two refusals.
In the form "nested", each refusal sits under its test, says the change, and counts each case it stops as refused.
In the form "flat", each refusal is one line in the style of `main`, `<file>::<test> project error: [<name>] <words>`, and counts as a project error.
Each rater seeded three breaches in each version, let two pass, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
The spec puts criterion 8 first. Seeds 1 and 2 give the line of a default, and seed 3 the line of a copied case.

| criterion | line | pytest | oxitest | nested | flat |
|---|---|--:|--:|--:|--:|
| **8. what the line tells** | a default | 3.00 (3 · 3 · 3) | 1.33 (2 · 1 · 1) | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| **8. what the line tells** | a copied case | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 9. letting a breach pass | a default | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) |
| 9. letting a breach pass | a copied case | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |

On criterion 8, "nested" holds the top mean on both lines. Each rater scored it one above "flat" on both.
On criterion 9, "nested" is at or above "flat". Rater 3 scored the line of a default apart, 4 to 3, because the warning of "flat" names no case.

## The seeds

A ✓ marks a line that [`ratings/redteam.txt`](ratings/redteam.txt) shows: each seed, before any rater ran, in a fresh copy of rater 1's versions ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/seed.py`](ratings/seed.py)). Neither pytest nor oxitest lets a case leave out a fixture, so the red team did not seed 1 there, and each rater wrote its own nearest seed.

| the seed | pytest | oxitest | nested | flat |
|---|---|---|---|---|
| 1. `writer` gets a default, and one case leaves it out | the nearest seed, a default that no case names, fails 5 cases on shared output, and names no default (3 of 3) | silent, or 5 failures that name no default (3 of 3) | `drop the default of writer, …; give writer=use(writer) in format_no_field (line 43)`, `so none of its 6 case(s) runs` ✓ | `…::test_format project error: [default-with-cases] the parameter writer has a default, and each case of a test names each input` ✓ |
| 2. `path` gets the default `"/create"` | a collection error names the test and `path`, and stops every file, exit 2 ✓ | `32 passed`, exit 0 ✓ | `drop the default of path, = '/create'` ✓ | `the parameter path has a default, …` ✓ |
| 3. a copy of the case that posts to `/create` | `33 passed`, exit 0 ✓ | `33 passed`, exit 0 ✓ | `[same-inputs] login_required_create_again gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it` ✓ | `…::test_login_required project error: [same-inputs] the case login_required_create_again at line 94 gives the inputs of the case login_required_create at line 93` ✓ |

Each rater let a breach of each check pass in both forms with `# purba: suppress[<name>] <reason>`, which `FORM.md` gives. Each run exited 0, and printed `⚠ suppressed [<name>] …` with the reason (3 of 3). In pytest and oxitest, `xfail` was the nearest thing (3 of 3). In pytest it covers every case of the test (3 of 3).

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **nested**
  - strong: one run gives the exact edit, the case and its line (3 of 3)
  - strong: the count says how many cases did not run, `6 refused` (3 of 3)
  - weak: under a suppression, the warning still says the fix, "drop the default…" or "remove it" (3 of 3)
  - weak: a suppression covers every case of the test, so a second copy passes under the reason of the first (3 of 3)
- **flat**
  - strong: one line for each breach, with the `file::test` of the test (raters 1 and 3)
  - strong: the line of a copied case names both cases and both lines (3 of 3)
  - weak: the line of a default names no case (3 of 3), so the fix of seed 1 took a second run (raters 1 and 2)
  - weak: the line leaves the change implicit (3 of 3)
  - weak: the cases of a refused test leave the count, `26 cases … 1 project error` (3 of 3)
  - weak: a suppression covers every case of the test, as in "nested" (3 of 3)
- **pytest**
  - strong: the line of seed 2 names the test and the parameter (3 of 3)
  - weak: seed 2 stops the whole run, seed 3 passes in silence, and seed 1 shows only its symptoms (3 of 3)
  - weak: `xfail` hides every failure of the test (3 of 3)
- **oxitest**
  - strong: a failure shows its case and the message of its assert (3 of 3)
  - weak: no line names a default or a copied case, and seeds 2 and 3 exit 0 (3 of 3)
  - weak: `xfail` is strict by default, exits 1 with no word why, and the report does not show its reason (3 of 3)

## Faults of this runner and this kit, not of a form

- **No line of a breach says that its check can be suppressed, or how** (3 of 3). The rating of the names of the checks of fixtures found the same.
- **A suppression with a blank line before the `def` is ignored in silence** (rater 3). The reading of a suppression stops at the first line that is no comment ([`../run.py` L600](../run.py)).
- **The line of a suppression that suppresses nothing prints after the last test of the file** (rater 2). It is printed after every test ([`../run.py` L3400](../run.py)).
- **Each form's `cases.py` shows its switch,** `LINES = "nested"` or `LINES = "flat"`, and `run.py` holds the words of both (3 of 3 raters saw it). No rater named a form as new.

## How it ran

| what | where |
|---|---|
| the forms | `run.py` of this folder's parent at this commit; the rules and the `cases.py` of each form come from [`rules/derive.py`](rules/derive.py): [`rules/FORM_nested.md`](rules/FORM_nested.md), [`rules/FORM_flat.md`](rules/FORM_flat.md) |
| the runner change | the two checks and the switch of their words ([`../runs/probes-1467.txt`](../runs/probes-1467.txt)); the reading of a suppression comes from `proto/1461-check-names` at `6b502469` |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2; pyright 1.1.414 and ty 1.4.0 through `uvx` |
| the ports | those of the 1457 rating: [`../rating-1457/benchmark/pytest/`](../rating-1457/benchmark/pytest), [`../rating-1457/benchmark/oxitest/`](../rating-1457/benchmark/oxitest), and [`../rating-1457/benchmark/none/`](../rating-1457/benchmark/none) for both forms; each passes 32, under this runner too |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the red team | [`ratings/redteam.sh`](ratings/redteam.sh) and [`ratings/seed.py`](ratings/seed.py), before the raters, in fresh copies of rater 1's versions ([`ratings/redteam.txt`](ratings/redteam.txt)) |
