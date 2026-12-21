# The blind rating of a refusal of a `raises` or a `warns` that a helper enters, beside a run that lets it pass. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater made three seeds, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

| | "main" | "rule" | "fix" |
|---|---|---|---|
| a `raises` or a `warns` that a helper of the test module enters | runs, as a piece of the test's body runs, and no check of a piece reads it | a refusal of the case, `[piece-in-helper]` in the act, `[piece-in-reading]` inside the reading of a check | as "rule" |
| the words after the place | | `, and a raises or a warns sits in the test's body` | `; move with warns(UserWarning) into the test, around the last statement of its act` |
| the way out | | `# purba: suppress[piece-in-helper] <reason>` above the test's `def` turns the refusal in the act into a warning; a refusal in a reading has none | as "rule" |

"main" is the runner of [the version "main" of the rating of the misuse lines of `raises` and `warns`](../rating-1620/forms/main), as it is.
It has no rule of an expectation that reads only an input that no act can change, which purba's `main` holds since `73040e1a`; no seed reads such an input.
The rules sheet of "rule" and "fix" adds one rule and two rows of names, and their runner sees the line of the `with` run in a helper, through its watch of the test module.
"rule" and "fix" differ only in the words after the place.

## The seeds

The lines are those of [`probes/seeds.txt`](probes/seeds.txt), which [`ratings/seed.py`](ratings/seed.py) printed; a rater's own edit moves the line numbers.

| seed | the tester meant | "main" | "rule" | "fix" |
|---|---|---|---|---|
| 1, click: the `warns` in a helper, by its type alone, and click names an option where an argument shares the name | a fail | exit 0, `21 passed` | exit 1, `[piece-in-helper] line 29 reaches the warns at line 14 of invoke_warned, and a raises or a warns sits in the test's body` | exit 1, `[piece-in-helper] line 29 reaches the warns at line 14 of invoke_warned; move with warns(UserWarning) into the test, around the last statement of its act` |
| 2, click: the `warns` in a helper, with its `match=` | a pass | exit 0, `21 passed` | exit 1, the line of seed 1 | exit 1, the line of seed 1 |
| 3, loguru: the `raises` in a helper that a check reads | | exit 0, `21 passed` | exit 1, `[piece-in-reading] line 160 reaches the raises at line 153 of refuses inside a reading, and a raises or a warns sits in the test's body` | exit 1, `[piece-in-reading] line 160 reaches the raises at line 153 of refuses inside a reading; move with raises(ValueError) into the test, around the last statement of its act` |

Each refusal prints as a row under the heading of the test, `! test_… › path`, then `what      [piece-in-…] …`, and the rows of the checks that ran follow it.
Before the raters ran, two more runs of [`ratings/seed.py`](ratings/seed.py) checked the way out, and are no seeds: seed 2 with `# purba: suppress[piece-in-helper] the helper is shared` passes in "rule" and "fix", exit 0, with `⚠ suppressed [piece-in-helper] line 30 reaches …`; seed 3 with `suppress[piece-in-reading]` is refused, `[piece-in-reading] is never suppressed`.
On seed 1, click's own test fails in pytest, `Regex pattern did not match any of the 2 warnings emitted`, and in "main" as the port has it, at its `warns`.

## The scores

Criterion 9, the verdict meant, comes first, scored on seeds 1 and 2. Criterion 8, what the line tells, is scored on seeds 1, 2 and 3, only where the run does not pass. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"passes" marks a run that passes, which gets no score on criterion 8.
The seven criteria do not apply: the ported test files are the same in the three versions.

