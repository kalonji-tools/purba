# The prompts the porters got

The porter prompt of the rating of a test with cases that keeps no default ([`PORTER_PROMPT.md`](../../rating-1457/ratings/PORTER_PROMPT.md)), rewritten for the files of this rating.
Each form had its own porter, in a fresh context, with the same text.
The oxitest porter got the second prompt.

`<porter>` is the porter's folder, `porter-one/`, `porter-any/` or `porter-oxitest/`, which [`build_porter.sh`](build_porter.sh) makes, `<venv>` the porter's own venv ([`mkvenv.sh`](mkvenv.sh)), and `<docs>` oxitest's user docs.

## Each form

```text
You port two real pytest test files to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and `tests/` for the port. `tests/loguru/` already holds a port of loguru's `test_add_option_format.py`; do not change it. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`. Run them from `examples/` with `PYTHONPATH=src <venv>/bin/python ../form/run.py .`
- `ORIGINAL_pytest/` — the originals, one project. Yours are openfisca-survey-manager's `tests/openfisca/test_write_parquet.py` and `tests/openfisca/test_add_survey_to_collection.py`, each cut to one test. The test of the second file reads the file that the test of the first file writes, and `pytest-order` runs it after that test.
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has openfisca-survey-manager and loguru.

**The port:**
1. Write the port of the two openfisca files under `form/tests/openfisca/`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each of the two items that pytest runs. Keep the second test starting from what the first test wrote. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, loguru's too. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place the port of openfisca differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port two real pytest test files to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, with its fixtures in `tests/loguru/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru port.
- `ORIGINAL_pytest/` — the originals, one project. Yours are openfisca-survey-manager's `tests/openfisca/test_write_parquet.py` and `tests/openfisca/test_add_survey_to_collection.py`, each cut to one test. The test of the second file reads the file that the test of the first file writes, and `pytest-order` runs it after that test.
You may also read `<docs>/` (oxitest's user docs) and the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `<venv>/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has openfisca-survey-manager and loguru.

**The port:**
1. Add the port of the two openfisca files under `port/tests/openfisca/`, and their fixtures where oxitest wants them. Keep what each original checks: the same inputs and the same expected values, and one item for each of the original's 2.
2. Keep the second test starting from what the first test wrote, in oxitest's way; where oxitest has none, use the nearest form, and note it.
3. Every item must pass, the loguru port's too. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## openfisca, tests/openfisca/` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```
