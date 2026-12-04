# The blind rating of a case that picks a fixture or sets its input. Never merge.

Three raters, each in a fresh context, scored two variants of the form beside pytest and oxitest.
The variants differ in one rule: how a case sets an input of a fixture that its test does not name.

```python
# nest
root = case(test_data_dir, expected="/xdg/site/foo", dirs=use(dirs, uid=use(uid, value=0)))
# tune
root = case(test_data_dir, expected="/xdg/site/foo", tune=[use(uid, value=0)])
```

Both variants share PICK, `case(t, db=use(pg_db))`, and TUNE, `use(uid, value=0)`.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and platformdirs' `test_place_file_with_use_site_for_root_keeps_site_dir_readable`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The two rows that rate the change

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | the task | pytest | oxitest | nest | tune |
|---|---|--:|--:|--:|--:|
| 8, a case sets an input of a fixture the test does not name | a fixture `dirs` uses `uid`; a test takes `dirs`; two cases set `uid` to 0 and 1000 | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 9, two mistakes in a case | `uid` set twice in one case; a case of the fixture `uid` | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **5.00** (5 · 5 · 5) | 4.67 (4 · 5 · 5) |

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh)).

- **tune** is one flat line, and a reader of one case sees the uid (3 of 3). Both cases pass ✓.
- **nest** must name `dirs` in the case, although only `uid` varies (rater 1), and its line is long (rater 2), 119 characters (rater 3). Both cases pass ✓. Under tune, the nested form is refused with a hint to `tune=[use(uid, value=…)]` ✓.
- **pytest** does it with `indirect=["uid"]`, and the checkers see nothing (3 of 3).
- **oxitest** has no input a case sets: `uid` became two fixtures, and each rater needed a `dirs` fixture per uid (3 of 3).
- **Two values for `uid` on one line** name one line twice: `at test_unix.py:112 and test_unix.py:112` ✓. Rater 1 scored tune 4 for this and for the next line.
- **The refusal of a case of a fixture** hints `case(test_…, x=use(uid, value=…))` in both variants, never `tune=[…]` ✓.
- **oxitest runs a `parametrize` on a fixture with no word, and exits 0** (3 of 3) ✓.

## What the raters found against tune that no row scored

- **A failure's inputs line leaves a tune out**: `inputs expected='/xdg/HOME/foo'` ✓ (3 of 3). Under nest it reads `dirs=use(dirs, uid=…)`, which hides the value too ✓.
- **A test input named `tune` refuses the whole file**: `importing it raised TypeError: 'int' object is not iterable` ✓ (rater 1).
- **A value given by position becomes the tune, and the case passes** ✓ (rater 3). Under nest the same line is refused: `passes 1 input(s) by position` ✓.

The last two come from where `tune` sits in `case`: before `*args: P.args`, because pyright and ty each refuse a keyword after it ([`probes-b/kwonly_after_args.py`](probes-b/kwonly_after_args.py), its run at the end of [`../runs/rating-1430_form-b_checkers.txt`](../runs/rating-1430_form-b_checkers.txt)).

## The rest of the round

Criteria 1 to 7 of the 1426 rating, word for word, as context. For both complexity rows, 5 is simplest.
The two ports of the form are the same files: the platformdirs test names `uid`, so no line of the port meets the one rule they differ in (the porter, and raters 1, 2 and 3).

| criterion | pytest | oxitest | nest | tune |
|---|--:|--:|--:|--:|
| readability | 4.00 | 3.00 | 4.00 | 4.00 |
| clarity | 3.67 | 4.00 | 3.67 | 3.67 |
| ease of use | 4.00 | 3.00 | 4.00 | 4.00 |
| complexity for the tester | 3.00 | 2.00 | 2.00 | 2.00 |
| complexity of the implementation | 2.67 | 2.00 | 2.33 | 2.33 |
| smallest test | 5.00 | 4.00 | 5.00 | 5.00 |
| fidelity | reference | 5.00 | 4.00 | 4.00 |

Each rater's own ranking, by its own weighting:

- rater 1: nest 3.90, tune 3.90, pytest 3.82, oxitest 3.20; it broke the tie toward nest, for the reserved name `tune`
- rater 2: pytest 4.05, tune 3.85, nest 3.70, oxitest 3.10
- rater 3: tune 3.95, nest 3.85, pytest 3.65, oxitest 3.20

Without criterion 8, the two variants differ only on criterion 9, where nest leads by rater 1's one point.

## Faults of this runner and this kit, not of a form

No fresh probe checked these, unless marked.

- The runner does not check the type of a fixture's input that a case sets: `use(uid, value="0")` fails the case, and is not refused ✓ (rater 3). pyright and ty catch it (raters 2 and 3).
- `tune` is typed `Sequence[object]`, so the checkers accept `tune=[uid]`; only the runner refuses it (rater 3).
- The port moved the platformdirs comparison into the reading, as the rule of a literal expected value asks, so a failure reads `{'foo': False, 'sub': False}` and not the modes (3 of 3).
- The form's port drops loguru's reset after a case and platformdirs' reload after a test; the fork of each case makes that safe (rater 3).
- oxitest's `Fixture[T]` and `FixtureRef[T]` fail both checkers without an alias (the oxitest porter, raters 1, 2 and 3).
- oxitest is read from the archived checkout at `731c2b3f` (`v4.0.0-239`), through the wheel's `oxitest.pth` (raters 1 and 3).
- The form's porter left 4 temporary directories in `/tmp` after a failed first run, which no rule of the form names (the porter).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit; tune's `cases.py` and `FORM.md` come from [`form_b.py`](form_b.py); [`check_b.sh`](check_b.sh) probes tune ([`probes-b/`](probes-b)) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, platformdirs at `ce1f58f8`; pyright 1.1.414 and ty 1.1.0 through `uvx` |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file at `28349be3`, and platformdirs' `tests/test_unix.py` L2391-L2406, L2632-L2637 and L33-L38 with `tests/conftest.py` L17-L32, at `ce1f58f8` |
| the ports | [`benchmark/form-nest/`](benchmark/form-nest) and [`benchmark/form-tune/`](benchmark/form-tune), by one fresh context that read only the rules of both variants ([`ratings/PORTER_PROMPT_form.md`](ratings/PORTER_PROMPT_form.md)); [`benchmark/oxitest/`](benchmark/oxitest), loguru's port from the 1015 rating, and platformdirs' by a fresh context ([`ratings/PORTER_PROMPT_oxitest.md`](ratings/PORTER_PROMPT_oxitest.md)); each passes 24 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh) after the raters, in fresh copies of rater 1's ports ([`ratings/redteam.txt`](ratings/redteam.txt)) |
