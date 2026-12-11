# The blind rating of a pipeline that sits in one module, and of the lines that refuse a case or a stage of another module. Never merge.

Three raters, each in a fresh context, scored both forms beside pytest and oxitest.
In the form "one", each stage that a test takes, and each case of a test, sits in the module of that test. The runner refuses a case of a test of another module under `[case-of-another-module]`, a case that takes a stage of another module under `[stage-of-another-module]`, and a case of a fixture with its hint and no bracket.
In the form "any", a test may take a stage of another module, as the 1015 form has it, and the runner prints the lines of the 1015 runner.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and two files of openfisca-survey-manager, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The scores

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the raters who scored it, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
A rater scored a seed n/a where the version ran it as written and reported nothing wrong.

| criterion | pytest | oxitest | one | any |
|---|--:|--:|--:|--:|
| 1. readability | 4.33 (4 · 4 · 5) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 2. clarity | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 2.33 (3 · 2 · 2) | 2.33 (3 · 2 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 3.33 (3 · 3 · 4) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) |
| 7. fidelity | reference | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 8a. what the line tells: a case of a test of another module | 2.00 (2 · n/a · 2) | 1.00 (1 · n/a · 1) | 5.00 (5 · 5 · 5) | 2.33 (3 · 2 · 2) |
| 8b. what the line tells: a test that takes a stage of another module | n/a (3 of 3) | n/a (3 of 3) | 5.00 (5 · 5 · 5) | n/a (3 of 3) |
| 8c. what the line tells: a case that names a fixture | 3.00 (3 · 3 · 3) | 1.00 (1 · n/a · 1) | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) |

The two forms differ on four rows. On ease of use, "any" holds 4.00 and "one" 3.00: each rater had to move the test that starts from the stage into the module of the stage (3 of 3). On 8a and 8c, "one" is above "any". On 8b, "any" runs the seed as written, so no rater scored it. The two forms score the same on each other row.
On 8a and 8c of oxitest, and 8a of pytest, raters 1 and 3 scored a version that dropped the seeded case in silence, or stopped at collection, where rater 2 wrote n/a.

## The seeded breaches

A ✓ marks a claim that a fresh probe confirmed, in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh)).

| the seed | pytest | oxitest | one | any |
|---|---|---|---|---|
| (a) a case of loguru's `test_format` in a new file | no way to write it; a mark on the imported test gives `duplicate parametrization of 'message'`, exit 2 (raters 1 and 3) | the case is dropped in silence, exit 0 (3 of 3) | `[case-of-another-module] format_question is a case of test_format, a test of tests/loguru/test_add_option_format.py: a case sits in the module of its test, so move it beside test_format`, exit 1 ✓ (3 of 3) | ``format_question at line 4 is a case of test_format, which is no test of this file: a test is a function named `test…` ``, exit 1 ✓ (3 of 3) |
| (b) a test in a new file that starts from what the writing test wrote | passes; the new file alone fails with `FileNotFoundError` on a fresh install, and passes on the file an earlier run left ✓ (3 of 3) | passes, also alone: a fixture writes the files (3 of 3) | `[stage-of-another-module] it takes one_file_per_entity, a stage of tests/openfisca/test_write_parquet.py, as location: a pipeline sits in one module, so move test_household_rows into tests/openfisca/test_write_parquet.py, beside one_file_per_entity`, exit 1 ✓ (3 of 3) | passes, and the stage runs once in its own file and once in each file that takes it: 25 cases for 23 written, exit 0 ✓ (3 of 3) |
| (c) a case whose first argument is a fixture | no way to write it; a mark on a fixture gives `PytestRemovedIn9Warning: Marks applied to fixtures have no effect`, exit 0 (3 of 3) | the case is dropped in silence, exit 0 (3 of 3) | ``writer_case is a case of writer, a fixture: a case is of a test, a function named `test…`; to set an input of the fixture writer, …``, exit 1 ✓ (3 of 3) | ``writer_case at line 157 is a case of writer, which is no test of this file: …; to set an input of the fixture writer, …``, exit 1 ✓ (3 of 3) |

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **one**
  - strong: each refusal line names the check, the place and the change to make (3 of 3)
  - strong: the pipeline sits in one file (rater 1)
  - weak: a test that starts from a stage cannot sit in a second file, so the task of criterion 3 could not be done as written (3 of 3)
  - weak: the port joins the two original openfisca files into one (3 of 3)
  - weak: `writer=use(writer)` in each loguru case, as in "any" (3 of 3)
