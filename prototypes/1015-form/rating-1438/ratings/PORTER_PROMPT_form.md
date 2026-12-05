# The prompt the form's porter got

The form's porter prompt of the 1430 rating ([`PORTER_PROMPT_form.md`](../../rating-1430/ratings/PORTER_PROMPT_form.md)), rewritten for one form and for the files of this rating.

`<porter>` is the porter's folder, which [`build_porter.sh`](build_porter.sh) makes, and `<venv>` the shared venv.

```text
You port two real pytest test files to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and an empty `tests/` for the port. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`.
- `ORIGINAL_pytest/` — the originals, one project: loguru's `tests/test_add_option_format.py` with `tests/conftest.py`, which holds the fixtures it uses from loguru's conftest; and dogpile.cache's `tests/test_dbm_backend.py`, cut to four test classes that write one shared dbm file in the working directory, the fixture class they use, and two of their tests. `pyproject.toml` holds the one pytest setting the dogpile file needs.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru and dogpile.cache.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs (28 in all). Where the form's rules force a change, make the smallest one, and note it.
2. The four dogpile classes share one dbm file, and each test writes to it. Keep that file shared by the cases, in the form's way. Where the form's rules make you add or change how the file is set up or cleaned up, say what and why.
3. Every case must pass. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```
