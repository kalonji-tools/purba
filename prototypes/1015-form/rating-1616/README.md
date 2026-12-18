# The blind rating of `raises` and `warns`, beside a `try` of one path and `catch_warnings`. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and differ in how a test expects a raise and a warning.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded four changes of the code under test, each alone, as [the prompt](ratings/RATER_PROMPT.md) says, and scored the seven criteria.

**A round compares only with itself.**

## The versions

| | "pieces" | "main" |
|---|---|---|
| a raise | `with raises(Closed, match="closed") as caught:` | a `try` of one path: `except Closed as e:`, then a check of `str(e)` |
| a warning | `with warns(UserWarning, match="loud") as caught:`; inside it every category shows; each warning that matches is the expected one, and `caught.value` is the first | `with warnings.catch_warnings(record=True) as seen:`, with no filter of its own, then checks of `seen` |
| its rules | one type, `match=` by keyword alone, and a `with` of its own around one statement; each ends the act; a `warns` may hold a `raises`, and the reverse is refused; a `match=` that matches every message checks the type alone; by hand, each raises `AssertionError` | the rules of `main` |
| a failure line | in the words of the line of a `try` of one path: `the \`raises\` at line 154 expects ValueError matching '…', and the statement did not raise it` | the line of the `try`, or of the check that reads `str(e)` or `seen` |

Both keep Python's default warning filters for the run, and show a warning that the test does not expect as a `⚠` note under its case, which keeps its outcome.

Before the rating, [`probes/`](probes) ran each rule of "pieces" that was only on paper, and each rule of "main" against purba's `main`; [`probes/output.txt`](probes/output.txt) holds what each printed.

## The seeds

The lines are those of [`ratings/seed.py`](ratings/seed.py), which edits loguru or click under `app/` and never a test.
Every version fails every seed, with exit 1, as each seed's note says the tester meant.

| seed | "pieces" | "main" |
|---|---|---|
| 1, loguru accepts the built-in `format()` | `the \`raises\` at line 154 expects ValueError matching '.* most likely a mistake', and the statement did not raise it` | `the \`try\` at line 161 expects ValueError, and the statement did not raise it`, at `logger.add(writer, format=format)`; its check is blocked |
| 2, the error of a markup says another message | `… expects ValueError matching '^Invalid format, color markups could not be parsed correctly$', and it raised 'Invalid format, color markups are not balanced'` | `expected 'Invalid format, color markups could not be parsed correctly'`, `reading '…are not balanced'`, `why they differ from character 30` |
| 3, click's warning stops | `the \`warns\` at line 24 expects UserWarning matching "'target' is used by an argument", and the statement did not warn it`; 2 checks blocked | `len(seen) >= 1`: `expected 1`, `reading 0`, ``why `0 >= 1` does not hold``; then the next check: `reading it raised IndexError: list index out of range` |
| 4, click's warning says another message | `… and it warned "The name 'target' is shared by an argument …", "…"`; 2 checks blocked; 2 `⚠` notes of the same warning | `expected "'target' is used by an argument"`, `reading "The name 'target' is shared by an argument …"` |

## The scores

Criterion 8, what the line tells, comes first, scored on each seed. 5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | pieces | main |
|---|--:|--:|--:|--:|
| 8, seed 1 | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.33 (4 · 4 · 5) | 4.33 (4 · 5 · 4) |
| 8, seed 2 | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 8, seed 3 | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) | 4.67 (5 · 4 · 5) | 3.00 (3 · 3 · 3) |
| 8, seed 4 | 4.67 (4 · 5 · 5) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 4.33 (4 · 4 · 5) |
| 1, readability | 4.67 (4 · 5 · 5) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) |
| 2, clarity | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 3, ease of use | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.33 (2 · 2 · 3) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 3.67 (4 · 5 · 2) | 2.33 (3 · 3 · 1) | 2.67 (2 · 2 · 4) | 2.67 (2 · 2 · 4) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 3.33 (3 · 4 · 3) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |

