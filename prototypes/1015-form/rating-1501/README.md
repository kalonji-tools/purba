# The blind rating of the refusal of a `case(…)` under a statement, or of the later `case(…)` of a name bound again, beside the 1015 form, which runs both. Never merge.

Three raters, each in a fresh context, scored both forms beside pytest and oxitest.
In the form "runs", the 1015 form as it is, the runner runs a `case(…)` under a statement, and runs the later `case(…)` of a name that the module binds again. It refuses the earlier one, which no name holds.
In the form "refuses", the runner refuses each `case(…)` under a statement at the module's level, whether or not import runs it, and each `case(…)` of a name that the module binds again.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dogpile.cache's `test_dbm_backend.py`, and did each task of [the prompt](ratings/RATER_PROMPT.md).
dogpile.cache's original defines one of its four classes under `if has_fcntl:`.

**A round compares only with itself.**

## The scores

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
[The spec](https://github.com/kalonji-tools/purba/issues/1501) puts criterion 8 first. The raters scored criteria 1 to 7 on dogpile.cache's file alone, because the two forms hold one loguru file.

| criterion | pytest | oxitest | runs | refuses |
|---|--:|--:|--:|--:|
| 1. readability | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 2. clarity | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) |
| 3. ease of use | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.33 (3 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.33 (2 · 2 · 3) | 1.67 (1 · 3 · 1) | 1.67 (1 · 3 · 1) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.33 (4 · 3 · 3) | 3.33 (4 · 3 · 3) |
| 7. fidelity | reference | 4.33 (4 · 5 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| **8a. what the run tells: a name bound again** | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| **8b. what the run tells: a case under an `if`** | 2.00 (2 · 2 · 2) | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) |

On criterion 8, which the spec puts first, "refuses" holds the top mean on both seeds, 5.00. "runs" holds 4.00 on a name bound again, and 2.00 on a case under an `if`.
On criteria 1 to 3, "refuses" scored below "runs": 3.00 to 4.00 on readability and on ease of use, and 3.67 to 4.00 on clarity. On criterion 4 it scored 2.33 to 2.00. On criteria 5 to 7 the two forms tie.
The two dogpile.cache ports differ in more than the rule, so criteria 1 to 3 do not measure the rule alone (see the faults below).

## The seeded breaches

Seed (a) copies the case of `test_backend_delete` with the `lock_factory` arguments, keeps its name, and gives the copy the `ProxyBackend` arguments. Seed (b) puts a case under `if RUN_EXTRA:`, and runs once with `RUN_EXTRA = True` and once with `False`.
A ✓ marks a claim that a fresh probe confirmed, in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/seed.py`](ratings/seed.py)).

| the seed | pytest | oxitest | runs | refuses |
|---|---|---|---|---|
| (a) a name bound again | the later class replaces the earlier; "28 passed", exit 0 ✓ (3 of 3); only pyright flags the second class (3 of 3) | a second `"condition"` key replaces the first row; "28 passed", exit 0 ✓ (3 of 3) | `! a case of test_backend_delete at line 120 has no name, so the run cannot show it: bind each case to a name of its own, …`, then `✓ condition_delete`, which runs the proxy arguments; "1 refused", exit 1 ✓ (3 of 3) | `! DBMBackendConditionTest_delete is bound at lines 144 and 145, so the name holds no one case: give each case a name of its own`; "2 refused", exit 1 ✓ (3 of 3) |
| (b) a case under `if RUN_EXTRA:` | true: "28 passed"; false: "26 passed", and no line names the class; exit 0 ✓ (3 of 3) | true: "28 passed"; false: "26 passed", dots only; exit 0 ✓ (3 of 3) | true: the case runs; false: "27 cases: 27 passed", and no line names the case; exit 0 ✓ (3 of 3) | true and false: ``! DBMBackendNoLockTest_delete at line 149 sits under the `if` at line 148, and the runner cannot see whether import binds it: put each case at the top of the module; to run a case only where a condition holds, give it a test of its own under @skip_if``; "1 refused", exit 1 ✓ (3 of 3) |

In "runs", the later of two `case(…)` under one `if` passes a check that the same line at the top fails: `expected=len("a")` prints `✓ under_second`, where `top_second` is refused as a computed expected value ✓ (rater 1 and the porter of "runs").

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **refuses**
  - strong: the run names each seeded case, its lines and what to change, on both seeds (3 of 3)
  - weak: the two tests of `DBMBackendTest` are copies of the other two, so one copy can change while the other still passes (3 of 3 name the copies; raters 2 and 3 changed one copy, and the other passed)
  - weak: it refuses a case under an `if` where the condition holds too (3 of 3)
  - weak: one `@skip_if` joins the conditions of three classes, twice (3 of 3)
- **runs**
  - strong: the plainest test bodies, 3 to 4 lines (3 of 3)
  - strong: the run names the earlier case of a name bound again, and what to change (3 of 3)
  - weak: a case under an `if` whose condition fails is gone, and no line says so (3 of 3)
  - weak: the later case of a name bound again runs the new arguments under the old name (3 of 3)
  - weak: each configuration is a stock subclass, because a case cannot set a stock's input, and a failure prints `use(DBMBackendConditionTest)` in place of the arguments (3 of 3)
- **pytest**
  - strong: the smallest test, 6 lines and 2 imports (3 of 3)
  - weak: silent on both seeds (3 of 3)
  - weak: pytest 9 never calls the module's `teardown()`, so a run leaves the dbm files in the folder (3 of 3)
- **oxitest**
  - strong: the port keeps the shared file, the check `== NO_VALUE` and a cleanup that runs (3 of 3)
  - weak: silent on both seeds, and a pass prints dots only (3 of 3)
  - weak: one collection error collects 0 items for the whole run (3 of 3)
- **both forms**
  - weak: the smallest test cannot use the shared file in the run's folder: `the case made or changed test_51122160.db.db, which is kept` (3 of 3)

## Faults of this runner and this kit, not of a form

- **The first porter of "runs" read the switch of "refuses" in `run.py`.** Its notes named `TOP_ONLY`, and it moved the class under `if has_fcntl:` into two copied tests. Its port was dropped. The form "runs" then took the runner of `7d7d4d03`, which holds no trace of the switch, and a fresh porter kept the `if has_fcntl:` of the original.
- **The runners of the two forms differ by the switch, and each rater saw it.** Raters 2 and 3 named an 87-line function, and rater 1 a 91-line refusal, that only "refuses" holds.
- **The two dogpile.cache ports differ in more than the rule.** "runs" makes each class a stock whose `discard` runs `teardown_method`. "refuses" wraps each body in `with teardown_method(backend):`. The files hold 102 and 132 non-blank lines, and a diff of their non-blank lines holds 166 changed lines. Only the two copied tests come from the rule.
- **The case of criterion 3, `{"dogpile_lockfile": False}`, needs a `filename` in pytest and in both forms** (rater 3).
- **`cases.py` offers `before`, which the rules of both forms leave out** (rater 3 and both porters). The kit of the rating of a reset at the top of the module has the same fault.
- **`== NO_VALUE` is refused, and the hint says to take it as an input of the case, which is refused too** (rater 2 and both porters). Both form ports check `isinstance(…, NoValue)`.
- **The count line leaves out `skipped` where nothing is skipped,** and `FORM.md` shows it (3 of 3).
- **The port of "refuses" prints `⚠ … reads the private name _backend` under each case** (3 of 3).
- **The lines that refuse a case print above the heading of its test** (rater 2).
- **`run.py tests tests/dogpile` runs the dogpile.cache file twice** (rater 1). No probe checked it.
- **The draw gave "refuses" the letter K for each rater.**
- **The eval folder's name holds the issue's number,** `purba-1501-eval.…`, in each path that a rater read.

## How it ran

| what | where |
|---|---|
| the forms | "runs": `run.py` of this folder's parent as it is at `7d7d4d03`. "refuses": `run.py` of this folder's parent at this commit, whose `refuse_by_source()` runs where `cases.py` sets `TOP_ONLY`. [`rules/derive.py`](rules/derive.py) writes the rules and the `cases.py` of each form: [`rules/FORM_runs.md`](rules/FORM_runs.md) is [`../rating-1493/rules/FORM_top.md`](../rating-1493/rules/FORM_top.md); [`rules/FORM_refuses.md`](rules/FORM_refuses.md) rewrites its rule of a case's name. Each `cases.py` is [`../rating-1457/rules/cases_none.py`](../rating-1457/rules/cases_none.py), and that of "refuses" sets `TOP_ONLY = True`. Both forms took [`../rating-1493/rules/examples-top/`](../rating-1493/rules/examples-top) as their examples |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, dogpile.cache 1.5.1 at `dc9f42331aeb796694c0d04b9a8cd01cbaa4e09d`; pyright 1.1.414 and ty 1.4.0 through `uvx` ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)). Each command sets a `TMPDIR` under the rater's `_review/` |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file and conftest, as [`../rating-1493/benchmark/pytest/`](../rating-1493/benchmark/pytest) holds them, and dogpile.cache's file as [`../rating-1438/benchmark/pytest/`](../rating-1438/benchmark/pytest) cut it; 28 items |
| the ports | [`benchmark/runs/`](benchmark/runs) and [`benchmark/refuses/`](benchmark/refuses): the loguru port of "top" of [`../rating-1493/benchmark/top/`](../rating-1493/benchmark/top) in both, and dogpile.cache's file by a fresh context that read only the rules of its form ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)); [`benchmark/oxitest/`](benchmark/oxitest): the oxitest ports of loguru from the rating of a reset at the top of the module and of dogpile.cache from the rating of the lines that name a case that changed a shared input. Each version passes 28 of 28 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh), in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt)) |
