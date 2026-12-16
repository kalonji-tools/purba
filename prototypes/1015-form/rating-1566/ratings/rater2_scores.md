All three form ports (K, T, W) refuse the wrong case before it runs. Each one names the case, its line, the key and the test, and the rest of the suite still runs. Their only difference is the end of the refusal line. K says what to add, W says the test takes no input, and T says nothing more. pytest names the test and only the first bad key, then stops the whole run. In seeds 1 and 2, oxitest shows only `single-case-parametrize`. When I gave it two cases, it printed a Python TypeError that points into oxitest's own code. In seed 3, oxitest swallowed the key into `**config` and passed. No version says the real cause of seed 3: a `**config` parameter does not take case inputs.

**Nearest fault in oxitest (PORT_M).** With one case, strict mode stops at `single-case-parametrize` (exit 3) before it reads the fields. So I seeded two cases, `testing_on` and `testing_off`, of a frozen dataclass `Config` whose fields `test_config` does not take: (1) `Config(testing: bool)`, (2) `Config(testing, expected)`, (3) `Config(TESTING: bool)` on `def test_config(**config)`. I scored these two-case runs. The one-case runs are under rough edges.

## 1. Table (criterion 8, 1–5)

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 4 | 3 | 2 |
| PORT_K | 5 | 5 | 3 |
| PORT_M (oxitest) | 3 | 2 | no fault |
| PORT_T | 4 | 4 | 2 |
| PORT_W | 4 | 4 | 3 |

## 2. Evidence (every run used the RUN.md command, with its own TMPDIR)

**ORIGINAL_pytest**
- S1 (exit 2): `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`, then `Interrupted: 1 error during collection`. It names the file, the test and the key. It gives no line and no fix. None of the other 32 items ran.
- S2 (exit 2): the same line, naming only `'testing'`. It says nothing about `expected`, so a second run is needed to find it.
- S3 (exit 2): `function uses no argument 'TESTING'`. The tester can see `**config` in the signature, and the line does not say why `**config` does not take the key. It gives no fix.

**PORT_K**
- S1 (exit 1): `! testing_on refused` / `testing_on (line 50) gives testing, which is no input of test_config: add the input testing to test_config`. It names the case, the line, the key and the test, and gives a fix. When I followed the fix in a copy, the run passed (34 passed).
- S2 (exit 1): two lines, one for `testing` and one for `expected`, each with `add the input … to test_config`. It lists all the faults.
- S3 (exit 1): `gives TESTING, which is no input of test_config: add the input TESTING to test_config`. It says nothing about `**config`. When I followed it literally (`def test_config(TESTING, **config)`), the result was `✗ testing_on › runner … KeyError: 'config'`. So the fix misses the cause.

**PORT_M (oxitest, two-case seeds)**
- S1 (exit 1): `testing_on - test_config` … `testing = True` … `└ TypeError: test_config() got an unexpected keyword argument 'testing'`. The same block appears for `testing_off`. It names the cases, their values and the key. The frame it shows is `.venv/…/oxitest/_bridge/_runners.py:160`, so it gives no test file and no line.
- S2 (exit 1): it shows `testing = True, expected = True` but names only `'testing'`. The location is the same internal frame.
- S3 (exit 0): `35 passed`. `**config` absorbed `TESTING` and nothing reports it. **No fault.**

**PORT_T**
- S1 (exit 1): `testing_on (line 50) gives testing, which is no input of test_config`. It locates the fault exactly but does not say what to change.
- S2 (exit 1): two lines, one for each key. It lists all the faults but gives no fix.
- S3 (exit 1): `gives TESTING, which is no input of test_config`. For a reader who sees `**config`, this looks false. It gives no cause and no fix.

**PORT_W**
- S1 (exit 1): `gives testing, which is no input of test_config: test_config takes no input`. It locates the fault exactly. The ending repeats what the signature already shows and gives no action.
- S2 (exit 1): two lines, each ending `test_config takes no input`. It lists all the faults but gives no fix.
- S3 (exit 1): `gives TESTING, …: test_config takes no input`. Read against `def test_config(**config)`, this looks false. But it is the only line in any version that hints at the cause: the runner does not count `**config` as an input. It gives no fix.

## 3. Strong and weak points

- **ORIGINAL_pytest.**
  - Strong: the line names `file::test` and the key (S1).
  - Weak: it stops at the first key (S2) and gives no line and no fix. One bad case stops all 32 other items (`Interrupted`). The summary line is cut off: `Failed: In tests/flaskr/test_factory.py:...`.
- **PORT_K.**
  - Strong: it gives the case name, `(line 50)`, each bad key on its own line, and an action. The refusal is marked `!`, separate from a failure. The other cases still run (`33 passed · 1 refused`).
  - Weak: in S3 the advice ignores `**config`, and following it hits a runner crash. In S1 and S2 the advice gives a green run in which the new input is never read. It never offers the other fix, which is to drop the key from the case.
- **PORT_T.**
  - Strong: it has the same location and completeness as K.
  - Weak: it gives no action. In S3 the line contradicts the signature the tester can see, and gives no clue why.
- **PORT_W.**
  - Strong: it has the same location and completeness as K. Its ending states how the runner sees the test's inputs, which is the only hint at the cause in S3.
  - Weak: the ending repeats on every key and is never an action. In S3 it reads as false against `**config`.
- **PORT_M.**
  - Strong: it names each case ID and prints the case's values (`testing = True, expected = True`). With two cases, the rest of the run continues (`2 errors · 33 passed`).
  - Weak: the frame points into oxitest's code, not the test. S2 names only the first key. S3 passes with no message. With one case, nothing about the inputs is reported at all (see rough edges).

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)

- **Form runners crash on `**kwargs` (K, T and W share this code; `diff` of `run.py` shows only the message hunk differs).** `def test_config(**config)` with no case gives `✗ test_config › runner tests/flaskr/test_factory.py:43 / what KeyError: 'config'`. It counts as **failed**, which the form defines as the code's fault, but the fault is the runner's. `Shape.params` in `run.py:214-220` drops VAR_KEYWORD, but another path still asks for `config`. FORM.md says nothing about `*args` or `**kwargs`.
- **Form runners do not check that an input is used.** `def test_config(testing)` with `case(test_config, testing=True)` passes, and nothing reads `testing`. K's advice leads straight there.
- **oxitest masks the fault.** Each one-case seed prints only `/…/PORT_M_sN/tests/flaskr/test_factory.py::test_config  single-case-parametrize` / `strict violations found — aborting (exit 3)`. It aborts all 35 items and never reaches the input error. The test is named by an absolute path.
- **oxitest drops case inputs silently.** In S3 it passes, and the value given by the case never reaches the test.
- **pytest's collection error blocks the whole suite**: no other test ran.

All outputs with exit codes are in `/tmp/claude-1566/eval/blind/rater2/_review/out/` (`<VERSION>_s1|s2|s3.txt`; oxitest two-case runs are `PORT_M_s1b|s2b|s3b.txt`; probes are `PORT_K_s*fix.txt` and `PORT_K_kwonly.txt`). The seed files are in `/tmp/claude-1566/eval/blind/rater2/_review/seeds/`.

Not checked: I did not run the type checkers (pyright, ty) on the seeds; the scores use only the runners' output. I did not read oxitest's own docs or source, because they are outside my folder. Risk: the oxitest scores depend on my choice of two cases as the nearest fault.
