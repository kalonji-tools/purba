# The prompt the porter got

Word for word; `<porter>` is the porter's folder and `<venv>` the venv of build A.
It follows the porter's prompt of the rating of the implicit root ([`PORTER_PROMPT.md` at `5945acb0`](https://github.com/kalonji-tools/purba/blob/5945acb02c9f9edcc526ef9d21d0d8dee402105f/proto/1245/ratings/PORTER_PROMPT.md)).
The port of loguru's file comes from that rating, and this porter checks it on this build.
The porter read `rules-a/` before four fixes, each probed on build A: `TESTS.md` gained the failed relative import, an `if` that goes one way only in place of "whichever way it goes", and a private name read in a helper; `PLATFORM.md` narrowed `0 cases` to a path, and says that purba reads only the key of its own system.
The porter's outputs are in [`porter/`](porter/).

```text
You port real pytest tests to a test runner named purba. You know nothing of purba except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `rules/` — purba's rules: `TESTS.md` (what a test is and how a run reads), `RERUN.md` (how to run the failures again), `PLATFORM.md` (how a test file runs on one system only). Read all three before you write.
- `ORIGINAL_pytest/` — the originals: loguru's `tests/test_add_option_format.py` with the two fixtures it uses from loguru's conftest (`tests/conftest.py`), and three tests of psutil under `tests/sysinfo/`: two in `test_linux.py`, one in `test_osx.py`, and the helpers they import in `__init__.py`. psutil skips each of these files on the other system with a `skipif` on a base class.
- `port/` — the port. `port/tests/test_add_option_format.py` is a port of loguru's file to an earlier build of purba; keep it unless a rule of this build forces a change. Write the port of psutil's tests under `port/tests/sysinfo/`, with the same file names. `port/pyproject.toml` holds `[project]` and `[tool.purba]`; add to it only what the rules ask for.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** purba is `<venv>/bin/purba`; run it from `port/`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). This machine runs Linux.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values. Where purba's rules force a change, make the smallest one, and note it.
2. Port psutil's guard by system as `PLATFORM.md` says, not as a skip inside a test. The macOS test cannot pass on this machine; it must not run here.
3. Every test in the port that runs on Linux must pass on purba. Run `purba` from `port/`, and keep the output.
4. Then check the rules of `RERUN.md` and `PLATFORM.md` against purba in a copy of `port/` under `<porter>/scratch/`: seed two failures and run the failures again as `RERUN.md` says, once from the root and once from `tests/`; fix one and run them again; run one test that passes and look for the file; make `.purba/` unwritable and run a failing test; and run a query that names only the macOS file. Keep each output.
5. Write `port/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything purba printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the count of the run, and the rules you found missing, wrong or unclear.
```
