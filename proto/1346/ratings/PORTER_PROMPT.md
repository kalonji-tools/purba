# The prompt the porter got

Word for word; `<porter>` is the porter's folder and `<venv>` the venv of build A.
It is the porter's prompt of the rating of the line of a case whose process purba cannot wait for ([`PORTER_PROMPT.md` at `b3493356`](https://github.com/kalonji-tools/purba/blob/b3493356/proto/1300/ratings/PORTER_PROMPT.md)), word for word.
Only `tests/test_fork_hook_module.py` changed: its test now has two expectations, so that the module's hook takes the fork that reads the second.
The port of loguru's file comes from that rating, and this porter checks it on this build.
The porter's outputs are in [`porter/`](porter/).

```text
You port real pytest tests to a test runner named purba. You know nothing of purba except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `rules/` — purba's rules: `TESTS.md` (what a test is and how a run reads) and `RERUN.md` (how to run the failures again). Read both before you write.
- `ORIGINAL_pytest/` — the originals: loguru's `tests/test_add_option_format.py` with the two fixtures it uses from loguru's conftest (`tests/conftest.py`), and two small tests, `tests/test_fork_hook.py` and `tests/test_fork_hook_module.py`, whose hook of `os.register_at_fork` waits for any child.
- `port/` — the port. `port/tests/test_add_option_format.py` is a port of loguru's file to an earlier build of purba; keep it unless a rule of this build forces a change. Port the two small tests to `port/tests/`, under the same names. `port/pyproject.toml` holds `[project]` and `[tool.purba]`; add to it only what the rules ask for.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** purba is `<venv>/bin/purba`; run it from `port/`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). This machine runs Linux.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values. Where purba's rules force a change, make the smallest one, and note it. Keep each hook of `os.register_at_fork` as the original has it, whether purba runs its test or not.
2. Every other test that purba runs must pass. Run `purba` from `port/`, and keep the output.
3. Then check the rules of `TESTS.md` on a process that purba forks against purba, in a copy of `port/` under `<porter>/scratch/`: run the suite; change each of the two small tests the way the output and the rules lead you, so that purba runs it, and run the suite; seed a failure in loguru's file and in one small test, run the suite, and run the failures again as `RERUN.md` says. Keep each output under `<porter>/scratch/out/`.
4. Write `port/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything purba printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the count of the run, and the rules you found missing, wrong or unclear.
```
