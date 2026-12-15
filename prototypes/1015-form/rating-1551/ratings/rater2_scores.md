# Rater 2

The final report of rater 2, as it gave it. [`KEY.txt`](KEY.txt) names the form behind each letter.

```text
The four stock ports (K, Q, T, W) have the same `test_blog.py`, `cases.py` and `FORM.md`, word for word. They differ only in the words `run.py` prints for a broken stock:
- K gives the stock's file:line and a fix.
- W gives the fix but no file:line.
- Q gives the file:line but no fix.
- T gives neither.
- When a stock is left changed, K and Q print labelled `expected`/`reading` lines. T and W print one unlabelled `reading != expected` line.

pytest and oxitest say nothing when a test leaves the shared database changed: both pass with exit 0. For an async fixture, both name the fixture but say neither where it is nor what to change, and both add misleading noise. I ran every seed alone, in a copy under `_review/runs/`, with `TMPDIR` under `_review/tmp/`. The stock-port runs used `--seed 1`; the pytest and oxitest runs used the exact RUN.md command. Every unseeded baseline passed (32/32, exit 0).

1. Scores (ns = not scored)

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 |
|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 1 | ns | ns | ns | ns | 3 | ns | 3 |
| PORT_K | 5 | 3 | 5 | 5 | 4 | 5 | 5 | 4 |
| PORT_M (oxitest) | 1 | ns | ns | ns | ns | 3 | ns | 3 |
| PORT_Q | 5 | 2 | 4 | 4 | 4 | 4 | 3 | 2 |
| PORT_T | 4 | 2 | 3 | 3 | 3 | 3 | 3 | 2 |
| PORT_W | 4 | 3 | 4 | 4 | 3 | 4 | 4 | 3 |

How I scored:
- 5: the line tells what went wrong, the stock with its file:line, and the exact change.
- 4: one of those must be inferred, and the inference is direct.
- 3: the change needs the rules sheet, or a choice the line does not settle.
- 2: the line tells only half the fault, or contradicts the rules sheet.
- 1: nothing is told.

No seed ran without a fault.

2. Evidence

In K, Q, T and W, seeds 2 to 8 refuse all 12 flaskr cases with the same line, printed 12 times (`20 passed · 12 refused`, exit 1).

ORIGINAL_pytest
- s1 = 1. `32 passed`, exit 0. Running `test_create` alone leaves `/tmp/users-….db` holding `[(1, 'other')]`. In a full run, `test_update`'s setup hides the change. Nothing is printed.
- s6 = 3. The fixture already yields, so a literal `async def app` is the same file as seed 8. A variant that returns (teardown dropped) printed the same output. The first error says `'test_index' requested an async fixture 'app', with no plugin or hook that handled it. This is an error…`, plus a docs link. It gives no location. "No plugin" points the tester at installing one instead of making `app` sync. The other 11 errors are a bare `AssertionError` at `_pytest/fixtures.py:1290` (`assert not self._finalizers`).
- s8 = 3. Same output. In pytest a yield is legal, so "async" is the whole fault.

PORT_K
- s1 = 5. Under `test_create`: `⚠ project error: [stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:46`, then `expected [(1, 'test')]` and `reading [(1, 'other')]`. Under `test_update`: `⊘ test_update blocked: test_create (…:170) left UsersDb changed`. It names the stock, the case, the restore line, and the diff, so it tells everything.
- s2 = 3. `App at …:22 subclasses Samples and Checkpoints: drop one of them`. It does not say which one to drop. The seed wants restore, so the answer is "drop Samples and write `open`/`checkpoint`/`restore`", and the line says neither. It also contradicts `FORM.md:185` ("…or both").
- s3 = 5. `…:22 subclasses Fingerprints, and neither Samples nor Checkpoints: add Samples or Checkpoints`.
- s4 = 5. `[stock-without-fingerprints] App at …:22 subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)`. The `def` already exists, so that half is redundant.
- s5 = 4. `…:22 lacks discard of Samples: add def discard(self, value, /)`. It never names the misspelled `dicard`.
- s6 = 5. `App.sample at …:25 is async: make sample a plain def`.
- s7 = 5. `App.sample yields at …:37: return the value, and undo it in discard`.
- s8 = 4. `App.sample at …:25 is async and yields: make sample a plain def that returns the value`. It names both faults but does not say where the teardown goes, which s7 does.

PORT_M (oxitest)
- s1 = 1. `32 passed`, exit 0. `oxitest run …::test_create` alone leaves `[(1, 'other')]`. Nothing is printed.
- s6 = 3. On each case: `Error in fixture 'client': sync fixture 'client' cannot depend on async fixture 'app'`. It gives no location, and two fixes are possible (make `app` sync, or `client` async). The hint "check the fixture function body for the exception above" is misleading: there is no exception above. It adds `RuntimeWarning: coroutine 'app' was never awaited` at `oxitest/_bridge/executor.py:257`.
- s8 = 3. Same line, without the RuntimeWarning.

PORT_Q
- s1 = 5. Same lines as K.
- s2 = 2. `App at …:22 subclasses Samples and Checkpoints`. It states as a fault what FORM.md:185 allows, and gives no fix.
- s3 = 4. `…:22 subclasses Fingerprints, and neither Samples nor Checkpoints`. The fix is direct.
- s4 = 4. `…:22 subclasses Samples and no Fingerprints`.
- s5 = 4. `App at …:22 lacks discard of Samples`. For a misspelling the rename is direct, so it tells as much as K.
- s6 = 4. `App.sample at …:25 is async`.
- s7 = 3. `App.sample yields at …:37`. Where the post-yield code goes needs FORM.md:136.
- s8 = 2. `App.sample at …:25 is async`. The yield goes unmentioned until a second run.

PORT_T
- s1 = 4. `…after restore at tests/flaskr/test_blog.py:46: [(1, 'other')] != [(1, 'test')]`. The sides have no labels and the reading comes first.
- s2 = 2. `App subclasses Samples and Checkpoints`.
- s3 = 3. `App subclasses Fingerprints, and neither Samples nor Checkpoints`. No location.
- s4 = 3. `[stock-without-fingerprints] App subclasses Samples and no Fingerprints`.
- s5 = 3. `App lacks discard of Samples`.
- s6 = 3. `App.sample is async`.
- s7 = 3. `App.sample yields`.
- s8 = 2. `App.sample is async`. Half the fault.

PORT_W
- s1 = 4. Same line as T.
- s2 = 3. `App subclasses Samples and Checkpoints: drop one of them`.
- s3 = 4. `…: add Samples or Checkpoints`, with no location.
- s4 = 4. `…: add Fingerprints and def fingerprint(self, value, /)`.
- s5 = 3. `App lacks discard of Samples: add def discard(self, value, /)`. No location, and `dicard` is not named.
- s6 = 4. `App.sample is async: make sample a plain def`.
- s7 = 4. `App.sample yields: return the value, and undo it in discard`.
- s8 = 3. `App.sample is async and yields: make sample a plain def that returns the value`.

3. Strong and weak points

ORIGINAL_pytest
- Strong: the first async error names the fixture and the cause.
- Weak: it is blind to a test that leaves a shared database changed (s1: exit 0). 11 of 12 async errors are an internal `AssertionError`, and the advice ("no plugin") points away from the simplest fix.

PORT_M (oxitest)
- Strong: every affected case names both fixtures, `client` and `app`.
- Weak: also blind on s1. It gives no location. The generic hint is false here, and the warning comes from inside the runner.

PORT_K
- Strong: the most complete lines. Each has the stock's file:line, the fault and a fix. s8 names both async and yield. s1 shows a labelled diff, plus the blocked case naming the case that caused it.
- Weak: s2's "drop one of them" contradicts FORM.md:185 and says neither which one nor what is missing. s4 asks for a `def` that exists. s5 does not name the misspelling.

PORT_Q
- Strong: the s1 lines are the same as K's, and each line gives a location.
- Weak: no fixes. s2 refuses what the sheet allows, with no reason. s8 hides the yield (run.py:933 reports "is async" before it checks the yield).

PORT_T
- Strong: s1 still names the stock, the restore line and the case that caused it.
- Weak: no location and no fix anywhere. The s1 diff has no labels. s8 hides the yield.

PORT_W
- Strong: it has K's fixes, including both faults on s8.
- Weak: no location for the stock or method. Its s1 diff has no labels and the reading comes first. It shares K's s2 contradiction.

4. No sum, ranking or weighting is given.

5. Bugs and rough edges (not scored)
- The rules sheet and the runner disagree on s2. FORM.md:185 says a stock may subclass Samples, Checkpoints "or both". run.py's `stock_fault` refuses both (K/W run.py:927, Q/T:917).
- A literal pytest port of s7 hides the yield. If the tester moves the teardown after `yield` and deletes `discard`, as a pytest port would, K prints `App at …:22 lacks discard of Samples: add def discard(…)` and T prints `App lacks discard of Samples`. The yield is not mentioned, because the "lacks" check runs before the yield check. Output: `_review/runs/K_s7nd.out`, `T_s7nd.out`. My scored s7 keeps `discard`.
- Each stock refusal repeats 12 times, once per case, each with "so none of its 1 case(s) runs".
- pytest 9.2.0 cascades an internal `AssertionError` (`fixtures.py:1290`) after the first async-fixture error.
- oxitest's misleading hint and warning, as in its s6 entry above.
- The s1 database lives outside `_review/`. The seed writes `/tmp/users-<key>.db`. I removed the six exact files the runs made.
- PORT_M's NOTES.md cites the wrong path. It says `tests/__fixtures__.py`; the files are `tests/flaskr/__fixtures__.py` and `tests/loguru/__fixtures__.py`.

Choices worth checking:
- s7/s8 kept `discard` and kept the `-> Flask` annotation on the yielding `sample`.
- pytest s6 is the same file as s8, because the original fixture already yields.
- oxitest s8 has no teardown after the yield. The port's `app` has none; `TempDir` cleans up.
- I did not run the type checkers on the seeds.
```
