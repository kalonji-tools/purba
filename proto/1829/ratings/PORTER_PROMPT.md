# The prompts the porters got

The porter prompts of [the rating of an `async def` test](https://github.com/kalonji-tools/purba/blob/d2536997/proto/1817/ratings/PORTER_PROMPT.md), rewritten for cashews' file.
Each version had its own porter, in a fresh context.
[`build_porter.sh`](build_porter.sh) made each porter's folder and venv.

## "candidate"

```text
You port a real pytest test file to a test form whose runner is the `purba` command. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `/tmp/claude-1829/porter-candidate/`
- `form/` — the form: its rules, `FORM.md`, and `tests/` for the port. `tests/loguru/` already holds a port of loguru's `test_add_option_format.py`; do not change it. Read `FORM.md` whole before you write. `FORM.md` names a runner `run.py` and a module `cases.py`: here the runner is `/tmp/claude-1829/venv-porter-candidate/bin/purba`, and a test imports from `purba`.
- `ORIGINAL_pytest/` — the originals, one project. Yours is cashews' `tests/cashews/test_add_prefix.py`. `tests/cashews/conftest.py` holds what it takes from its project's conftest. `pytest.ini` runs its async tests and fixtures through pytest-asyncio, in auto mode.
You may also read the `.py` and `.pyi` files of the installed packages in `/tmp/claude-1829/venv-porter-candidate`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd /tmp/claude-1829/porter-candidate/form && /tmp/claude-1829/venv-porter-candidate/bin/purba`. pytest is `/tmp/claude-1829/venv-porter-candidate/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python /tmp/claude-1829/venv-porter-candidate/bin/python tests`. The venv has cashews and loguru.

**The port:**
1. Write the port of your file under `form/tests/cashews/`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs. Keep each step that the original runs before and after each test, in the form's way. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, in each file. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place your port differs from its original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port a real pytest test file to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `/tmp/claude-1829/porter-oxitest/`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, with its fixtures in `tests/loguru/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru format port.
- `ORIGINAL_pytest/` — the originals, one project. Yours is cashews' `tests/cashews/test_add_prefix.py`. `tests/cashews/conftest.py` holds what it takes from its project's conftest. `pytest.ini` runs its async tests and fixtures through pytest-asyncio, in auto mode.
You may also read `/tmp/claude-1829/oxitest-docs/` (oxitest's user docs, under `docs/user/`) and the installed packages in `/tmp/claude-1829/venv-porter-oxitest`. A docs line `--8<-- "python/tests/docs/….py:name"` includes the part of that file under `/tmp/claude-1829/oxitest-docs/` between the markers `[start:name]` and `[end:name]`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `/tmp/claude-1829/venv-porter-oxitest/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `/tmp/claude-1829/venv-porter-oxitest/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python /tmp/claude-1829/venv-porter-oxitest/bin/python tests`. The venv has cashews and loguru.

**The port:**
1. Add the port of cashews' `test_add_prefix.py` under `port/tests/cashews/`, and its fixtures where oxitest wants them. Keep what each original checks: the same inputs and the same expected values, and one item for each of the original's 16.
2. Keep each step that the original runs before and after each test, in oxitest's way; where oxitest has none, use the nearest form, and note it.
3. Every item must pass, the format port's too. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## cashews, tests/cashews/test_add_prefix.py` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```
