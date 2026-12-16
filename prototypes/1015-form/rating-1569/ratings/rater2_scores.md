All 21 seed runs completed. Every version reports seeds 1 and 2 as a fault. Only the oxitest port (PORT_W) runs seed 3 with no fault: the case's `TESTING=True` disappears into `**config`, the run prints `35 passed` and exits 0. The five ports in a form share the same FORM.md, cases.py, NOTES.md and test files byte for byte. Their run.py files differ only in the words after "which is no input of test_config" (PORT_K run.py:1096-1098, PORT_Q adds `star_of` at run.py:1040-1049 and 1107, PORT_R run.py:1098). So the form ports all name the case, its line and the bad key. They differ only in whether they name a fix, and whether they explain `**config`. I applied each printed fix in a copy and ran it. Every fix passes: `def test_config(testing)`, `case(test_config)`, `def test_config(testing, expected)`, `def test_config(TESTING, **config)`, `def test_config(TESTING)`, and `case(test_config)` with `**config` all gave `2 cases: 2 passed`, exit 0.

## 1. Scores (criterion 8, What the line tells)

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 |
| PORT_K | 5 | 5 | 4 |
| PORT_M | 4 | 4 | 3 |
| PORT_Q | 5 | 5 | 5 |
| PORT_R | 3 | 3 | 2 |
| PORT_T | 3 | 3 | 2 |
| PORT_W (oxitest) | 2 | 2 | no fault |

Scale I used: 5 = what went wrong, the case and its line, and every reasonable fix (or the reason). 4 = the same with one fix, or no reason. 3 = what and where, but no fix. 2 = part of the fault or location is missing, or the line can mislead. 1 = nothing useful.

## 2. Evidence (all output in `_review/out_<version>_s<n>.txt`; the case sits on line 50, `test_config` on line 44)

**ORIGINAL_pytest** (exit 2 for all three seeds; "Interrupted: 1 error during collection", the other 32 items do not run)
- s1, score 3: `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`. It names the file, the test and the key. It gives no line for the decorator and no fix.
- s2, score 2: the same line for `'testing'` only. `'expected'` is not named, so you find it only on the next run.
- s3, score 2: `function uses no argument 'TESTING'`. The signature shows `**config`, and the line gives no reason why `**config` does not take the key. No fix.

**PORT_K** (exit 1, `33 passed · 1 refused`)
- s1, score 5: `testing_on (line 50) gives testing, which is no input of test_config: add the input testing to test_config, or drop testing from testing_on`. It gives the case, the line, the key and two fixes. Both fixes passed when I applied them.
- s2, score 5: two lines, one each for `testing` and `expected`, each with both fixes.
- s3, score 4: `gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on`. Both fixes work. It does not say why the `**config` the tester wrote does not count.

**PORT_M** (exit 1)
- s1, score 4: `… which is no input of test_config: add the input testing to test_config`. It gives one fix, which works. It never offers "drop the key", which may be the intended fix for a test that has no inputs.
- s2, score 4: two lines, one per key, each with the single "add the input" fix.
- s3, score 3: `add the input TESTING to test_config`. The fix works (`def test_config(TESTING, **config)` passed), but there is no reason and no word about `**config`, and the `**config` stays in place, unused.

**PORT_Q** (exit 1)
- s1, score 5: the same text as K.
- s2, score 5: the same text as K, two lines.
- s3, score 5: `… add the input TESTING to test_config, or drop TESTING from testing_on; **config takes no key of a case`. It gives both fixes plus the form's own rule (FORM.md:113) at the point of failure.

**PORT_R** (exit 1)
- s1, score 3: `testing_on (line 50) gives testing, which is no input of test_config`. Case, line, key and test are exact. No fix: the code prints the fix only `if params` (run.py:1098).
- s2, score 3: two lines, one per key, no fix.
- s3, score 2: `gives TESTING, which is no input of test_config`. With `**config` visible on the def line, "no input" is puzzling, and there is no reason and no fix.

