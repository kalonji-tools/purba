# The blind rating of a refusal of a check that reads only an input that no act can change, beside a run that lets it pass. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and differ in what a check does that reads only inputs that no act can change.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater made three seeds, each alone, as [the prompt](ratings/RATER_PROMPT.md) says, and scored the criteria.

**A round compares only with itself.**

## The versions

| | "main" | "immutable-input" |
|---|---|---|
| a check that reads only inputs that no act can change | runs, and holds or fails on its values | a project error of its case, `[immutable-input] line 16 reads decl, a str that no act can change; read what the act made` |
| what counts | | an input of the test that holds a `str`, `bytes`, `int`, `float`, `bool` or `None`, or a tuple of these at any depth, judged by its value at the reading, so a fixture's value counts too; a builtin is no read, except `open`; a name that the test assigns again is no input |
| the way out | | `# purba: suppress[immutable-input] <reason>` above the test's `def`; the check still runs |

Both versions drop a rule of the form they start from, which purba's `main` does not hold: before the run, it refused a check that reads only inputs to which the case or a default gives a `str`, a number, a `bool`, `bytes`, `None` or a tuple.
[The rating of a warning that the test does not expect](../rating-1631) ran both its forms with that rule.
Before the rating, [`probes/`](probes) ran each rule of each version; [`probes/output.txt`](probes/output.txt) holds what each printed.

## The seeds

The lines are those of [`ratings/seed.py`](ratings/seed.py).
Seeds 1 and 2 edit click's `core.py` under `app/`; seed 3 edits the click test of each port.
Every port kept the original's last line, `assert decl.lower() == expect`, and the port of "immutable-input" suppressed its check, so seed 3 also removes that suppression.

| seed | pytest | oxitest | "main" | "immutable-input" |
|---|---|---|---|---|
| 1, the warning names the casefold of the name | exit 0, `24 passed` | exit 0, `24 passed` | exit 0, `24 passed` | exit 0, `24 passed · … · 4 suppressed` |
| 2, click lower cases an explicit name | exit 1, `Failed: DID NOT WARN. No warnings of type (<class 'DeprecationWarning'>,) were emitted.` | exit 1, `└ No warning of type 'DeprecationWarning' was raised` | exit 1, ``✗ mixed_case › warns … the `warns` at line 10 expects DeprecationWarning matching 'lower cases an explicit name', and the statement did not warn it`` | exit 1, the same `✗` lines, and `! line 10 suppresses immutable-input, which test_unnormalized_explicit_name_deprecated does not break` |
| 3, the original's last line, with no suppression | exit 0, `24 passed` | exit 0, `24 passed` | exit 0, `24 passed` | exit 1, `project error: [immutable-input] line 16 reads decl, a str that no act can change; read what the act made`, in each of 4 cases |

## The scores

