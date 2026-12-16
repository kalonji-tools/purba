RATER 3: criterion 8, "What the line tells", for the three seeds in tests/flaskr/test_factory.py

The five form ports (M, Q, R, T, W) have the same cases.py and FORM.md, and the same test files. The only difference among them is one message in run.py, near line 1094: the advice that follows "gives X, which is no input of Y". So for every seed, all five print the same refusal: the case name, the line of the case, the key, and the test (with its file:line in the header). They differ only in what comes after the colon. pytest and oxitest report the fault as Python or the framework puts it. Each names only the first bad key. Neither gives the line of the case or says what to change. pytest also stops the whole run. The oxitest port runs seed 3 with no fault: `**config` takes `TESTING`, and all 35 items pass with exit 0.

Every result below comes from a real run. The outputs are in `/tmp/claude-1569/eval/blind/rater3/_review/out_<version>_s<n>.txt`, the seed files are in `_review/seeds/`, and the fix probes are in `_review/fix/`.

## 1. Scores (1–5, 5 = best)

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 |
| PORT_K (oxitest) | 3 | 2 | no fault |
| PORT_M | 5 | 5 | 4 |
| PORT_Q | 4 | 4 | 3 |
| PORT_R | 4 | 4 | 3 |
| PORT_T | 5 | 5 | 5 |
| PORT_W | 4 | 4 | 4 |

The scale I used:
- **5:** the line says what went wrong, names the case and test with a line number, and gives a correct concrete change. Nothing is missing or misleading.
- **4:** the line says what and where. It has one gap: only one of the valid fixes, or no fix but the cause is fully stated, or a fix with one point left unexplained.
- **3:** two gaps, or what and the test with no line in the user's code.
- **2:** only part of the fault, or a line that seems to contradict the code with no explanation.

## 2. Evidence for each score

**ORIGINAL_pytest** (exit 2 for each seed; "collected 32 items / 1 error ... Interrupted: 1 error during collection")
- **Seed 1, score 3:** `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`. It gives the file, the test and the argument name. It does not say "parametrize", gives no decorator line, and gives no fix.
- **Seed 2, score 2:** the same line names only `'testing'`. I added `testing` to the signature and ran again. Only then did it print `function uses no argument 'expected'`, so half the fault needs a second run.
- **Seed 3, score 2:** `function uses no argument 'TESTING'`. The signature reads `def test_config(**config)`, and Python would accept `TESTING` there. The line does not say that `**kwargs` does not count. It gives no line and no fix.

**PORT_K (oxitest)**
- **Seed 1, score 3:** `testing_on - test_config ┌ .../site-packages/oxitest/_bridge/_runners.py:160 │ testing = True │ fn(**all_kwargs) └ TypeError: test_config() got an unexpected keyword argument 'testing'`. The same block repeats for `testing_off`. The result is "2 errors · 33 passed", exit 1. It names the cases and their values, and the TypeError is clear. It does not name the test file. The only location it gives is oxitest's own file. It gives no fix.
- **Seed 2, score 2:** the values line shows `testing = True, expected = True`, but the TypeError names only `'testing'`. After I added `testing: bool`, the next run named `'expected'`.
- **Seed 3, no fault:** "35 passed", exit 0. The cases' `TESTING` goes silently into `**config`, which the test never reads.

**PORT_M** (each seed exits 1 with "34 cases: 33 passed · 1 refused"; the test header is `test_config  (tests/flaskr/test_factory.py:43)`)
- **Seed 1, score 5:** `! testing_on refused / testing_on (line 49) gives testing, which is no input of test_config: add the input testing to test_config, or drop testing from testing_on`. It gives the case, its line, the cause, and both fixes. I ran each fix: `def test_config(testing)` passes, and `case(test_config)` passes.
- **Seed 2, score 5:** two lines, one for `testing` and one for `expected`, in the same run. Each has both fixes.
- **Seed 3, score 4:** `gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on`. The fix works: `def test_config(TESTING, **config)` passes. The line does not say why `**config` does not take `TESTING`.

**PORT_Q**
- **Seed 1, score 4:** `testing_on (line 49) gives testing, which is no input of test_config`. Nothing follows. It gives the cause and the place, but no change. This branch has no advice at all when the test has no inputs, from run.py: `end = f": {way}" if params else ""`.
- **Seed 2, score 4:** both keys are named at once, with no fix.
- **Seed 3, score 3:** `gives TESTING, which is no input of test_config`. The signature shows `**config`, so the claim seems wrong, and no reason or fix follows.

