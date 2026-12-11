# The blind rating of a test with cases that keeps no default, beside one that keeps its defaults. Never merge.

Three raters, each in a fresh context, scored both forms beside pytest and oxitest.
In the form "stay", a test with cases keeps its defaults, and a case may leave out an input that has a default.
In the form "none", a test with cases has no default, and each case names each input. The runner refuses a test with cases that keeps a default, a `= use(…)` or a value.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The scores

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
The spec puts criterion 2, clarity, first.

| criterion | pytest | oxitest | stay | none |
|---|--:|--:|--:|--:|
| 1. readability | 4.33 (5 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| **2. clarity** | 3.67 (4 · 3 · 4) | **5.00** (5 · 5 · 5) | 4.33 (5 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 4.00 (4 · 4 · 4) | 2.67 (2 · 3 · 3) | 5.00 (5 · 5 · 5) | 3.67 (4 · 4 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |
| 7. fidelity | reference | 5.00 (5 · 5 · 5) | 4.33 (5 · 4 · 4) | 4.33 (5 · 4 · 4) |

On clarity, oxitest holds the top mean, because its strict mode puts a message on each assert (3 of 3).
Of the two forms, "stay" is 0.33 above "none". Only rater 1 scored them apart, 5 to 4, and named the typed `Writer` of "stay" against the untyped `writer` of "none". That `writer` is a choice of the porter of "none", made after `writer: Any` broke the runner, as the faults below say.

## The seeded failures

A ✓ marks a claim that a fresh probe confirmed, in a copy of rater 1's versions ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh)).

| the seed | pytest | oxitest | stay | none |
|---|---|---|---|---|
| (a) a case leaves out an input that a fixture fills | cannot be written: a fixture comes by name, not in a case (3 of 3) | cannot be written: a case holds only values (3 of 3) | the case passes, exit 0, and both checkers say nothing ✓ (3 of 3) | `gives no 'writer', an input of test_format with no default`, the other cases run, exit 1; pyright and ty each flag the line ✓ (3 of 3) |
| (b) a case leaves out `expected` | a collection error stops the whole run, exit 2; neither checker flags the row (3 of 3) | `collected 0 items`, exit 3; both checkers flag the line (3 of 3) | `gives no 'expected'`, the other cases run, exit 1; both checkers flag the line ✓ (3 of 3) | the same as "stay" ✓ (3 of 3) |

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **stay**
  - strong: a case line shows only what varies, such as `third_missing = case(test_exists_required, path="/3/update")` (3 of 3)
  - strong: both checkers report 0 errors before and after the added case and test (3 of 3)
  - weak: a case that leaves out a fixture input passes in silence, by design (3 of 3)
  - weak: the `inputs` line of a failure leaves out the inputs that defaults fill (raters 2 and 3)
  - weak: a long rules sheet, the same as the one of "none" (3 of 3)
- **none**
  - strong: the runner and both checkers each catch a case that leaves out an input, and only that case is refused (3 of 3)
  - strong: every input of a case is on its line (rater 3)
  - weak: `writer=use(writer)` 20 times in loguru, and `client=use(client), auth=use(auth)` in each flaskr case (3 of 3)
  - weak: 11 pyright errors and 10 ty diagnostics, from the untyped `writer` (3 of 3)
  - weak: the same rules sheet as "stay" (3 of 3)
- **pytest**
  - strong: the shortest files, and the smallest tests (3 of 3)
  - weak: neither checker sees a row that leaves out a value, and one collection error stops every file (3 of 3)
  - weak: the fixtures sit in a conftest the test file does not show, and ids such as `[format2]` say nothing (raters 1 and 2)
- **oxitest**
  - strong: each assert states its intent, and the port is the most faithful (3 of 3)
  - weak: `Fixture[T]` gives 26 pyright errors and 21 ty diagnostics (3 of 3)
  - weak: strict mode aborts the whole run for one assert with no message (3 of 3)

On criterion 6, the smallest test with two cases had the same lines in both forms: 9 for loguru, 16 for flaskr (raters 1 and 2), or 6 for flaskr with the port's shared `client` (rater 3).

## Faults of this runner and this kit, not of a form

No fresh probe checked these.

- **The tree watch counts Python's bytecode cache.** The first case that imports `flaskr.auth` fails with `the case made or changed app/flaskr/__pycache__/auth.cpython-312.pyc`, and a second run passes. Both porters import `flaskr.auth` and `flaskr.blog` at the top of `test_blog.py` to get past it (both porters, 3 of 3 raters).
- **An input annotated `Any` fails each case:** `TypeError: typing.Any cannot be used with isinstance()` (the porter of "none", raters 1 and 3). So the port of "none" leaves `writer` with no type, and the port of "stay" types it as a class `Writer`.
- **An annotation of a type imported only under `TYPE_CHECKING` turns off the runner's type check of an input,** with no line (rater 2, the porter of "stay").
- **A check that acts is accepted,** though `FORM.md` refuses one (3 of 3).
- **The count line has no `skipped` field,** though `FORM.md` shows one (3 of 3).
- **The notes of the oxitest port name `tests/__fixtures__.py` and `tests/auth_actions.py`,** where the files sit under `tests/loguru/` and `tests/flaskr/`. The two notes were joined for this rating, and their paths were not rewritten (3 of 3).
- **Each form's `cases.py` shows its switch,** `DEFAULTS = "stay"` or `DEFAULTS = "none"`, and `run.py` reads it (3 of 3 raters saw it). No rater named a form as new.

## How it ran

| what | where |
|---|---|
| the forms | `run.py` of this folder's parent at this commit; the rules and the `cases.py` of each form come from [`rules/derive.py`](rules/derive.py): [`rules/FORM_stay.md`](rules/FORM_stay.md), [`rules/FORM_none.md`](rules/FORM_none.md). The porter of "none" got the examples as [`rules/examples-none/`](rules/examples-none), which `probes-1456/to_none.py` derives |
| the runner change | under "none", a default that is a value is refused too ([`../runs/probes-1457.txt`](../runs/probes-1457.txt)) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2; pyright 1.1.414 and ty 1.4.0 through `uvx` |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file and conftest at `28349be3`, flaskr's `test_blog.py`, conftest and `data.sql`, and the flaskr app, as the earlier ratings of this folder hold them; 32 items |
| the ports | [`benchmark/stay/`](benchmark/stay) and [`benchmark/none/`](benchmark/none), each by one fresh context that read only its form's rules ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)); [`benchmark/oxitest/`](benchmark/oxitest), the oxitest ports of the earlier ratings, joined into one project; each passes 32 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh) and [`ratings/seed.py`](ratings/seed.py), after the raters, in fresh copies of rater 1's versions ([`ratings/redteam.txt`](ratings/redteam.txt)) |