Criterion 9, the verdict meant, comes first, scored on seeds 1 and 2; criterion 8, what the line tells, is scored on seed 3 only where the run does not pass. 5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | main | immutable-input |
|---|--:|--:|--:|--:|
| 9, seed 1 | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) |
| 9, seed 2 | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 8, seed 3 | passes | passes | passes | 4.00 (4 · 4 · 4) |
| 1, readability | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.33 (4 · 3 · 3) | 3.33 (4 · 3 · 3) |
| 2, clarity | 3.00 (3 · 3 · 3) | 4.33 (4 · 5 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3, ease of use | 3.67 (3 · 4 · 4) | 3.67 (4 · 4 · 3) | 3.67 (4 · 3 · 4) | 3.67 (4 · 3 · 4) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 2.33 (2 · 3 · 2) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 4.00 (4 · 4 · 4) | 2.67 (3 · 3 · 2) | 2.33 (2 · 2 · 3) | 2.33 (2 · 2 · 3) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 3.33 (4 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 7, fidelity | the reference | 3.33 (3 · 4 · 3) | 4.67 (4 · 5 · 5) | 4.33 (4 · 5 · 4) |

## Strong and weak points

- **immutable-input.** Strong: on seed 3 the line says what is wrong and gives two ways out (3 of 3); it is the only version that flags that the original's last line tests no code of click (raters 1 and 2). Weak: "read what the act made" names no value to read, such as `param.name` or `caught.value` (3 of 3); the refused check prints again as `✓` under its `!` (3 of 3); the original's own last line needs a suppression line of about 150 characters, which seed 2 then reports as a project error (3 of 3); four `⚠ suppressed` lines on every run (rater 1).
- **main.** Strong: the test bodies are the original's, word for word (3 of 3); each check prints with its value (raters 1 and 2); a mistyped input gets "did you mean 'expect'?" (raters 1 and 3); the click file is 14 lines (raters 1 and 2), the shortest of the four (rater 2). Weak: a runner of 3604 lines and a rules sheet of 248 (3 of 3); `writer=use(writer)` in each loguru case (3 of 3).
- **pytest.** Strong: the shortest and best-known files, minimum tests of 3 to 5 lines, and `DID NOT WARN` on seed 2 (3 of 3). Weak: no assert messages, ids such as `format2`, and fixtures out of sight of the test file (3 of 3); 9 errors of pyright stand (3 of 3).
- **oxitest.** Strong: neither checker finds anything, before or after the raters' additions, and each assert states its intent (3 of 3). Weak: a dataclass for each set of cases, a `TYPE_CHECKING` shim and ignore comments (3 of 3); the loguru tests lose warnings-as-errors (3 of 3), and a click test that leaves out `WarnCapture` passes a warning (raters 1 and 3); one collection error runs no test at all, `collected 0 items` (3 of 3).

All four versions share both verdicts: on seed 1 each passes, as no port reads the name that the warning gives, and on seed 2 each fails at the `warns` (3 of 3).
Both forms print the wrong name, `naming 'οδοσ' instead`, on a `✓` line of seed 1 (3 of 3).

## What this round chose

- **The click test is click `656c391b`'s, L202-L217,** run on click 9.0.0.dev0 from that commit, the only test of the scan of the rating issue that the form runs as written.
- **pytest carries click's and loguru's own `filterwarnings = ["error"]`** ([`ports/pytest/pyproject.toml`](ports/pytest/pyproject.toml)), as in [the rating of a warning that the test does not expect](../rating-1631).
- **Seed 3 also removes a suppression of the line.** The person picked it before the raters ran: as the rating issue wrote it, seed 3 changed no port.
- **One rule line of the `FORM.md` of "immutable-input" changed after its port.** It said that such a check "fails its case", where the runner counts the case as refused; it now says "is a project error of its case", as the rule of a warning does, and the quote in the port's notes follows it.
- **oxitest's port checks that the test gives one warning** (`len(warn.warnings) == 1`), its porter's stand-in for `filterwarnings = ["error"]`; it was kept as written.

## Rough edges of this build

- **In "immutable-input", after the act fails, the suppression is a project error that "does not break"** (seed 2, 3 of 3), since a blocked check is never read.
- **In "immutable-input", a refused check is read too,** so it prints `!` and then `✓` (3 of 3).
- **A check that reads `open(path)` gives a `ResourceWarning`, a project error `[unexpected-warning]` in both forms,** so the exception for `open` rarely counts; the probe suppresses it.
- **In both forms, a warning from the code under test makes its case refused, not failed** (3 of 3), and a `NameError` in the act makes it failed (raters 2 and 3).
- **Both forms accept `assert click.Option([...]).name == "foo"`,** a reading that acts (rater 2).
- **oxitest's `__fixtures__.py` says "see NOTES.md", and the notes hold click's port alone** (rater 2), as in the rating of a warning that the test does not expect: the build copies the notes of loguru's port into no folder.
- **Rater 3 ran `ls` and `wc` on the venv's packages,** outside its folder, and says that it used neither in a score.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "unexpected-warning" of the rating of a warning that the test does not expect](../rating-1631/forms/unexpected-warning); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`probes/run.sh`](probes/run.sh), with [`probes/output.txt`](probes/output.txt) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 9.0.0.dev0 at `656c391b` ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), the forms' from its `none/`; click's test from [`ports/`](ports), each written by a fresh context that read only its version's rules; each version passes 24 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) |
| the prompt | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md) |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
