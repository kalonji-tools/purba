All five versions stop on every seed, but their printed lines tell the tester very different amounts.

- **K, M and W use the same runner.** The only difference is the hint after "which is no input of test_config" (K/M/W `run.py:1090-1097`). Each names the case, its line and every bad key, and still runs the other 33 cases.
- **pytest** names the test and only the first bad argument. It gives no line, and it stops the whole run.
- **The oxitest port (T)** aborts every seed on an unrelated strict rule, `single-case-parametrize`, so its line never names the bad field. In oxitest, `**config` takes `TESTING`, so seed 3 is not a fault there.

Scale I used: 5 = the fault, the case and its line, and a fix that works. 4 = the fault and the case/line, but no fix. 3 = the fault and the test, but not the case/line, or part of the fault missing. 2 = the test, but a different or misleading fault. 1 = none of these.

## 1. Table

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 |
| PORT_K | 4 | 4 | 3 |
| PORT_M | 5 | 5 | 4 |
| PORT_T (oxitest) | 2 | 2 | no fault |
| PORT_W | 4 | 4 | 3 |

## 2. Evidence (outputs in `/tmp/claude-1566/eval/blind/rater3/_review/<VERSION>_s<N>.out`)

**ORIGINAL_pytest.** Every seed exits 2 with "Interrupted: 1 error during collection", so the other 32 items never run.
- s1 (3): `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`. It gives the fault and the test, but no line and no fix.
- s2 (2): the same line, naming only `'testing'`. `expected` shows only on a second run: after I added `def test_config(testing)`, it printed `function uses no argument 'expected'` (exit 2).
- s3 (2): `function uses no argument 'TESTING'`, while the function has `**config`. Nothing says that `**config` does not take a parametrize name. No line, no fix.

**PORT_K.** Exit 1, `33 passed · 0 failed · 1 refused`.
- s1 (4): `! testing_on refused` / `testing_on (line 49) gives testing, which is no input of test_config`. It names the case, the line, the key and the test, but gives no fix.
- s2 (4): two lines, one for `testing` and one for `expected`, both at line 49. Every fault shows at once. No fix.
- s3 (3): `testing_on (line 49) gives TESTING, which is no input of test_config`. The runner drops `**config` (`run.py:219` filters VAR_KEYWORD) and does not say so. A tester who reads `def test_config(**config)` will think the line is wrong.

**PORT_M.** Same exit and count as K.
- s1 (5): `... which is no input of test_config: add the input testing to test_config`. I followed it (`def test_config(testing)`): exit 0, 34 passed.
- s2 (5): two lines, each ending `add the input testing/expected to test_config`. I followed both: exit 0.
- s3 (4): `... gives TESTING, which is no input of test_config: add the input TESTING to test_config`. The fix is concrete, but nothing mentions `**config`. Followed literally (`def test_config(TESTING, **config)`), the runner crashes (see section 5).

**PORT_W.** Same exit and count as K.
- s1 (4): `... which is no input of test_config: test_config takes no input`. It says why, but leaves the fix to the tester.
- s2 (4): the same hint, repeated on both lines.
- s3 (3): `... gives TESTING, which is no input of test_config: test_config takes no input`, while the source reads `def test_config(**config)`. Under the form this is true, because `**` is not an input. On its face it contradicts the source, and it points at `**config` only if the tester infers that.

**PORT_T (oxitest).** The nearest fault: a frozen dataclass `Config` whose fields are the seed's keys, and `@oxi.parametrize(testing_on=Config(...))` on `test_config`. For seed 3 I used `TESTING` and `def test_config(**config)`. Every seed exits 3 and aborts the whole run, so no test runs.
- s1 (2): `.../tests/flaskr/test_factory.py::test_config  single-case-parametrize` / `strict violations found — aborting (exit 3)`.
  - It names the test (full path, no line), but a different fault, and gives no rule text.
  - If the tester obeys it and adds a second case, the next run prints `TypeError: test_config() got an unexpected keyword argument 'testing'`. That error sits at `oxitest/_bridge/_runners.py:160` / `fn(**all_kwargs)`, not in the test file: 2 errors, exit 1.
- s2 (2): the identical single line. With two cases, the TypeError again names only `'testing'`.
- s3 (no fault): one case prints the same `single-case-parametrize` line. With two cases (`testing_on`, `testing_off`), `**config` takes `TESTING`: `35 passed`, exit 0. The seed's own fault does not exist in oxitest.

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: one short line that states the fault and names the test and the argument.
- Weak:
  - no line number and no fix;
  - one bad name per run (s2 needs two runs);
  - nothing on `**config`;
  - a collection error stops all 32 other items (exit 2);
  - the short summary cuts off the reason: `Failed: In tests/flaskr/test_factory.py:...`.

**PORT_K**
- Strong: names the case and its line, and lists every bad key at once. The refusal stays local, so 33 other cases still run.
- Weak: no hint at all (K `run.py:1090-1092` prints the hint only if the test has inputs), and nothing on `**config`.

**PORT_M**
- Strong: the same as K, plus a direct fix. For s1 and s2 the fix makes the run green.
- Weak:
  - only one of the two possible fixes is offered (adding the input; removing the key from the case is not mentioned);
  - the fixed s1 passes with `testing` unused, and nothing flags that;
  - on s3 the advice, kept with `**config`, runs into a runner crash.

**PORT_W**
- Strong: the same as K, plus the reason ("takes no input").
- Weak: no fix is stated. On s3 the reason reads as false against `def test_config(**config)`.

**PORT_T**
- Strong: names the file and test with a full path.
- Weak:
  - a strict rule about case count hides the real fault;
  - no line and no rule text;
  - the whole run aborts;
  - the real fault surfaces only after a second edit, as a Python TypeError inside oxitest's own file;
  - `**config` silently swallows a case field that the test never reads.

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)

1. **The K/M/W runner crashes on any test with `**kwargs` that actually runs.**
   - With no case: `✗ test_config › runner  tests/flaskr/test_factory.py:43 / what  KeyError: 'config'` (`_review/PORT_M_s3nocase.out`).
   - With `def test_config(TESTING, **config)`: `✗ testing_on › runner ... KeyError: 'config'` in K, M and W (`*_s3fix.out`).
   - The run counts it as "1 failed", but FORM.md says "a failure is the code's"; here the fault is the runner's.
   - FORM.md has no rule on `*` or `**` in a test signature. The seed-3 refusal only hides this crash.
2. The K/M/W runner does not flag an input that nothing reads (M s1 fix: 34 passed with `testing` unused).
3. FORM.md says "A failed or refused case says how to repeat its values of random". The refusals in K/M/W print no `--seed` line. The failures do.
4. The oxitest TypeError frame points into `site-packages/oxitest/_bridge/_runners.py:160`, not the test file.
5. pytest's short-summary line truncates the reason to `...`.

Not checked: I read no oxitest source, only its `help(parametrize)`. I did not try oxitest dict-form cases (strict mode refuses them) or strict mode turned off. Risk: oxitest's "no fault" on seed 3 rests on the two-case probe; the one-case seed does exit 3, but on the case-count rule.
