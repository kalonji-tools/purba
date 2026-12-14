# The prompts the porters got

The porter prompts of the rating of a reset at the top of a module ([`PORTER_PROMPT.md`](../../rating-1493/ratings/PORTER_PROMPT.md) on `proto/1493-reset-at-module-top`), rewritten for the files of this rating.
Each porter worked in a fresh context.
The form's porter got the rules, runner and `cases.py` of the form of the sketch, because a port that passes is the same in each form.
It got the loguru format port of [the rating of a test with cases that keeps no default](../../rating-1457/benchmark/none/tests/loguru/test_add_option_format.py), and ported `test_activation.py`.
The oxitest porter got the second prompt.

`<porter>` is the porter's folder, `porter-form/` or `porter-oxitest/`, which [`build_porter.sh`](build_porter.sh) makes, `<venv>` the porter's own venv ([`mkvenv.sh`](mkvenv.sh)), and `<docs>` oxitest's user docs.

## The form

```text
You port a real pytest test file to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and `tests/` for the port. `tests/` already holds a port of loguru's `test_add_option_format.py`; do not change it. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`. Run them from `examples/` with `PYTHONPATH=src <venv>/bin/python ../form/run.py .`
- `ORIGINAL_pytest/` — the originals, one project in loguru's own layout, where `tests/` is a package. Yours is loguru's `tests/test_activation.py`. `tests/conftest.py` holds the fixtures that loguru's files take from their project's conftest.
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru.

**The port:**
1. Write the port as `form/tests/test_activation.py`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs (33). Keep each step that the original runs before each test, in the form's way. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, in each file. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place your port differs from its original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port a real pytest test file to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, with its fixtures in `tests/loguru/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru format port.
- `ORIGINAL_pytest/` — the originals, one project in loguru's own layout, where `tests/` is a package. Yours is loguru's `tests/test_activation.py`. `tests/conftest.py` holds the fixtures that loguru's files take from their project's conftest.
You may also read `<docs>/` (oxitest's user docs) and the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `<venv>/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru.

**The port:**
1. Add the port of `test_activation.py` under `port/tests/loguru/`, and its fixtures where oxitest wants them. Keep what each original checks: the same inputs and the same expected values, and one item for each of the original's 33.
2. Keep each step that the original runs before and after each test, in oxitest's way; where oxitest has none, use the nearest form, and note it.
3. Every item must pass, the format port's too. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## loguru, tests/loguru/test_activation.py` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```
