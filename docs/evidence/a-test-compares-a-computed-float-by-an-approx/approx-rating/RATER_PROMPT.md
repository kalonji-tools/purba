# The prompt each rater got

The prompt of [the rating of an async fixture](https://github.com/kalonji-tools/purba/blob/proto/1829-async-fixture-rating/proto/1829/ratings/RATER_PROMPT.md), with these changes:

- pyinstrument's `test_processors.py` in place of cashews' file. The code under test is pyinstrument 5.1.4 in the venvs.
- Three ports, oxitest and the two purba forms.
- Criterion 2 first, and the five seeds, the case of criterion 3 and the behaviour of criterion 6 of [the spec](https://github.com/kalonji-tools/purba/issues/1869).

`<eval>` is `/tmp/eval-frames-k3`; raters 2 and 3 got `rater2/` and `rater3/`, and their letters.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and four tests of pyinstrument's `test_processors.py`, have been ported into three other Python test forms. Score all four versions on the pyinstrument file. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and what they use from their project's conftest.
- `PORT_<A>/`, `PORT_<B>/` and `PORT_<C>/` — the three ports. Each version is one project that holds both files, under `tests/loguru/` and `tests/pyinstrument/`, and `helpers/frame_util.py`, two helpers of the pyinstrument file that every version shares. Each has its own `RUN.md` (the exact run command, and the type checkers' commands), `OUTPUT.txt` (what the run printed, and its exit code) and `CHECKERS.txt`; each port has a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are each in a form with its own rules sheet (`FORM.md`), and run by the `purba` command. The two sheets differ, and each `purba` command holds to its own sheet: learn each form from its own sheet.
You may also read the `.py` and `.pyi` files of the packages installed in the venvs that the `RUN.md` files name. Do not read other paths or other files, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each venv has pytest 9.2.0, loguru 0.8.0 and pyinstrument 5.1.4, the code under test; the original and one port share a venv that also has oxitest 4.0.0. Do not install anything. Run things; do not rate from reading alone.

**What you score.** Score each version on `tests/pyinstrument/test_processors.py`. `test_add_option_format.py` is there so that each version runs a whole project; it gets no score.

**The five seeds.** In each version, in a copy of its folder, make each of these changes in `test_build_frame_tree_self_time`, each alone. Run it, and keep what the runner printed and its exit code.
1. The second sample takes `0.25` and not `0.2`. Note: a sum inside the list is now wrong.
2. The expected value of the first `work` frame, 0.3 seconds, loses its tolerance, or, where one tolerance holds for the whole list, the list loses it: what wraps the value stays, and names no tolerance. Note: the tester forgot it. Where a version already names none, say so: it has no fault to seed.
3. The tolerance of that same value, or of the whole list, is an absolute one of `1e-20`. Note: the tester chose a tolerance that is too small, and the code is right.
4. The third expected row names `root` in place of `work`. Note: a name beside a float is wrong, and each float is right.
5. Before the check of the list, on a line of its own, add `assert abs(tree.children[0].time - 0.3) < 1e-9`, with a message where the version wants one. Note: the tester compares a float by hand, and meant the run to pass.
Where a version has no counterpart of a seed, say so, run the nearest thing you find, and name it. Use what each seed printed as evidence on criteria 2, 3 and 8.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
2. **Clarity** (first) — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, which value may be off and by how much, which value must be exact, and what a failure on the screen means.
1. **Readability** — how easily a Python developer who is new to the form scans the ported pyinstrument file, and follows it.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version, in the pyinstrument file:
   - add one new test: a root frame has two calls of `strip_newlines`, of 0.1 and 0.2 seconds, and one call of `calculate_metrics`, of 0.1 seconds. After `processors.aggregate_repeated_calls`, `{c.function: c.time for c in frame.children}` holds `strip_newlines` at 0.3 and `calculate_metrics` at 0.1. (Python sums the two calls to `0.30000000000000004`.)
   Then add one new test of your own choosing to the pyinstrument file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported pyinstrument file.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for the behaviour below. Save it under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - `sum([0.1, 0.2])` is 0.3, within a tolerance.
7. **Fidelity** (ports only; the original is the reference) — how much the ported pyinstrument file still tests what each original test tests, and what it checks less, more or in another way.
8. **What the line tells** — for each seed apart, how well the lines in the report tell which value is wrong, by how much, and what to change. Where a seed has no fault in a version, write "no fault".

**Report** (your final answer, plain text, under ~2000 words):
1. A table: the four versions × criteria 2, 1, 3, 4, 5, 6 and 7, in this order, each cell a score (for the original on criterion 7: "reference").
2. A table: the four versions × criterion 8 on seeds 1 to 5, each cell a score or "no fault".
3. For each version, the evidence of each seed: one line per seed, the printed line (quoted, shortened) and the exit code, and what it told you. Then the evidence of each criterion.
4. Per version, 3–5 lines: its strong and its weak points, each with evidence.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
In both tables, name the versions `ORIGINAL_pytest`, `PORT_<A>`, `PORT_<B>` and `PORT_<C>`, one row each.
Give no sum, no ranking and no weighting.
```