- **any**
  - strong: the port keeps the two original files, and a test in a second file starts from the stage (3 of 3)
  - weak: the stage runs again, and is counted again, in each file that imports it: 23 cases for 22 tests (3 of 3)
  - weak: ty cannot resolve the import of the stage's module (3 of 3)
  - weak: the line of seed (a) says that a test is a function named `test…`, of `test_format`, which is one, and gives no change to make (3 of 3); its `FORM.md` does not list that refusal (raters 2 and 3)
- **pytest**
  - strong: the shortest files and the most familiar names (3 of 3)
  - weak: the dependency between the two files is a string of a node id, and the second file alone passes on a file that an earlier run left (3 of 3)
- **oxitest**
  - strong: both checkers are clean, and each assert states its intent (3 of 3)
  - weak: it drops seeds (a) and (c) in silence, with exit 0 (3 of 3)
  - weak: `Fixture[T]` fails both checkers, and a shared value arrives as a proxy that pandas rejects (3 of 3)
  - weak: a passing run prints only dots, even with `-vv` (3 of 3)

On criterion 6, the smallest openfisca pair in "one" had to sit in one file, of 12 lines (3 of 3). In "any" it could sit in one file or in two, with an import (3 of 3).

## Faults of this runner and this kit, not of a form

- **The runner charged its own `fork()` warning to a case.** pyarrow starts native threads, and Python 3.12 warns at each fork that the runner makes for a later check. Both porters folded three checks into one to pass. The runner now leaves that warning out of a case ([`../runs/probes-1470_same.txt`](../runs/probes-1470_same.txt) shows that "any" still prints what the runner at `7d7d4d03` printed), and each porter split the checks back before the raters began.
- **The runner's own process still prints that warning** into the report of each openfisca run, outside any case (3 of 3).
- **A stage that fails only the watch of the tree does not block a later stage,** though `FORM.md` says a failed stage blocks each later stage (rater 3). The runner at `7d7d4d03` does the same ✓.
- **The hint of a case of a fixture assumes an input,** `x=use(writer, key=…)`, and `writer` has none. Both forms print it (rater 2).
- **Each form's `cases.py` shows its switch,** `PIPELINE = "one"` or `PIPELINE = "any"`, and `run.py` reads it (3 of 3 raters saw it). No rater named a form as new.
- **The notes of the oxitest port name `tests/__fixtures__.py`,** where the file sits under `tests/loguru/` (3 of 3).
- **The code under test writes into its installed package,** and importing it outside pytest makes an empty `~/.config/openfisca-survey-manager`. Each porter and each rater had a venv of their own, and each rater's venv held no data from the runs that made `OUTPUT.txt`.
- **The porters of "one" and oxitest first moved those writes** into a folder of their own, on an unclear line of their prompt. Each port now writes where the original writes.

## How it ran

| what | where |
|---|---|
| the forms | `run.py` of this folder's parent at this commit; the rules and the `cases.py` of each form come from [`rules/derive.py`](rules/derive.py): [`rules/FORM_one.md`](rules/FORM_one.md), [`rules/FORM_any.md`](rules/FORM_any.md). Both start from the rules of [the rating of a test with cases that keeps no default](../rating-1457/rules/FORM_none.md), where each case names each input. The porter of "one" got the examples as [`rules/examples-one/`](rules/examples-one) |
| the runner change | under "one", the three refusals and no load of a stage of another module ([`../probes-1470/`](../probes-1470), [`../runs/probes-1470.txt`](../runs/probes-1470.txt)); under "any", the lines of the runner at `7d7d4d03` ([`../runs/probes-1470_same.txt`](../runs/probes-1470_same.txt)) |
| the venv | CPython 3.12.15, pytest 8.4.2 (openfisca-core needs pytest below 9), pytest-order 1.5.0, oxitest 4.0.0, loguru 0.8.0, openfisca-survey-manager 5.0.1 at `022e72f765e7fb5c554a56bb039bd03881c7307e`; pyright 1.1.414 and ty 1.4.0 through `uvx` ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file and conftest, as the earlier ratings of this folder hold them, and openfisca-survey-manager's `test_write_parquet.py` and `test_add_survey_to_collection.py` at `022e72f765`, each cut to one test; 22 items |
| the ports | [`benchmark/one/`](benchmark/one) and [`benchmark/any/`](benchmark/any): the loguru port of "none" of the earlier rating, and openfisca by one fresh context for each form that read only its form's rules; [`benchmark/oxitest/`](benchmark/oxitest): the earlier oxitest port of loguru, and openfisca by a fresh context ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh), after the raters, in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt)) |
