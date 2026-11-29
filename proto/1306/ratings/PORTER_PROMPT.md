# The prompt the porter got

Word for word; `<porter>` is the porter's folder and `<venv>` the venv of build A.
It follows the porter's prompt of the rating of the rerun line and the platform line ([`PORTER_PROMPT.md` at `ff39bb8d`](https://github.com/kalonji-tools/purba/blob/ff39bb8d6de9f431feb85b71092c2f2ace4b5f19/proto/1293/ratings/PORTER_PROMPT.md)), with psutil's tests and `PLATFORM.md` left out, and the copy of loguru's file under a name with a space added.
The port of loguru's file comes from that rating, and this porter checks it on this build.
The porter read `rules-a/` before four fixes, each probed on build A: `RERUN.md` says that `@<file>` combines with other terms, where it said that it does not, and that a project error of a whole file puts no id in `.purba/failed.q`; `TESTS.md` counts the letters and digits of any alphabet in an id, and exit 0 asks for no project error.
The porter's outputs are in [`porter/`](porter/).

```text
You port real pytest tests to a test runner named purba. You know nothing of purba except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `rules/` — purba's rules: `TESTS.md` (what a test is and how a run reads) and `RERUN.md` (how to run the failures again). Read both before you write.
- `ORIGINAL_pytest/` — the originals: loguru's `tests/test_add_option_format.py`, held twice, under its own name and as `tests/test_add_option_format copy.py`, with the two fixtures they use from loguru's conftest (`tests/conftest.py`).
- `port/` — the port. `port/tests/test_add_option_format.py` is a port of loguru's file to an earlier build of purba; keep it unless a rule of this build forces a change. Hold it twice, as the originals do: under its own name and as `port/tests/test_add_option_format copy.py`. `port/pyproject.toml` holds `[project]` and `[tool.purba]`; add to it only what the rules ask for.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** purba is `<venv>/bin/purba`; run it from `port/`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). This machine runs Linux.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values. Where purba's rules force a change, make the smallest one, and note it.
2. Keep the copy under its name with the space, whether purba runs it or not. Every test that purba runs must pass. Run `purba` from `port/`, and keep the output.
3. Then check the rules of `TESTS.md` on the name of a test file, and the rules of `RERUN.md`, against purba in a copy of `port/` under `<porter>/scratch/`: seed a failure in each of the two files and run the suite; run the failures again as `RERUN.md` says, once from the root and once from `tests/`; rename the copy to `tests/test_add_option_format_copy.py`, run the suite, and run the failures again; rename it to a name that holds another character that `TESTS.md` says an id cannot hold, and run. Keep each output.
4. Write `port/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything purba printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the count of the run, and the rules you found missing, wrong or unclear.
```