Rater 1's report gave no score on criterion 6; asked for that row alone, it scored it from its own counts ([`ratings/rater1_scores.md`](ratings/rater1_scores.md), last section).

## Strong and weak points

- **pieces.** Strong: its lines of a raise and of a warning name the expectation and what came (3 of 3). The rater's additions brought no new finding of either type checker (3 of 3). Its smallest tests are as short as pytest's (3 of 3). A `raises` refused for its type alone names its fix (raters 1 and 2). Weak: the line of seed 1 shows the `with`, not the call that did not raise (raters 1 and 2). The form forces a `match=` that the original `test_invalid_format` lacks (rater 3). A `raises` of the type alone, as the original has, is refused (rater 2).
- **main.** Strong: seed 2 prints `expected`, `reading`, the first character that differs, and the inputs (3 of 3). Seed 1 names the call that did not raise (3 of 3). Weak: seed 3 never says "warning", and an `IndexError` follows (3 of 3); `expected 1` misstates a check of `>= 1` (raters 1 and 3). The click port checks no category, and reads only the first warning (3 of 3). `got = None` before a `try` costs lines and a finding of each type checker (3 of 3). `seen[0].category is UserWarning` is refused (raters 1 and 3), and its hint does not lead to `isinstance` (rater 3).
- **pytest.** Strong: the easiest to extend (3 of 3). Weak: the diff of seed 2 has no labels (3 of 3); ids such as `format2` (raters 2 and 3).
- **oxitest.** Strong: the most faithful port, and its assert messages state the intent (3 of 3). Weak: each failure opens in oxitest's own frames (3 of 3); `Fixture[T]` fails both type checkers on each use (3 of 3); `-vv` prints only dots (3 of 3).

Both forms share the rest: `writer=use(writer)` 18 to 20 times, a rules sheet of 239 or 247 lines, and a runner of about 3,550 lines (3 of 3); `@before(reset_logger)` 8 or 9 times (raters 2 and 3).

## What this round chose

- **Each warning that matches is the expected one,** in "pieces": click gives its warning two or three times inside one `invoke`, and the base form fails click's own test on the second.
- **A warning that the test does not expect is a note, not a failure,** in both versions; the base form fails it, and purba's `main` lets the case pass and prints the warning on stderr.
- **"main"'s click port checks `len(seen) >= 1` before it reads `seen[0]`.** Seed 3's line of "main" is that check's; without it, seed 3 shows the `IndexError` alone.
- **The words "did not warn it"** are this build's, made after the line of a `try` of one path.
- **The test of click is click `656c391b`'s, L3927-L3943, run on click 8.5.1;** click's own `filterwarnings = error` is not carried.

## Rough edges of this build

- **A smallest click test failed its first run in both forms** with `[file-left-in-tree] the case made or changed app/click/__pycache__/_textwrap.cpython-312.pyc`, and passed its second (3 of 3). loguru and click sit under `app/` so that a seed can edit them, and the runner watches the tree.
- **A change of the warning filters is a failure, `✗ hook`, and not a refusal,** though `FORM.md` names it the test's fault (rater 2, in "pieces"). In "main", the probe W3 shows the same, and blames the line of the `catch_warnings`, not the line of the filter ([`probes/output.txt`](probes/output.txt)).
- **The notes of the oxitest port** say the type checkers are clean, which holds for loguru's file alone (3 of 3), and name `tests/__fixtures__.py` for the file at `tests/loguru/__fixtures__.py` (raters 1 and 3).
- **The runner of "main" still holds `raises` and `warns` in its `EXPECTERS`,** though its `cases.py` has neither (rater 1).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "main" of the rating of the undo line with the suggestion](../rating-1575/forms/main); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`probes/run.sh`](probes/run.sh), with [`probes/output.txt`](probes/output.txt) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 8.5.1 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), and in "main" from [`ports/main`](ports/main); click's one test from [`ports/`](ports); each version passes 21 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) |
| the prompt | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md) |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
