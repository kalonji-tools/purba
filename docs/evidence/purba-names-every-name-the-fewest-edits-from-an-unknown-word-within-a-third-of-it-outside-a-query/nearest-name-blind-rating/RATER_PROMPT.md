# The prompt each rater got

The prompt of the rating of the layout of the lines of a breach ([`RATER_PROMPT.md` at `cbe2c863`](https://github.com/kalonji-tools/purba/blob/cbe2c863/prototypes/1015-form/rating-1637/ratings/RATER_PROMPT.md)), with these changes:

- loguru's file alone, with no flaskr, no paste and no runner in the folder.
- Two groups of versions of one runner, `SET_1/` and `SET_2/`, in place of five ports, and a venv for each version.
- Five seeds of a name that the runner does not know or finds near one it knows, in place of four seeds of a replay. Each seed names the group it is for, and carries a note of what the tester meant.
- Criterion 8 in the words of [the spec](https://github.com/kalonji-tools/purba/issues/1732): what the report tells, and a report that refuses nothing scores 5 where the tester made no mistake.
- Two tables in place of one.
- Reading in a venv narrowed to its `.py` and `.pyi` files: the compiled module of each build holds the path of the folder it was built in, and that path names the issue.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`, and their venvs.

```text
You are one of three independent reviewers. A real pytest test file, loguru's `test_add_option_format.py` (8 test functions, 20 items), has been ported to other Python test runners. This round scores no ported file. It scores what each version reports when a tester writes a name that the runner does not know, or a name near one that it knows. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original file, and the fixtures it uses from its project's conftest.
- One `PORT_…/` at the top — a port to another runner, with a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters).
- `SET_1/` — five versions, `PORT_…/`. They hold the same files, and each runs on a build of its own of one runner.
- `SET_2/` — four versions, `PORT_…/`, the same way.
Each version is one project that holds the file under `tests/loguru/`, with its own `RUN.md` (the exact run command) and `OUTPUT.txt` (what that command printed on the version as it is, and its exit code).
You may also read the `.py` and `.pyi` files of the packages installed in the venvs that the `RUN.md` files name. Do not read other paths or other files, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each version has a venv of its own; the original and the port at the top share one. Each venv has pytest 9.2.0 and loguru 0.8.0. Do not install anything. Run things; do not rate from reading alone.

**The seeds.** In a copy of a version's folder, make each change below in `tests/loguru/test_add_option_format.py`, each alone. Run the version with the command of its `RUN.md`, and keep what the runner printed and its exit code. The note of each seed says what the tester meant.
0. For `SET_2/`: change nothing. The note: the tester made no mistake.
1. For `SET_1/`: add at the end of the file

       def db(user2="b", user3="c", user1="a"):
           return user1 + user2 + user3


       def test_db(row=use(db, user4="d")):
           assert row == "abc"

   The note: the tester meant one parameter of `db`, and which one is not known.
2. For `SET_2/`: add at the end of the file

       def toast_bread(slices):
           return ["toast"] * slices

   The note: the tester meant a helper, not a test.
3. For `SET_2/`: add at the end of the file

       def tset_bread():
           assert ["toast"] * 2 == ["toast", "toast"]

   The note: the tester meant a test.
4. For `SET_2/`: put the line `# purba: tag[slwo]` just above `def test_function_format_without_exception`. The project's `pyproject.toml` registers the tags `slow` and `network`. The note: the tester meant `slow`.
Seed the original and the port at the top with each of the five seeds. Where one has no counterpart of a seed, write the nearest fault of its own, say what you wrote, and run it.

**Criterion — score each version 1–5 (5 = best) on each of its seeds, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the report tells** — for each seed, how well the report tells what went wrong and what to change. On a seed where the tester made no mistake, a report that refuses nothing scores 5.

**Report** (your final answer, plain text, under ~1400 words):
1. Two tables, each cell a score. SET_1: the original, the port at the top and the five versions of `SET_1/` × seed 1. SET_2: the original, the port at the top and the four versions of `SET_2/` × seeds 0, 2, 3 and 4.
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened), the exit code, and what it told you. For the original and the port at the top, also the fault you wrote where you wrote one.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
