# The blind rating of the name and the line of a value by position in `use(…)` and `case(…)`. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded three values by position in each version, and let one case run with a reason, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

Each version differs from the sketch in one thing. The lines are those that the raters met at seed 1 and seed 2.

| version | the name | the line of a value by position in `use(…)` | the line of a case that passes its inputs by position |
|---|---|---|---|
| the sketch | `parameter-by-position` | `use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)` | `enable_no_frame_available passes 2 inputs by position: name each` |
| a second name | `value-by-position` | the same | the same |
| a line of a case that names each key | `parameter-by-position` | the same | `enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…` |

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
Criterion 8 comes first.

| criterion | pytest | oxitest | the sketch | a second name | a line of a case that names each key |
|---|--:|--:|--:|--:|--:|
| **8, what the line tells** | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 9, letting a case run on purpose | 2.33 (2 · 2 · 3) | 1.67 (2 · 1 · 2) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 3 · 4) |

Each rater found with `diff` that the three versions run one runner, and named the lines where they differ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed, in fresh copies of the raters' work, each with a `TMPDIR` of its own ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: the run refuses each seed before the case runs, and names the case's file and line. The line of `use(…)` names the key to write, `simulate=…` ✓ (3 of 3).
- Weak: the line of a case says only "name each", so the tester opens the test to learn the names ✓ (3 of 3).
- Weak: `parameter-by-position` reads as a rule about the parameters of the test's `def` (3 of 3). The words after it say "value" and "inputs" (rater 2).

**A second name:**

- Strong: `value-by-position` repeats the line's own words, so a suppression names what it lets pass, a value given by position (3 of 3).
- Weak: the line of a case says only "name each" ✓ (3 of 3).

**A line of a case that names each key:**

- Strong: each line lists the exact `name=…` to write, in the order of the test's parameters, for a case and for `use(…)` ✓ (3 of 3).
- Strong: under a suppression, the ⚠ line lists the names too ✓ (rater 2).
- Weak: it keeps the sketch's name, with its weakness (raters 1 and 2).
- Weak: a case with 5 values for 4 parameters lists 4 names, and no "(takes 4)" as the line of `use(…)` gives ✓ (rater 2).

**pytest:**

- Strong: a failure shows each value beside its name, and the id shows the values (3 of 3).
- Strong: `pytest.param(…, marks=pytest.mark.xfail(raises=…, strict=True, reason=…))` lets one case fail with a printed reason ✓ (raters 2 and 3).
- Weak: nothing marks a value by position, and a swap shows only through the failure that it causes (3 of 3). That failure points far from the case, such as loguru's `_logger.py:1901` (rater 1). A swap that keeps the result passes unseen (raters 1 and 3).

**oxitest:**

- Strong: a case is a typed dataclass, so pyright and ty flag a swap of two values of different types (raters 1 and 2).
- Weak: each seed passed with no line: `53 passed`, exit 0 ✓ (3 of 3).
- Weak: no case sets a fixture's input, so seed 1 has no counterpart, and seeds 1 and 2 are one edit (3 of 3).
- Weak: no text lets a case run with a reason. A plain comment is never read (3 of 3).

## Faults of this runner and this kit, not of a version

No fresh probe checked these, unless marked.

- No line of a refusal says that the check can be suppressed, or how. The comment is only in `FORM.md` (3 of 3).
- A suppression above the `case(…)` that the refusal names is ignored, with no line ✓ (raters 1 and 3). A suppression sits above the test, and covers each case of the test (3 of 3), as [the record of a suppression](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48) says.
- Under a suppression, a value by position after the last parameter is dropped, with no line ✓ (rater 2). `FORM.md` says "as in a call", and a call raises. The cause is `zip` in the runner's mapping of each value to its parameter.
- pyright gives the same errors with and without each seed (3 of 3), and so does ty (raters 2 and 3). Only the run refuses a value by position.
- The count line has no skipped count, and adds `(N checks held)`, which `FORM.md` does not name (raters 1 and 3, and the porter of the form).
- The runner imports a test file under its file name, `test_activation`, and pytest under `tests.test_activation`. loguru turns logging on and off by that name, so the porter set `__name__` on the port's last line ([`benchmark/form/NOTES.md`](benchmark/form/NOTES.md)). oxitest gives the module a made-up name; its porter set `__name__` in an autouse fixture.
- The port of the form picks one of two fixtures in each case, and sets no parameter. So the prompt gave each rater a fixture with a parameter to paste for seed 1. The person agreed to this before the raters ran.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit, with the names in brackets and the suppressions of `proto/1461-check-names` at `e3fdfd67`; the rules are [`../rating-1457/rules/FORM_none.md`](../rating-1457/rules/FORM_none.md) with the section on names; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`../probes-1526/`](../probes-1526): each version's line of both seeds, a suppression of each, and an unused suppression ([`OUTPUT.txt`](../probes-1526/OUTPUT.txt)) |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)); pyright and ty through `uvx` |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's `test_add_option_format.py` and `test_activation.py` at `28349be3`, in loguru's layout, with the fixtures that they take from its conftest; 53 pass |
| the ports | [`benchmark/form/`](benchmark/form) and [`benchmark/oxitest/`](benchmark/oxitest): the ports of `test_add_option_format.py` of [`../rating-1457/benchmark/`](../rating-1457/benchmark), and a fresh porter's port of `test_activation.py` in each ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)); each passes 53 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