**PORT_T** (exit 1)
- s1, score 3: `… which is no input of test_config: test_config takes no input`. This rules out a typo, but it states a fact, not a change.
- s2, score 3: two lines, each ending `test_config takes no input`.
- s3, score 2: `… test_config takes no input`. The line contradicts the visible `def test_config(**config)` unless the tester already knows FORM.md:113. No fix.

**PORT_W** (oxitest, exit 1 for s1 and s2, exit 0 for s3)
- s1, score 2: `testing_on - test_config`, a frame at `…/site-packages/oxitest/_bridge/_runners.py:160` with `fn(**all_kwargs)`, then `TypeError: test_config() got an unexpected keyword argument 'testing'`. It names the case, its values and the key. It never names the test file (`grep -c test_factory` gives 0), the frame it shows is the runner's own code, and there is no fix.
- s2, score 2: the frame shows `testing = True, expected = True`, but the error names only `'testing'`.
- s3, no fault: `35 passed`, exit 0. `TESTING` is silently swallowed by `**config` and the test ignores it.

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: one familiar line that names the file, the test and the key.
- Weak: the whole session stops (32 items never run). It gives no decorator line and no fix, names only the first bad key (s2), and says nothing about `**config` (s3). The short summary truncates to `Failed: In tests/flaskr/test_factory.py:...`.

**PORT_K**
- Strong: names the case, its line and every bad key on its own line. It offers both fixes, and both pass. The rest of the suite still runs (33 passed).
- Weak: s3 does not explain `**config`, so the tester is not told why the signature they wrote failed.

**PORT_M**
- Strong: the same location and per-key lines as K, and a fix that works.
- Weak: it offers only "add the input", never "drop the key". It ignores `**config` in s3, and following its advice there leaves `**config` in place, unused.

**PORT_Q**
- Strong: the only version that says why in s3 (`**config takes no key of a case`). It is otherwise the same as K.
- Weak: the s3 line is 182 characters, and the reason comes after the fixes.

**PORT_R**
- Strong: terse and accurate about the case, line and key.
- Weak: it gives no fix at all when the test has no named input (run.py:1098). It gives no reason for `**config`.

**PORT_T**
- Strong: "takes no input" tells the tester this is not a misspelling.
- Weak: it never names a change. In s3 its claim reads as false against the def line.

**PORT_W**
- Strong: reports each case separately (`testing_on`, `testing_off`) with its field values, using Python's standard TypeError text.
- Weak: it points at oxitest's own code and never at the test file. It names only the first bad key, gives no fix, and reports a test-authoring mistake as a runtime "error" under a "FAILURES" banner. A case value given to `**config` passes silently, even under `strict = "abort"`.

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)

- **PORT_W:** a case value given to `**config` is silently dropped, and the run passes (s3, exit 0). The failure frame for a case mismatch points into `oxitest/_bridge/_runners.py:160`, not the user's file.
- **ORIGINAL_pytest:** one bad parametrize interrupts collection of the whole run (exit 2, `collected 32 items / 1 error`).
- **PORT_K and PORT_M:** following "add the input TESTING" keeps a `**config` that can never get a case key (FORM.md:113). The trap stays in the code.
- **PORT_T:** "test_config takes no input" is stated even when the test has `**config`.
- **Five form ports:** the scores for these five ports rest on just a few changed lines of runner code. Everything else in these folders is identical.
- **NOTES.md** says a clean tree can give `[file-left-in-tree]` for `.pyc` files. I did not hit it: every seeded run in a fresh copy gave 33 passed outside `test_config`.

Scratch files, seed files, outputs and the scripts are under `/tmp/claude-1569/eval/blind/rater2/_review/` (`seeds/`, `out_*.txt`, `run_seeds.sh`, `fix_try.sh`, copies `<version>_s<n>/`, `fixK/`).

I did not check whether the type checkers flag the seeds, because criterion 8 reads only what the runner prints. The fix experiments ran only in PORT_K. The other form ports differ only in the message code, so the fixes should behave the same there, but I did not run them.
