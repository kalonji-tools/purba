# The prompt the form's porter got

The porter's prompt of the 1426 rating ([`PORTER_PROMPT.md` at `b9ec0805`](https://github.com/kalonji-tools/purba/blob/b9ec0805/proto/1426/ratings/PORTER_PROMPT.md)), rewritten for a form with two variants and for the files of this rating.
One porter writes both variants, so that the two ports differ only where the rules differ.

`<porter>` is the porter's folder, which [`build_porter.sh`](build_porter.sh) makes, and `<venv>` the shared venv.

```text
You port two real pytest test files to a test form whose runner is a Python script. You know nothing of the form except its written rules; learn it from them and from running it. The form has two variants, which differ in one rule; you port both files into each.

**Your folder (the only place you may read):** `<porter>/`
- `nest/` and `tune/` — the two variants. Each holds its rules, `FORM.md`, its `cases.py` (what a test imports) and `run.py` (the runner), and an empty `tests/` for the port. Read both `FORM.md` whole before you write, and `diff` them to see the rule they differ in.
- `examples/` — example tests of the form, with the code they test in `examples/src/`.
- `ORIGINAL_pytest/` — the originals, one project: loguru's `tests/test_add_option_format.py`; platformdirs' `tests/test_unix.py`, cut to the one test `test_place_file_with_use_site_for_root_keeps_site_dir_readable`, the fixture `uid` whose input each case sets, and the file's autouse fixture; and `tests/conftest.py` with the fixtures that the two files use from their projects' conftests.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** run a variant from its folder: `cd <porter>/nest && <venv>/bin/python run.py tests`. pytest is `<venv>/bin/pytest`, if you want to run the originals (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`). Type checkers, from a variant's folder: `uvx pyright -p .` and `uvx ty check --python <venv>/bin/python tests`. The venv has loguru and platformdirs; pytest-mock is in it only for the originals.

**The port:**
1. Keep what each original test checks: the same inputs and the same expected values, and one case of the form for each item that pytest runs (24 in all). Where the form's rules force a change, make the smallest one, and note it.
2. The platformdirs test sets the input of its fixture `uid` from each case (`indirect=True`). Keep `uid` a fixture whose input a case sets, in the form's way. pytest's `monkeypatch`, `tmp_path` and pytest-mock's `mocker` do not exist in the form: use what the form's rules and the standard library give.
3. Port into `nest/tests/` first. Then port into `tune/tests/`, and change only what the rule the two variants differ in forces. Where no line of the port meets that rule, the two ports are the same files; say so.
4. Every case in each port must pass. Keep each run's output in `nest/OUTPUT.txt` and `tune/OUTPUT.txt`, and the two type checkers' output in `nest/CHECKERS.txt` and `tune/CHECKERS.txt`, each with its command.
5. Write `nest/NOTES.md` and `tune/NOTES.md`, each under 400 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything the runner printed that surprised you. Write each as if its reader never sees the other variant: name no other variant.

**Report** (your final answer, under 300 words): the files you wrote, the counts of each run, whether the two ports differ and where, and the rules you found missing, wrong or unclear.
```
