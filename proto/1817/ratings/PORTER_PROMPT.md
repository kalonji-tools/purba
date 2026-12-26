# The prompts the porters got

The porter prompt of [the rating of a reset at the top of the module](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/PORTER_PROMPT.md), rewritten for the files of this rating and for purba as the runner.
Each version had its own porter, in a fresh context.
[`build_porter.sh`](build_porter.sh) made each porter's folder and venv.

`<porter>` is `/tmp/claude-1817/porter-sync/` or `/tmp/claude-1817/porter-async/`, and `<venv>` is `/tmp/claude-1817/venv-porter-sync` or `/tmp/claude-1817/venv-porter-async`.
For oxitest, `<porter>` is `/tmp/claude-1817/porter-oxitest/`, `<venv>` is `/tmp/claude-1817/venv-porter-oxitest`, and `<docs>` is `/tmp/claude-1817/oxitest-docs/`.

## Each purba version

```text
You port a real pytest test file to a test form whose runner is the `purba` command. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `<porter>`
- `form/` — the form: its rules, `FORM.md`, and `tests/` for the port. `tests/loguru/` already holds a port of loguru's `test_add_option_format.py`; do not change it. Read `FORM.md` whole before you write. `FORM.md` names a runner `run.py` and a module `cases.py`: here the runner is `<venv>/bin/purba`, and a test imports from `purba`.
- `ORIGINAL_pytest/` — the originals, one project. Yours is loguru's `tests/loguru/test_coroutine_sink.py`. `tests/loguru/conftest.py` holds what loguru's files take from their project's conftest.
You may also read the `.py` and `.pyi` files of the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>form && <venv>/bin/purba`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru.

**The port:**
1. Write the port of your file under `form/tests/loguru/`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs. Keep each step that the original runs before each test, in the form's way. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, in each file. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place your port differs from its original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port a real pytest test file to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `<porter>`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, with its fixtures in `tests/loguru/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru format port.
- `ORIGINAL_pytest/` — the originals, one project. Yours is loguru's `tests/loguru/test_coroutine_sink.py`. `tests/loguru/conftest.py` holds what loguru's files take from their project's conftest.
You may also read `<docs>` (oxitest's user docs, under `docs/user/`) and the installed packages in `<venv>`. A docs line `--8<-- "python/tests/docs/….py:name"` includes the part of that file under `<docs>` between the markers `[start:name]` and `[end:name]`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `<venv>/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru.

**The port:**
1. Add the port of loguru's `test_coroutine_sink.py` under `port/tests/loguru/`, and its fixtures where oxitest wants them. Keep what each original checks: the same inputs and the same expected values, and one item for each of the original's 7.
2. Keep each step that the original runs before and after each test, in oxitest's way; where oxitest has none, use the nearest form, and note it.
3. Every item must pass, the format port's too. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## loguru, tests/loguru/test_coroutine_sink.py` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```

## The second port of "async" and of oxitest

Each of the three porters kept all seven tests sync, each test running its own loop, as the original does. [`ports/first/`](../ports/first) holds the first port of "async" and of oxitest. The porter of "async" and the porter of oxitest each got this second message, in the same context. `<file>` is `form/tests/loguru/test_coroutine_sink.py` for "async", and `port/tests/loguru/test_coroutine_sink.py` for oxitest.

```text
Port the coroutine file again, this time with `async def` tests wherever the form allows them.

The original runs each coroutine inside a sync test because pytest cannot run an `async def` test. Rewrite <file> so that each test is an `async def` test that awaits its coroutine wherever the form lets it. Keep a test sync only where it must run a loop of its own. The same rules as before apply: the same inputs and expected values, one case for each pytest item, every case passes, and you may write only in <porter>. Then rewrite OUTPUT.txt, CHECKERS.txt and NOTES.md. NOTES.md must say which tests stay sync and why, and what each `async def` test checks less, more or in another way than its original.
```

The message to the oxitest porter said "oxitest" for "the form", "item" for "case", kept `strict = "abort"` and the format port unchanged, and asked it to replace its own section of `NOTES.md`.
