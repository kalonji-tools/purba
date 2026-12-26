# The prompt each rater got

The prompt of [the rating of `raises` and `warns`](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/RATER_PROMPT.md), with these changes:

- loguru's two files, with no click, and no code under test in the folder: the code under test is loguru 0.8.0 in the venvs.
- The seven criteria score the coroutine file alone. The format file is the same in the two purba ports, so it gets no score.
- Criterion 3 comes first, and the rating adds no criterion: no criterion 8.
- Three seeds in the coroutine file, from [the spec](https://github.com/kalonji-tools/purba/issues/1817). Seed 3 names the shape of the test, not a version.
- The case of criterion 3 and the behaviour of criterion 6 from the spec.
- A venv for each purba port, and reading in a venv narrowed to its `.py` and `.pyi` files, as in [the rating of the nearest name](https://github.com/kalonji-tools/purba/blob/c8f7d91e862f9989987e87ece684ba481c34a3b7/proto/1732/ratings/RATER_PROMPT.md).

`<eval>` is `/tmp/eval-loguru-c7`; raters 2 and 3 got `rater2/` and `rater3/`, and their letters.

```text
You are one of three independent reviewers. Two real pytest test files from loguru, `test_add_option_format.py` (8 test functions, 20 items) and `test_coroutine_sink.py` (7 test functions, 7 items), have been ported into three other Python test forms. Score all four versions on the coroutine file. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and what they use from their project's conftest.
- `PORT_B/`, `PORT_D/` and `PORT_T/` — the three ports. Each version is one project that holds both files under `tests/loguru/`. Each has its own `RUN.md` (the exact run command, and the type checkers' commands), `OUTPUT.txt` (what the run printed, and its exit code), `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`), and run by the `purba` command.
You may also read the `.py` and `.pyi` files of the packages installed in the venvs that the `RUN.md` files name. Do not read other paths or other files, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each venv has pytest 9.2.0 and loguru 0.8.0, the code under test; the original and one port share a venv that also has oxitest 4.0.0. Do not install anything. Run things; do not rate from reading alone.

**What you score.** Score each version on `tests/loguru/test_coroutine_sink.py` alone. `test_add_option_format.py` is there so that each version runs a whole project; it gets no score.

**The three seeds.** In each version, in a copy of its folder, make each of these changes in `tests/loguru/test_coroutine_sink.py`, each alone. Run it, and keep what the runner printed and its exit code.
1. In the coroutine sink `async_writer` (or the name the port gives it), print each message twice: `print(msg + msg, end="")`. Note: the code changed, and the tester meant the run to fail.
2. In `test_coroutine_function`, delete the `await` before `logger.complete()`. Note: the tester forgot an `await`, and meant the test to pass.
3. In `test_coroutine_function`, write the test in the other shape. Where the test is a plain `def` that runs its coroutine with `asyncio.run(…)`, make it an `async def` test that awaits the coroutine. Where the test is an `async def` test, run its coroutine with `asyncio.run(…)` inside it, from a nested `async def worker()` where it has none. Note: the tester knows only the other shape, and meant the test to pass.
Where a version has no counterpart of a seed, say so, run the nearest thing you find, and name it. Use what each seed printed as evidence on criteria 2 and 3.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
3. **Ease of use** (first) — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version, in the coroutine file:
   - add one new test: a coroutine sink added with `logger.add(async_writer, format="{message}", catch=False)` gets the messages `"A"`, `"B"` and `"C"` from `logger.info`, and then `logger.remove()` runs before `logger.complete()` is awaited. `remove()` cancels the tasks that the sink has not finished, so nothing prints: stdout and stderr are both empty.
   Then add one new test of your own choosing to the coroutine file.
1. **Readability** — how easily a Python developer who is new to the form scans the ported coroutine file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported coroutine file.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for the behaviour below. Save it under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - `logger.complete()` returns at once when a coroutine sink, added with `logger.add(async_writer, catch=False)`, has no task, and nothing prints to stdout or stderr.
7. **Fidelity** (ports only; the original is the reference) — how much the ported coroutine file still tests what each original test tests, and what it checks less, more or in another way.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criteria 3, 1, 2, 4, 5, 6 and 7, each cell a score (for the original on criterion 7: "reference").
2. For each version, the evidence of each seed: one line per seed, the printed line (quoted, shortened) and the exit code, and what it told you. Then the evidence of each criterion.
3. Per version, 3–5 lines: its strong and its weak points, each with evidence.
4. The minimum-working-test counts.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