**PORT_R**
- **Seed 1, score 4:** `...: add the input testing to test_config`. It gives one fix, and it works. The fix that changes the case (drop the key) is not offered, though the case is what was written wrong.
- **Seed 2, score 4:** both keys, each with "add the input ... to test_config". Adding `expected` makes the test pass with `expected` never read.
- **Seed 3, score 3:** `add the input TESTING to test_config`. It gives one fix, and it does not say why `**config` is not enough.

**PORT_T**
- **Seed 1, score 5:** the same text as M, with both fixes.
- **Seed 2, score 5:** the same as M, both keys in one run.
- **Seed 3, score 5:** `...add the input TESTING to test_config, or drop TESTING from testing_on; **config takes no key of a case`. It gives both fixes and states the `**kwargs` rule (FORM.md: "`*args` and `**kwargs` take no key of a case").

**PORT_W**
- **Seed 1, score 4:** `gives testing, which is no input of test_config: test_config takes no input`. It states a fact, not an action. The "drop the key" fix is implied, not said.
- **Seed 2, score 4:** both keys. The suffix "test_config takes no input" is printed twice, which adds nothing.
- **Seed 3, score 4:** `gives TESTING, which is no input of test_config: test_config takes no input`. Unlike Q, this tells the tester that the runner does not count `**config`. It still gives no fix.

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: the line names the file and the test (`tests/flaskr/test_factory.py::test_config`), and it is short. The whole output is 14 lines.
- Weak: it stops at the first bad name (seed 2). It gives no line for the decorator and never mentions parametrize. It gives no fix. In seed 3 its words seem to contradict the code. One collection error stops all 32 other items. The summary line is cut off: `Failed: In tests/flaskr/test_factory.py:...`.

**PORT_K (oxitest)**
- Strong: it names each case (`testing_on`, `testing_off`) and prints that case's values. The TypeError wording is familiar to any Python reader. Other tests still run (33 passed).
- Weak: the only file:line shown is `oxitest/_bridge/_runners.py:160`, and the code shown is `fn(**all_kwargs)`. That is the runner's code, not the tester's. The test file is never named. The same fault prints once per case. It stops at the first bad key (seed 2). Seed 3 passes with the case's value silently thrown away.

**PORT_M**
- Strong: it gives the case, `(line 49)`, and the test's `file:43`, all in one refusal. It names every bad key in one run. Its two fixes, one for the test and one for the case, both work when applied (`_review/fix/add`, `fix/drop`, `fix/add2`, `fix/add3` all print "2 passed", exit 0).
- Weak: in seed 3 it does not say why `**config` does not take the key.

**PORT_Q**
- Strong: it has the same precise location and all-at-once listing as M.
- Weak: it gives no fix at all for a test that has no inputs. In seed 3 the line seems to contradict the signature, with nothing to resolve it.

**PORT_R**
- Strong: it has the same location, and it gives a fix that works.
- Weak: it offers only "add the input to the test", never "change the case". Followed alone, that fix gives a test that passes without reading the input. Seed 3 is not explained.

**PORT_T**
- Strong: it has everything M has. In seed 3 it is the only version that explains `**config`.
- Weak: nothing found within these three seeds.

**PORT_W**
- Strong: it has the same location, and "test_config takes no input" tells the reader that `**config` does not count.
- Weak: it states a fact rather than a change. In seed 2 the suffix repeats word for word.

## 4. No sum, no ranking, no weighting.

## 5. Bugs and rough edges (not scored)

- **Unused inputs pass in the form ports.** If the tester follows the "add the input" advice that M, R and T print, the test passes with the input never read: `fix/add` gives "2 passed" and `testing` is unused. This silent ignore is the same result as oxitest's seed 3. The form ports do not report an unused input.
- **Long output in the form ports.** Each run prints every passing check with long byte readings: 69 lines and 8.6 KB for one seeded run. The refusal sits at line 34 of the output, among the long `✓ test_index › b'...'` readings.
- **oxitest seed 3 passes.** A case key that the test never reads is not reported, even under `strict = "abort"`.
- **oxitest location.** Its failure box shows its own internal path where the tester expects their own file.
- **Inconsistent advice in Q.** Q's message gives advice when the test has inputs ("did you mean…", "test_config takes…"), but none when it has none. The run.py diff shows this.

I did not run the type checkers on the seeds; this round scores only the runner's printed lines. I read only the factory and test_blog sections of the form output closely, plus the summary lines.
