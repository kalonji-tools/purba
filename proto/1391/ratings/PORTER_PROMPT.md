# The prompts the two porters got

Each porter ports the two tests that carry a `skipif`. The port of loguru's `test_add_option_format.py` is the one of the 1383 rating, for each runner, so no porter wrote it.

`<porter>` is the porter's folder, which [`build_porter.sh`](build_porter.sh) makes, and `<venv>` the shared venv.

## purba

```text
You port two real pytest tests to a test runner named purba. You know nothing of purba except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `rules/` — purba's rules: `TESTS.md` (what a test is and how a run reads), `QUERY.md`, `SKIP_IF.md`. Read all three before you write.
- `ORIGINAL_pytest/` — the originals, from loguru: `tests/test_filesink_watch.py` (one test, skipped on Windows) and `tests/test_template_strings.py` (one test, skipped before Python 3.14), with the conftest they use.
- `port/` — write the port here: `port/tests/test_filesink_watch.py` and `port/tests/test_template_strings.py`. `port/pyproject.toml` is already there.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** purba is `<venv>/bin/purba`; run it from `port/`, e.g. `cd <porter>/port && <venv>/bin/purba tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). The venv runs Python 3.12.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values. Where purba's rules force a change, make the smallest one, and note it.
2. Carry each original's skip over in purba's form, with the same condition and the same reason.
3. Every test in the port must pass or be skipped on purba, as its original is under pytest. Run `purba tests` and keep its output.
4. Write `port/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything purba printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```

## oxitest

```text
You port two real pytest tests to the test runner oxitest 4.0.0. Learn it from its docs and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `docs/` — oxitest's README and user docs.
- `ORIGINAL_pytest/` — the originals, from loguru: `tests/test_filesink_watch.py` (one test, skipped on Windows) and `tests/test_template_strings.py` (one test, skipped before Python 3.14), with the conftest they use.
- `port/` — write the port here: `port/tests/test_filesink_watch.py` and `port/tests/test_template_strings.py`. `port/pyproject.toml` and `port/tests/__fixtures__.py` (an autouse fixture that resets loguru's logger) are already there; keep them as they are.
Do not read other paths, do not use git or the web. Do not install anything. You may read the installed oxitest package under `<venv>/lib/python3.12/site-packages/oxitest/` where the docs fall short.

**Tools:** oxitest is `<venv>/bin/oxitest`; run it from `port/`, e.g. `cd <porter>/port && <venv>/bin/oxitest -vv --color=never`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). The venv runs Python 3.12. `pyproject.toml` sets `strict = "abort"`: keep it.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values. Where oxitest's rules force a change, make the smallest one, and note it.
2. Carry each original's skip over in oxitest's most natural form, with the same condition and the same reason.
3. Every test in the port must pass or be skipped on oxitest, as its original is under pytest. Keep the output of the run.
4. Write `port/NOTES.md`, under 400 words: each place the port differs from the original and why; each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything oxitest printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```
