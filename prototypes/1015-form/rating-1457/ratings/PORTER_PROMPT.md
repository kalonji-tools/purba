# The prompt each form's porter got

The porter prompt of the rating of the lines of a leak ([`PORTER_PROMPT_form.md`](../../rating-1438/ratings/PORTER_PROMPT_form.md)), rewritten for the files of this rating.
Each form had its own porter, in a fresh context, with the same text.

`<porter>` is the porter's folder, `porter-stay/` or `porter-none/`, which [`build_porter.sh`](build_porter.sh) makes, and `<venv>` the shared venv.

```text
You port two real pytest test files to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), the code under test in `app/`, and an empty `tests/` for the port. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`. Run them from `examples/` with `PYTHONPATH=src <venv>/bin/python ../form/run.py .`
- `ORIGINAL_pytest/` — the originals, one project: loguru's `tests/loguru/test_add_option_format.py` with its `conftest.py`, which holds the fixtures it uses from loguru's conftest; and flaskr's `tests/flaskr/test_blog.py` with its `conftest.py` and `data.sql`. The flaskr app is in `app/`.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && PYTHONPATH=app <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `PYTHONPATH=app` and `-p no:cacheprovider`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru and flask.

**The port:**
1. Write the port as `form/tests/loguru/test_add_option_format.py` and `form/tests/flaskr/test_blog.py`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs (32 in all). Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```
