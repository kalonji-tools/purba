# The prompt each porter got

Two porters, each in a fresh context, one for each form. Each folder holds purba's rules with that form's `SWITCHES.md` ([`rules-decorator/`](../rules-decorator/SWITCHES.md), [`rules-comment/`](../rules-comment/SWITCHES.md)), and [`build_porter.sh`](build_porter.sh) makes it.
Both forms share the port of loguru's file from [the 1347 rating](https://github.com/kalonji-tools/purba/tree/f3c6769a/proto/1347/benchmark/purba-comment), which holds no known failure. So the two ports differ only in the dateutil test.

`<porter>` is the porter's folder, and `<venv>` the shared venv.

```text
You port one real pytest test to a test runner named purba. You know nothing of purba except its written rules; learn it from them and from running it.

**Your folder (the only place you may read):** `<porter>/`
- `rules/` — purba's rules: `TESTS.md` (what a test is and how a run reads), `QUERY.md`, `SWITCHES.md`. Read all three before you write.
- `ORIGINAL_pytest/` — the original: dateutil's `tests/test_parser.py`, cut to one test of its class `TestParseUnimplementedCases`, `test_extraneous_numerical_content`. It carries `@pytest.mark.xfail(strict=True)`: the test shows a known bug of the parser, and its assert does not hold today.
- `port/` — write the port here: `port/tests/test_parser.py`. `port/pyproject.toml` and `port/tests/test_add_option_format.py` (a port of another file) are already there; leave them as they are.
Do not read other paths, do not use git or the web. Do not install anything.

**Tools:** purba is `<venv>/bin/purba`; run it from `port/`, e.g. `cd <porter>/port && <venv>/bin/purba tests`. pytest is `<venv>/bin/pytest`, if you want to run the original (from `ORIGINAL_pytest/`, with `-p no:cacheprovider`).

**The port:**
1. Keep what the original test checks: the same input and the same expected value. Where purba's rules force a change, make the smallest one, and note it.
2. Carry over the mark of the known bug in purba's form, as `SWITCHES.md` says, with a reason taken from the original.
3. Run `purba tests`: each test of `test_add_option_format.py` passes, and the dateutil test shows as a known failure. Keep the output in `port/RUN.txt`.
4. Write `port/NOTES.md`, under 300 words: each place the port differs from the original and why (name the rule); each rule you found missing, wrong or unclear while you ported, with the output that showed it; and anything purba printed that surprised you.

**Report** (your final answer, under 250 words): the file you wrote, the count of the run, and the rules you found missing, wrong or unclear.
```
