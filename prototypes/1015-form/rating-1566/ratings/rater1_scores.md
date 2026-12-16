All three seeds are faults in the three ports written in the form (K, T, W). Their runners refuse only the bad case, name it with its line and every bad key, and run the other 33 cases. The three runners differ in one sentence only: the end of the "no input" line (run.py:1090-1097). Their test files and NOTES.md are byte-identical. pytest names the test and the first bad key, then stops the whole session. The oxitest port (M) runs under `strict = "abort"`. There, the nearest seed (a one-case parametrize) is first stopped by an unrelated rule, so the seed's own fault is never named. With seed 3, oxitest runs the case with no fault once that rule is satisfied.

Nearest fault seeded in PORT_M: `@dataclass(frozen=True) class Config` with the seed's fields, and `@oxi.parametrize(testing_on=Config(testing=True))` on `def test_config()`. Seed 2 uses `Config(testing=True, expected=True)`. Seed 3 uses `Config(TESTING=True)` on `def test_config(**config)`. I also ran a two-case probe (an added `testing_off=Config(...)`) to see the seed's fault without the single-case rule.

**1. Scores (criterion 8)**

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 |
| PORT_K | 4 | 4 | 3 |
| PORT_M (one case) | 2 | 2 | 1 |
| PORT_T | 5 | 5 | 3 |
| PORT_W | 3 | 3 | 2 |

Two-case probe in M, not in the table: seed 1 = 3, seed 2 = 2, seed 3 = no fault ("35 passed", exit 0).

Exit codes: pytest 2/2/2. K, T, W 1/1/1. M 3/3/3 (two-case probe 1/1/0).

**2. Evidence**

ORIGINAL_pytest (collection error, "Interrupted: 1 error during collection", none of the 32 other items ran):
- Seed 1: `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`. It names the test and the key. It gives no line and no fix. The summary line is cut short: `ERROR tests/flaskr/test_factory.py - Failed: In tests/flaskr/test_factory.py:...`.
- Seed 2: the same line names only `'testing'`. I added `testing` to the test, and the next run said `function uses no argument 'expected'`. One key per run.
- Seed 3: `function uses no argument 'TESTING'`, while the def reads `test_config(**config)`. It does not say that pytest counts only named parameters.

PORT_K (`! testing_on refused`, "33 passed · 0 failed · 1 refused"):
- Seed 1: `testing_on (line 50) gives testing, which is no input of test_config: test_config takes no input`. It names the case, line, key and test, and why. It names no fix. Dropping the key gave "34 passed".
- Seed 2: two lines, one each for `testing` and `expected`, both ending `test_config takes no input`. All faults at once.
- Seed 3: `gives TESTING, which is no input of test_config: test_config takes no input`. This is true for the runner, which drops `*`/`**` parameters (run.py:219). But it contradicts the visible `(**config)`, and nothing says why.

PORT_T:
- Seed 1: `…gives testing, which is no input of test_config: add the input testing to test_config`. It gives a direct fix. Applied as `def test_config(testing)`, the run said "34 cases: 34 passed".
- Seed 2: two lines, `add the input testing…` and `add the input expected…`. Applied, the run passed (34).
- Seed 3: `add the input TESTING to test_config`. Applied as written, `def test_config(TESTING, **config)` gave `✗ testing_on › runner   tests/flaskr/test_factory.py:50` / `what KeyError: 'config'`. That is a runner crash, and the tester cannot read it.

PORT_W:
- Seed 1: `testing_on (line 50) gives testing, which is no input of test_config`. Case, line, key and test, and nothing after it.
- Seed 2: two lines, one per key, with no fix.
- Seed 3: `gives TESTING, which is no input of test_config`. Nothing helps a tester who expected `**config` to take it.

PORT_M (oxitest):
- Seeds 1, 2 and 3 all print the same line, `…/tests/flaskr/test_factory.py::test_config  single-case-parametrize` / `strict violations found — aborting (exit 3)`. It names the right test and the parametrize. It names no case id, no key and no line. The fault it names is not the seed's.
- Two-case probe, seed 1: `testing_on - test_config` … `TypeError: test_config() got an unexpected keyword argument 'testing'`. The frame points at `oxitest/_bridge/_runners.py:160 fn(**all_kwargs)`, not at the test file. It counts as "2 errors".
- Two-case probe, seed 2: it names only `'testing'`. It shows `testing = True, expected = True` but does not flag `expected`.
- Two-case probe, seed 3: `35 passed`. `**config` silently takes `TESTING`.

**3. Strong and weak points**

ORIGINAL_pytest:
- Strong: the standard wording names the test and the key before any test runs.
- Weak: one key per run (seed 2 needed two runs). One bad case stops all 32 other items. There is no line number, and the summary line is cut short. It never offers a fix.

PORT_K:
- Strong: it names the case, line, key and test for every bad key at once, and the other 33 cases still run. It says what the test does take; for a test with inputs, the code lists them or gives "did you mean" (read from run.py:1090-1097, not run).
- Weak: it never names a fix. In seed 3, "takes no input" contradicts `**config`. FORM.md has no rule about `*`/`**` in a test's signature.

PORT_T:
- Strong: everything K has, plus a fix that worked for seeds 1 and 2 (34 passed).
- Weak: it offers only one direction ("add the input") and never "or drop the key". The fix turns the run green while the body never reads `testing`, so the case varies nothing, and no line says so. In seed 3, the fix as written crashes the runner.

PORT_W:
- Strong: an exact location, and every key at once.
- Weak: for a test with no named input, it gives no reason and no fix. `end = f": {way}" if params else ""` (run.py:1091-1092) drops the tail.

PORT_M:
- Strong: the strict check fires before any test runs, and it names file::test.
- Weak: the single-case rule hides the seed's fault in all three seeds, and the whole run aborts. When the fault does show (the two-case probe), the frame points into oxitest's own code, only the first key is named, and it counts as an "error". Seed 3 is never reported.

**4.** No sum, ranking or weighting given.

**5. Bugs and rough edges (not scored)**
- Form runner (K/T/W, same code): `Shape.params` drops `*`/`**` (run.py:219), but `given_of` (run.py:975-980) keeps them. So `def test_config(TESTING, **config)` with a case fails with `KeyError: 'config'`. It counts as "failed" (the code's fault), not "refused".
- Form: once an input is added that the body never reads, the case passes with no report.
- oxitest strict: `single-case-parametrize` hides other faults in the same parametrize. The TypeError frame names oxitest's internals, not the test.
- pytest: one collection error interrupts the whole session (exit 2).
- No `[file-left-in-tree]` hit in clean copies: the ports' `import flaskr.auth/blog` workaround held.

I did not run the type checkers on the seeded files: the criterion reads the runner's lines only. The "did you mean" branch for tests that have inputs comes from reading the code; I did not run it. All copies, outputs (`*.out`, last line is the exit code) and the run script are under /tmp/claude-1566/eval/blind/rater1/_review/. Copies ending `f` are where I applied a line's fix, and `PORT_M_s*b` is the two-case probe.
