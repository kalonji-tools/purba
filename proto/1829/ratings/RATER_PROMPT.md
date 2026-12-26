# The prompt each rater got

The prompt of [the rating of an `async def` test](https://github.com/kalonji-tools/purba/blob/d2536997/proto/1817/ratings/RATER_PROMPT.md), with these changes:

- cashews' `test_add_prefix.py` in place of loguru's coroutine file. The code under test is cashews 7.6.0 in the venvs, and pytest-asyncio 1.5.0 runs the original.
- Two ports, oxitest and one purba version.
- The six seeds of [the spec](https://github.com/kalonji-tools/purba/issues/1829), one for each line that it rates. Each names the original's fixtures, and a port's own name stands for each.
- The case of criterion 3 and the behaviour of criterion 6 from the spec.
- Criterion 8, "what the line tells", from [the rating of the lines of an async fixture](https://github.com/kalonji-tools/purba/issues/1558), scored on each seed.

`<eval>` is `/tmp/eval-cashews-a5`; raters 2 and 3 got `rater2/` and `rater3/`, and their letters.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and cashews' `test_add_prefix.py` (8 test functions on 2 backends, 16 items), have been ported into two other Python test forms. Score all three versions on the cashews file. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and what they use from their project's conftest. Its `pytest.ini` runs the async tests and fixtures through pytest-asyncio, in auto mode.
- `PORT_<A>/` and `PORT_<B>/` — the two ports. Each version is one project that holds both files, under `tests/loguru/` and `tests/cashews/`. Each has its own `RUN.md` (the exact run command, and the type checkers' commands), `OUTPUT.txt` (what the run printed, and its exit code), `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). One port is in a form with its own rules sheet (`FORM.md`), and run by the `purba` command.
You may also read the `.py` and `.pyi` files of the packages installed in the venvs that the `RUN.md` files name. Do not read other paths or other files, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each venv has pytest 9.2.0, pytest-asyncio 1.5.0, loguru 0.8.0 and cashews 7.6.0, the code under test; the original and one port share a venv that also has oxitest 4.0.0. Do not install anything. Run things; do not rate from reading alone.

**What you score.** Score each version on `tests/cashews/test_add_prefix.py` and the fixtures that it uses: in the original, `tests/cashews/conftest.py`; in a port, wherever the port puts them. `test_add_option_format.py` is there so that each version runs a whole project; it gets no score.

**The six seeds.** In each version, in a copy of its folder, make each of these changes in the cashews test file or its fixtures, each alone. Run it, and keep what the runner printed and its exit code. The original's names stand for the names that a port gives the same things.
1. In the fixture `cache`, replace `await target.clear()` with `asyncio.run(target.clear())`. Note: the tester ran a coroutine as one does in a sync test, and meant the run to pass.
2. In `test_add_prefix_get`, replace `await cache.get(key="key")` with `asyncio.get_event_loop().run_until_complete(cache.get(key="key"))`. Note: the same, by the loop.
3. Make `test_add_prefix_get` a plain `def`, and drop its `await`. Note: the tester forgot that the test is async.
4. Make the fixture `cache` a plain `def` that returns the coroutine of a new `async def` helper, which holds its old body. Note: a sync fixture forgot to await.
5. Write the fixture of the backend as an async generator: it opens the backend, yields it, and closes it after the `yield`, in a `try`/`finally`, as the original's `raw_backend` does. Note: the tester writes the fixture as in pytest. Where a version already has it so, say so: it has no fault to seed.
6. Add a plain `def` test that takes only `target`, the mock that wraps the backend, and checks that nothing called its `ping`, in the version's way of a check. Note: a sync test meets the async backend alone.
Where a version has no counterpart of a seed, say so, run the nearest thing you find, and name it. Use what each seed printed as evidence on criteria 2, 3 and 8.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
3. **Ease of use** (first) — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version, in the cashews file:
   - add one new test: after `cache.set(key="key", value="value")`, `cache.get(key="key")` gives `"value"`, and the backend that the fixture of the backend opened holds the key `prefix!key` and no key `key` (by its `exists`).
   Then add one new test of your own choosing to the cashews file.
1. **Readability** — how easily a Python developer who is new to the form scans the ported cashews file and its fixtures, and follows them.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported cashews file and its fixtures.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for the behaviour below. Save it under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - `cache.get(key="key")` gives `None` for a key that nobody set.
7. **Fidelity** (ports only; the original is the reference) — how much the ported cashews file still tests what each original test tests, and what it checks less, more or in another way.
8. **What the line tells** — for each seed apart, how well the lines in the report tell what went wrong, which test, fixture or call to change, and what to change. Where a seed has no fault in a version, write "no fault".

**Report** (your final answer, plain text, under ~2000 words):
1. A table: the three versions × criteria 3, 1, 2, 4, 5, 6 and 7, each cell a score (for the original on criterion 7: "reference").
2. A table: the three versions × criterion 8 on seeds 1 to 6, each cell a score or "no fault".
3. For each version, the evidence of each seed: one line per seed, the printed line (quoted, shortened) and the exit code, and what it told you. Then the evidence of each criterion.
4. Per version, 3–5 lines: its strong and its weak points, each with evidence.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
