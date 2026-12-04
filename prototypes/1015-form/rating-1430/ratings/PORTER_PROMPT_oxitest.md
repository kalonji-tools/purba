# The prompt the oxitest porter got

The loguru file's oxitest port comes unchanged from the 1015 rating.
This porter added platformdirs' test to it, with the same brief as [the form's porter](PORTER_PROMPT_form.md) where it fits.

`<porter>` is the porter's folder, which [`build_porter.sh`](build_porter.sh) makes, `<venv>` the shared venv, and `<docs>` oxitest's user docs.

```text
You port one real pytest test to oxitest 4.0.0, a Python test runner. Learn oxitest from its user docs and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `port/` — an oxitest project that already holds a port of loguru's `test_add_option_format.py`, its fixtures in `tests/__fixtures__.py`, and its `NOTES.md`. Do not change the loguru port.
- `ORIGINAL_pytest/` — the originals, one project. Yours is platformdirs' `tests/test_unix.py`, cut to the one test `test_place_file_with_use_site_for_root_keeps_site_dir_readable`, the fixture `uid` whose input each case sets, and the file's autouse fixture; `tests/conftest.py` holds the fixture `root_owned_paths` that it uses.
You may also read `<docs>/` (oxitest's user docs). Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run from `port/`: `<venv>/bin/oxitest -vv --color=never`; `pyproject.toml` sets `strict = "abort"`, keep it. pytest is `<venv>/bin/pytest`, if you want to run the original (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `port/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has platformdirs and pytest-mock.

**The port:**
1. Add `port/tests/test_unix.py`, and its fixtures where oxitest wants them. Keep what the original checks: the same inputs and the same expected values, and one item for each of the original's 4.
2. The test sets the input of its fixture `uid` from each case (`indirect=True`). Keep `uid` a fixture whose input a case sets, in oxitest's way; where oxitest has none, use the nearest form, and note it.
3. Every item must pass, the loguru port's too. Keep the run's output in `port/OUTPUT.txt`, and the two type checkers' output in `port/CHECKERS.txt`, each with its command.
4. Add a section `## platformdirs test_unix.py` to `port/NOTES.md`, under 300 words: each place the port differs from the original and why; each oxitest rule or doc you found missing, wrong or unclear, with the output that showed it.

**Report** (your final answer, under 250 words): the files you wrote, the counts of the run, and what you found missing, wrong or unclear.
```
