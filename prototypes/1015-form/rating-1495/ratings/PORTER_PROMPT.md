# The prompts the porters got

The porter prompt of the rating of a reset at the top of the module ([`PORTER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/ratings/PORTER_PROMPT.md) on `proto/1493-reset-at-module-top`), rewritten for the files of this rating.
Each porter worked in a fresh context, one after the other, because the original's server takes a fixed port.
Each porter got the loguru port of [the 1438 rating](../../rating-1438/benchmark), and ported activesoup's file.

`<porter>` is the porter's folder, `porter-form/` or `porter-oxitest/`, which [`build_porter.sh`](build_porter.sh) makes, `<venv>` the porter's own venv ([`mkvenv.sh`](mkvenv.sh)), and `<docs>` oxitest's user docs.

## The form

```text
You port a real pytest test file to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and `tests/` for the port. `tests/test_add_option_format.py` already holds a port of loguru's file, and `NOTES.md` its notes; do not change the loguru port or its section of `NOTES.md`. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`. Run them from `examples/` with `PYTHONPATH=src <venv>/bin/python ../form/run.py .`
- `ORIGINAL_pytest/` — the originals, one project. Yours is activesoup's `tests/test_forms.py`. It takes the fixture `localwebserver` from `tests/conftest.py`, which starts a Flask server in a process of its own on port 60123, and its pages from `tests/test_files/`.
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru, Flask and activesoup.

**The port:**
1. Write the port of activesoup's file under `form/tests/`, with the pages it reads and any other file the form's rules call for. Put activesoup's `LICENSE` (MIT) beside the port as `form/LICENSE.activesoup`: copy it from `ORIGINAL_pytest/LICENSE.activesoup`.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each of the original's 5 tests. Keep each step that the original runs before and after each test, in the form's way: the port must start the server, and stop it. Keep the port number. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, in each file. After a run, no process of the port may be alive, and nothing may listen on port 60123: check it with `ss -ltnp 'sport = :60123'`. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Add a section `## activesoup, tests/test_forms.py` to `form/NOTES.md`, under 400 words: each place your port differs from its original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port a real pytest test file to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, with its fixtures in `tests/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru port.
- `ORIGINAL_pytest/` — the originals, one project. Yours is activesoup's `tests/test_forms.py`. It takes the fixture `localwebserver` from `tests/conftest.py`, which starts a Flask server in a process of its own on port 60123, and its pages from `tests/test_files/`.
You may also read `<docs>/` (oxitest's user docs) and the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `<venv>/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru, Flask and activesoup.

**The port:**
1. Add the port of activesoup's file under `port/tests/`, with the pages it reads, and its fixtures where oxitest wants them. Put activesoup's `LICENSE` (MIT) beside the port as `port/LICENSE.activesoup`: copy it from `ORIGINAL_pytest/LICENSE.activesoup`. Keep what each original checks: the same inputs and the same expected values, and one item for each of the original's 5.
2. Keep each step that the original runs before and after each test, in oxitest's way: the port must start the server, and stop it. Keep the port number. Where oxitest has no such step, use the nearest form, and note it.
3. Every item must pass, the loguru port's too. After a run, no process of the port may be alive, and nothing may listen on port 60123: check it with `ss -ltnp 'sport = :60123'`. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## activesoup, tests/test_forms.py` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```
