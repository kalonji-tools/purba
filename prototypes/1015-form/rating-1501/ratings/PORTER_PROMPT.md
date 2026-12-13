# The prompt the porters got

The porter prompt of the rating of a reset at the top of the module ([`PORTER_PROMPT.md`](../../rating-1493/ratings/PORTER_PROMPT.md)), rewritten for the files of this rating.
Each form had its own porter, in a fresh context, and each ported dogpile.cache's file.
Both porters got the loguru port of the form "top" of that rating.
oxitest had no porter: its ports are those of that rating and of the rating of the lines that name a case that changed a shared input.

`<porter>` is the porter's folder, `porter-runs/` or `porter-refuses/`, which [`build_porter.sh`](build_porter.sh) makes, and `<venv>` the porter's own venv ([`mkvenv.sh`](mkvenv.sh)).

```text
You port a real pytest test file to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it.

**Your folder (the only place you may write):** `<porter>/`
- `form/` — the form: its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and `tests/` for the port. `tests/loguru/` already holds a port of loguru's `test_add_option_format.py`; do not change it. Read `FORM.md` whole before you write.
- `examples/` — example tests of the form, with the code they test in `examples/src/`. Run them from `examples/` with `PYTHONPATH=src <venv>/bin/python ../form/run.py .`
- `ORIGINAL_pytest/` — the originals, one project. Yours is dogpile.cache's `tests/dogpile/test_dbm_backend.py`, a cut of its project's file; its header says what was cut. `pyproject.toml` sets the `python_classes` that it needs.
- `tmp/` — the temporary folder of your runs.
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run the form from its folder: `cd <porter>/form && TMPDIR=<porter>/tmp <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider` and the same `TMPDIR`). Type checkers, from `form/`: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru and dogpile.cache.

**The port:**
1. Write the port of dogpile.cache's file under `form/tests/dogpile/`, with any other file the form's rules call for.
2. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs. Keep each step that the original runs before and after each test, and each condition under which the original runs an item, in the form's way. Where the form's rules force a change, make the smallest one, and note it.
3. Every case must pass, in each file. Keep the run's output in `form/OUTPUT.txt`, and the two type checkers' output in `form/CHECKERS.txt`, each with its command.
4. Write `form/NOTES.md`, under 400 words: each place your port differs from its original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you.

**Report** (your final answer, under 300 words): the files you wrote, the counts of the run, and the rules you found missing, wrong or unclear.
```
