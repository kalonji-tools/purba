# The blind rating of an input inside the expected list, tuple, set or dict, beside a bare input alone. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and differ in where an input may sit on the expected side of a check.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded two changes of the code under test, each alone, as [the prompt](ratings/RATER_PROMPT.md) says, and scored the seven criteria on click's file.

**A round compares only with itself.**

## The versions

| | "main" | "containers" |
|---|---|---|
| `assert members == [name]` | refused: `the expected value computes \`[name]\`; an expected value is a literal, …` | passes, when each case gives `name` a literal |
| `assert members[0] == name` | passes | passes |
| `assert greeting == name + "!"` | refused | refused |
| an input that no case gives | refused | refused |

Before the rating, [`probes/`](probes) ran each rule on both versions; [`probes/output.txt`](probes/output.txt) holds what each printed.

## The seeds

The lines are those of [`ratings/seed.py`](ratings/seed.py), which edits click under `app/` and never a test.
Every version fails every seed, with exit 1, as each seed's note says the tester meant.

| seed | "main" | "containers" |
|---|---|---|
| 1, a range with no maximum shows `x>1` | `extra.get('range') == expect`: `expected 'x>=1'`, `reading 'x>1'`, `why they differ from character 2`; then `expect in record[1]` | `option.get_help_extra(context) == {'default': '2', 'range':…`: the two dicts, `why ['range']: they differ from character 2`; then `expect in result` |
| 2, an option that is not required shows `required` | `set(extra) == {'default', 'range'}`: `reading {'default', 'range', 'required'}`, no `why` line; 4 cases | the two dicts, `why keys ["'default'", "'range'", "'required'"], not ["'default'", "'range'"]`; 4 cases |

"main" fails seed 2 only through the key set that its porter checks; a port that checks the range alone passes it.

## The scores

Criterion 3, ease of use, comes first; criterion 8, what the line tells, is scored on each seed. Each criterion judges click's file alone. 5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | main | containers |
|---|--:|--:|--:|--:|
| 3, ease of use | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 3.67 (3 · 4 · 4) | 4.33 (4 · 5 · 4) |
| 8, seed 1 | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 8, seed 2 | 4.67 (4 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (4 · 4 · 5) |
| 1, readability | 4.67 (5 · 5 · 4) | 3.67 (4 · 4 · 3) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) |
| 2, clarity | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) |
| 4, complexity for the tester | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) |
| 5, complexity of the implementation | 3.00 (2 · 3 · 4) | 2.33 (2 · 2 · 3) | 2.67 (4 · 2 · 2) | 2.67 (4 · 2 · 2) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

## Strong and weak points

- **main.** Strong: seed 1 names the key that failed and the first character that differs (3 of 3). Every check runs after one fails (raters 1 and 3). Weak: the rule splits the one dict check into three checks, which hide that the dict is equal (3 of 3). Seed 2 shows the extra key and not its value (raters 2 and 3), with no `why` line (rater 2). The rule refuses the natural check that a tester adds (rater 2), and costs a second round of refusal when the original body is pasted (rater 1).
- **containers.** Strong: the body keeps both checks of the original (3 of 3). Seed 1 shows both dicts and the key that differs, and seed 2 shows the extra key with its value (3 of 3). Weak: a `cast` that the type checkers asked for adds noise (3 of 3). The `why` line of seed 2 quotes each key twice (3 of 3). The header of a failed check is cut with `…` (raters 1 and 2).
- **pytest.** Strong: the shortest file, with one concept (3 of 3); its seed-2 line names the extra key and its value (rater 3), and prints the test's source, from which the cause follows (raters 1 and 2). Weak: both type checkers flag `get_help_record(context)[1]` (3 of 3); ids such as `type2-x>=1` (3 of 3); the diff is cut (3 of 3).
- **oxitest.** Strong: named cases, a message on each check, and both type checkers clean (3 of 3). Weak: the diff has no legend, and its `-` marks the reading, the reverse of pytest's (3 of 3); one assert with no message stops the whole run with exit 3, and no hint (3 of 3); a case that does not fit the test's parameters fails with a raw `TypeError` (3 of 3), in oxitest's own frames (raters 1 and 2); `-vv` prints only dots (3 of 3).

Both forms share the rest: a runner of about 3,550 lines (3 of 3), and the refusal of an assert in the act names a function handed to the code, which does not fit the test's own assert (raters 2 and 3).

## What this round chose

- **Both versions refuse a test with no case that compares to an input.** The line is this build's: `the expected value compares to the input \`name\`, which no case gives`.
- **The line of "main" names the whole list, tuple, set or dict,** in the words of the runner's line of a computed value.
- **loguru's port is that of [`../rating-1457/benchmark/none`](../rating-1457/benchmark/none), the same in both versions,** since loguru's test compares to a bare `expected`; the seven criteria judge click's file alone.
- **The test of click is click `e38188e9`'s, L782-L796, run on click 8.5.1.**

## Rough edges of this build

- **The rules of "main" refuse their own example:** `FORM.md` L166 shows `assert library.members == [name]` in the rule of a stage, and the runner of "main" refuses it (rater 2). [`rules/derive.py`](rules/derive.py) changed the rule of the expected side and left the example.
- **"main" fails seed 2 only through the check of the key set that its porter wrote.** A port of "main" that checks `range` alone passes seed 2.
- **The notes of the click port of "containers" say that both type checkers are clean,** which holds for click's file alone (rater 3); in both forms, pyright finds 11 errors and ty 10 diagnostics, each in loguru's file.
- **The notes of the oxitest port** name `tests/__fixtures__.py` for the file at `tests/loguru/__fixtures__.py` (raters 1 and 2).
- **The runner prints that `random` was seeded** under a failure of a test that uses no `random` (rater 2).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "main" of the rating of the undo line with the suggestion](../rating-1575/forms/main); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`probes/run.sh`](probes/run.sh), with [`probes/output.txt`](probes/output.txt) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 8.5.1 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), the same in both versions; click's one test from [`ports/`](ports), each written by a fresh context that read only its version's rules; each version passes 24 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) |
| the prompt | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md) |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
