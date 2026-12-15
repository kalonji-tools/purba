# Rater 1

The final report of rater 1, as it gave it. [`KEY.txt`](KEY.txt) names the form behind each letter.

```text
RATER 1: criterion 8 ("What the line tells"), seeds 1 to 8

The four stock-form ports (K, Q, T, W) are the same project. Their test files, NOTES.md and FORM.md are byte-identical. Their run.py files differ only in the wording of the stock messages (run.py around lines 920-950, and line 2897). That wording varies along two axes: whether the message gives a file:line, and whether it gives a fix.
- K: gives a fix, no location.
- Q: gives a location, no fix.
- T: gives both.
- W: gives neither.

All four catch every seed. They refuse seeds 2 to 8 before any flaskr case runs, and they flag seed 1 after restore. So the scores split only on how much each line says.

Seed 1 (a test leaves a shared database changed) is the only seed that separates the stock forms from the others. pytest and oxitest both pass it silently, with exit 0. I ran test_create alone in each, then read the database: it still held `[(1, 'other')]`.

1. TABLE (ns = not scored)

| Version | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 |
|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 1 | ns | ns | ns | ns | 3 | ns | 3 |
| PORT_K | 4 | 4 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_M (oxitest) | 1 | ns | ns | ns | ns | 3 | ns | 3 |
| PORT_Q | 5 | 3 | 4 | 4 | 4 | 4 | 3 | 3 |
| PORT_T | 5 | 4 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_W | 4 | 3 | 4 | 4 | 4 | 4 | 3 | 3 |

No version ran a seed without a fault.

How each version took the seeds:
- K/Q/T/W: run as `run.py --seed 1 tests`.
- pytest: the seed-1 `users` fixture sits in conftest.py, and the `app` fixture changes for seeds 6 and 8 are made there too.
- oxitest: the `users` fixture is an `Iterator[Path]` fixture in `tests/flaskr/__fixtures__.py`. Its seed 8 is an `async def app(...) -> AsyncIterator[Flask]` that yields, then unlinks the database (the nearest form of the original teardown, because oxitest's `app` uses `TempDir`).

2. EVIDENCE

How the stock forms printed seeds 2-8: each one exits 1 with "20 passed · 12 refused". The same line is printed once under each of the 12 flaskr cases, after `! refused:` or `! <case> refused  tests/flaskr/test_blog.py:93`.

PORT_K
- s1 (4): `⚠ project error: [stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:46: [(1, 'other')] != [(1, 'test')]`, then `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:170) left UsersDb changed`. It names the case, the stock, restore's line (46 is `def restore`) and the diff. But `after != before` carries no labels.
- s2 (4): `App subclasses Samples and Checkpoints: drop one of them`. Clear, but it does not say which one to drop. It also contradicts FORM.md:185, which says a stock subclasses Samples, Checkpoints, "or both".
- s3 (5): `App subclasses Fingerprints, and neither Samples nor Checkpoints: add Samples or Checkpoints`.
- s4 (4): `[stock-without-fingerprints] App subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)`. The fix asks for a `def fingerprint` that the seed kept.
- s5 (4): `App lacks discard of Samples: add def discard(self, value, /)`. It gives no "did you mean" for `dicard`.
- s6 (5): `App.sample is async: make sample a plain def`.
- s7 (5): `App.sample yields: return the value, and undo it in discard`. This says where the code after the yield must go.
- s8 (5): `App.sample is async and yields: make sample a plain def that returns the value`. It names both faults.

PORT_Q
- s1 (5): `[stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:46`, followed by `expected  [(1, 'test')]` and `reading   [(1, 'other')]`. The same blocked line as K.
- s2 (3): `App at tests/flaskr/test_blog.py:22 subclasses Samples and Checkpoints`. It states a fact that FORM.md calls legal, with no fix.
- s3 (4): `App at …:22 subclasses Fingerprints, and neither Samples nor Checkpoints`. The fix is implied.
- s4 (4): `[stock-without-fingerprints] App at …:22 subclasses Samples and no Fingerprints`. Exact, with the fix implied.
- s5 (4): `App at …:22 lacks discard of Samples`.
- s6 (4): `App.sample at tests/flaskr/test_blog.py:25 is async`.
- s7 (3): `App.sample yields at tests/flaskr/test_blog.py:37`. It points at the `yield app` line, but does not say where the teardown goes.
- s8 (3): `App.sample at …:25 is async`. It hides the second fault, the yield. That breaks FORM.md:228, "A refusal names every fault at once".

PORT_T
- s1 (5): identical to Q (labelled expected/reading).
- s2 (4): `App at …:22 subclasses Samples and Checkpoints: drop one of them`.
- s3 (5): `App at …:22 … neither Samples nor Checkpoints: add Samples or Checkpoints`.
- s4 (4): same as K plus `at …:22`, including the redundant `def fingerprint`.
- s5 (4): `App at …:22 lacks discard of Samples: add def discard(self, value, /)`.
- s6 (5): `App.sample at …:25 is async: make sample a plain def`.
- s7 (5): `App.sample yields at tests/flaskr/test_blog.py:37: return the value, and undo it in discard`.
- s8 (5): `App.sample at …:25 is async and yields: make sample a plain def that returns the value`.

PORT_W
- s1 (4): identical to K: the one-line, unlabelled `[(1, 'other')] != [(1, 'test')]`.
- s2 (3): `App subclasses Samples and Checkpoints`.
- s3 (4): `App subclasses Fingerprints, and neither Samples nor Checkpoints`.
- s4 (4): `[stock-without-fingerprints] App subclasses Samples and no Fingerprints`.
- s5 (4): `App lacks discard of Samples`.
- s6 (4): `App.sample is async`.
- s7 (3): `App.sample yields`.
- s8 (3): `App.sample is async`. The yield is hidden, as in Q.

ORIGINAL_pytest
- s1 (1): `32 passed in 0.68s`, exit 0. Run alone, `test_create PASSED`, and the database then held `[(1, 'other')]`. Nothing was printed about the leak.
- s6 (3): the first error is clear: `'test_index' requested an async fixture 'app', with no plugin or hook that handled it. This is an error, as pytest does not natively support it.` It is followed by a docs link. The other 11 errors are pytest's own `E AssertionError` at `_pytest/fixtures.py:1290` (`assert not self._finalizers`), about 120 lines each. The summary then shows `AssertionError` for 11 of 12. The output is 1428 lines, exit 1.
- s8 (3): byte-identical to s6, apart from the timing. It says nothing of the yield, but pytest has no separate fault for it.

PORT_M (oxitest)
- s1 (1): `32 passed`, exit 0. Run alone, `1 passed`, and the database held `[(1, 'other')]`.
- s6 (3): every one of the 12 errors reads `Error in fixture 'client': sync fixture 'client' cannot depend on async fixture 'app'`. That is accurate, and it implies two fixes (make `client` async or `app` sync), but gives no location. Each error carries a misleading hint: `Hint: check the fixture function body for the exception above. If using a yield fixture, the error is in setup (before yield).` The run also prints a stray `oxitest/_bridge/executor.py:257: RuntimeWarning: coroutine 'app' was never awaited`. Exit 1.
- s8 (3): the same line and hint, without the RuntimeWarning. The hint's "If using a yield fixture, the error is in setup" points into the body of `app`, which is the wrong place.

3. STRONG AND WEAK POINTS

PORT_K
- Strong: a fix that names the move, e.g. s7 "undo it in discard" and s8 naming both faults.
- Weak: no file:line. The s1 diff is unlabelled. The s2 fix contradicts FORM.md:185. The s4 fix asks for a method that exists.

PORT_Q
- Strong: a file:line on every message, including the yield line (s7 :37). The s1 diff is labelled expected/reading.
- Weak: no fix anywhere. s8 hides the yield, against FORM.md:228. The s2 line, read beside FORM.md, does not say why it is wrong.

PORT_T
- Strong: both a location and a fix. Best on s1, s7 and s8.
- Weak: it shares K's s2 contradiction and s4 redundancy. It has no misspelling hint (s5).

PORT_W
- Strong: the message is always true and names the stock and method.
- Weak: no location and no fix. The s1 diff is unlabelled. s8 hides the yield.

ORIGINAL_pytest
- Strong: s6/s8 open with an exact cause and a docs link.
- Weak: it is blind to a leaked stock (s1). Its own internal AssertionError buries the real error 11 to 1.

PORT_M (oxitest)
- Strong: the async error is consistent and names both fixtures.
- Weak: it is blind to s1. The generic hint misdirects. s6 leaks a runtime warning from oxitest's internals.

Shared by all four stock forms: each refusal repeats 12 times, once per case, instead of once per stock.

4. No sum, ranking or weighting is given.

5. BUGS AND ROUGH EDGES (not scored)
- Seed 2 contradiction: FORM.md:185 allows Samples, Checkpoints "or both", but `stock_fault` refuses both outright (run.py, `if samples and checkpoints: return …`). This holds in all four forms.
- First fault only: FORM.md:228 says "A refusal names every fault at once", but `stock_fault` returns the first fault only. Q and W show it on s8.
- Tag table too narrow: the FORM.md:203 table defines `stock-without-fingerprints` for "a `Checkpoints` stock", but the runner also raises it for a Samples stock (s4).
- pytest 9.2.0 cascade: after the first async-fixture error, the remaining setups fail on pytest's internal `assert not self._finalizers`.
- oxitest output: it leaks a RuntimeWarning from `_bridge/executor.py`, and `-vv` printed only dots for passing tests.
- oxitest NOTES paths: M's NOTES.md says the fixtures sit in `tests/__fixtures__.py`. They are in `tests/flaskr/__fixtures__.py`.
- Seed 1 leftovers: the seed wrote six `/tmp/users-<key>.db` files. I removed those exact six paths after reading them.

All runs, seeds and outputs are in /tmp/claude-1551-b1/eval/blind/rater1/_review/:
- outputs: `out/<V>_s<N>.txt`, with the exit code on the last line
- seed sources: `seeds/`
- the scripts that ran them: `run_stock.sh` and `run_other.sh`

I did not run the type checkers, and I did not probe whether oxitest runs an async-yield fixture's teardown when its dependents are async too.
```