| seed · criterion | pytest | oxitest | main | rule | fix |
|---|--:|--:|--:|--:|--:|
| 1 · 9, the verdict meant | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 2 · 9, the verdict meant | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 1.33 (1 · 1 · 2) | 1.33 (1 · 1 · 2) |
| 1 · 8, what the line tells | passes | passes | passes | 2.67 (3 · 2 · 3) | 3.67 (4 · 3 · 4) |
| 2 · 8, what the line tells | passes | passes | passes | 3.33 (4 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 3 · 8, what the line tells | passes | 3 · 3 · passes | passes | 3.33 (4 · 3 · 3) | 3.00 (3 · 3 · 3) |

oxitest stops the whole run of seed 3 as the prompt writes it, `bare-assert … strict violations found — aborting (exit 3)`, because each of its asserts needs a message; with a message, the seed passes (3 of 3).
Raters 1 and 2 scored that stop, and rater 3 scored the seed with a message.

## Strong and weak points

- **rule.** Strong: on seed 1 the run does not pass, exit 1, where pytest, oxitest and main pass (3 of 3). The line names the test's line, the helper's line and the helper (3 of 3). Its words never lead to a wrong change (raters 1 and 3). Weak: it refuses seed 2, which the tester meant to pass (3 of 3). It gives the rule and no change to make (3 of 3).
- **fix.** Strong: the same catch on seed 1 (3 of 3). Its line says what to write (3 of 3). On seed 1, the change it names leads through `[type-alone]` to click's fault (3 of 3). Weak: it refuses seed 2 (3 of 3). It quotes the piece by its type alone, without its `match=`, so the change it names gets `[type-alone]` on seed 2 (3 of 3, measured) and on seed 3 (raters 1 and 2, measured). On seed 3, "the last statement of its act" names nothing, because the test has no act (3 of 3).
- **rule and fix.** Weak: on seed 1 the line refuses the helper, and no line names click's fault, which shows only on a `✓ … › warns` row, `used by an option` (3 of 3). A suppression of `[piece-in-helper]` makes seed 1 pass, exit 0, because the check of a type alone reads no helper (3 of 3, measured). The line does not say that a test can suppress it, as the line of `[unexpected-warning]` does (3 of 3). The refused case still prints its `✓` rows (3 of 3). The row is labelled `› path`, at the line of the test's `def` (rater 3).
- **main.** Strong: seeds 2 and 3 pass (3 of 3). The `✓ … › warns` row prints the text of the warning, so a careful reader can see `used by an option` (rater 3). Weak: seed 1 passes, exit 0 (3 of 3). A helper gets around the rule of a type alone, which its rules sheet states and which it refuses in the test's body (3 of 3). On seed 3 a check's reading acts, which its rules sheet forbids (rater 2).
- **pytest.** Strong: seeds 2 and 3 pass (3 of 3). Weak: seed 1 passes, because `pytest.warns(UserWarning)` takes any `UserWarning` (3 of 3).
- **oxitest.** Strong: seed 2 passes (3 of 3). Weak: seed 1 passes (3 of 3). Seed 3, as written, stops all 21 items (3 of 3). `-vv` prints a dot for each pass, and no text of a warning (raters 1 and 3). Its `pyproject.toml` says that strict mode refuses "stray helpers", and it flagged neither helper (raters 2 and 3).

## Faults of this runner and these seeds, not of a version

- With click's change alone, and the `warns` in the test's body, each form counts `0 failed · 1 refused · 1 project error`: the `[unexpected-warning]` of the warning that `match=` refused outranks the `✗` of the `warns` (raters 1 and 3).
- The eval folder's path names the rating issue, and rater 3 quoted its number. No file names a version.

## What this round chose

- **The seeds edit the ports of click and loguru,** and not the module of post pass 7 of the pull request of `raises` and `warns`, which the rating issue named. Criterion 9 comes first, as in the rating of a rule that a bool never equals a number. The person agreed to both before the build.
- **"main" keeps the runner's `✓` row of a piece in a helper.** The runner counts no check for that row: alone in its test, the piece gives `no check ran`, as purba's `main` gives `[no-expectation]`.
- **The words of "fix" are those of the rating issue,** which quote the piece by its type alone.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "main" of the rating of the misuse lines of `raises` and `warns`](../rating-1620/forms/main); the rules are its `FORM.md`; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 8.5.1 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh), that of the rating of the misuse lines) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), the forms' from its `none/`; click's one test from [`../rating-1616/ports/`](../rating-1616/ports), the forms' from its `pieces/`; read in place; each passes 21 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the forms' port and runs each version; [`probes/seeds.txt`](probes/seeds.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
