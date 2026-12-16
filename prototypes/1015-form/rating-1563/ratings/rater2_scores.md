All five seeds are real faults in all four form ports (K, M, Q, W). Every seeded run refused the 12 flaskr cases before any of them ran, passed the 20 loguru cases, printed "12 refused" and exited 1. No cell is "no fault".

The four ports differ in one place only. `tests/`, `cases.py` and `NOTES.md` are byte-identical, and the runners differ only at `run.py:924`, `each, exact = …`:
- K is `False, False`.
- M is `True, False`.
- Q is `True, True`.
- W is `False, True`.

`each` prints every stock fault; without it the runner prints only the first one (`run.py:973`). `exact` names the base to drop, the misspelled method to rename, and stops asking for a `def fingerprint` the class already has (`run.py:936-954`). Each port's FORM.md:228 matches its runner. K and W say "a refusal of a stock names only its first fault", but nothing in their printed output says more faults are waiting.

All four always name the stock the same way, `App at tests/flaskr/test_blog.py:22`. So "which stock" is always answered, and the scores turn on "what went wrong" and "what to change".

**1. Table**

| version | s1 | s2 | s3 | s4 | s5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | not scored | not scored | not scored | not scored | not scored |
| PORT_T (oxitest) | not scored | not scored | not scored | not scored | not scored |
| PORT_K | 3 | 4 | 3 | 2 | 2 |
| PORT_M | 3 | 4 | 3 | 5 | 3 |
| PORT_Q | 5 | 5 | 5 | 5 | 5 |
| PORT_W | 5 | 5 | 5 | 2 | 3 |

**2. Evidence, one line per seed**

The outputs are in `/tmp/rate.An0uWl/blind/rater2/_review/out_<P>_s<N>.txt`. Each fault line is printed once per test or case: 12 copies, or 24 when two faults show.

ORIGINAL_pytest:
- No stock bases exist. `app` is a yield fixture (`tests/flaskr/conftest.py:15-32`), which is the shape of seed 4.
- Baseline run: 32 passed, exit 0. All five cells are not scored.

PORT_T (oxitest):
- There is no `App` class. `app` is `@oxi.fixture(lifetime="function")` returning a Flask app, with its database in a `TempDir` (`tests/flaskr/__fixtures__.py:24-36`), so the seeds do not apply.
- Baseline run: 32 passed, exit 0. All five cells are not scored.

PORT_K:
- s1 (3): "App at …:22 subclasses Samples and Checkpoints: drop one of them". The fault is clear, but the line does not say which base to drop. I probed the wrong pick (drop Samples) and got "lacks open of Checkpoints: add def open(self)", which leads further the wrong way.
- s2 (4): "[stock-without-fingerprints] … subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)". The fault is clear, but it asks for a `def fingerprint` that already exists at `:44`.
- s3 (3): "lacks discard of Samples: add def discard(self, value, /)". It says "add", not "rename", and does not point to `dicard` at `:39`. I followed it literally with a stub `discard`: 32 passed, exit 0, and `dicard` is never called.
- s4 (2): only "lacks discard of Samples: add def discard(self, value, /)". The cause, a yield in `sample`, is not shown. After a stub `discard`, the second run showed "App.sample yields at …:37: return the value, and undo it in discard".
- s5 (2): only the s2 line, including its "and def fingerprint" request. `dicard` is not mentioned. After adding Fingerprints, run 2 said "lacks discard … add def discard", and a stub there goes green as in s3.

PORT_M:
- s1 (3): the same "drop one of them" line. A wrong pick prints three add lines (`open`, `checkpoint`, `restore`).
- s2 (4): the same line as K, which asks for a `def fingerprint` that already exists.
- s3 (3): the same "add def discard" line as K, which does not point to `dicard`.
- s4 (5): two lines, "lacks discard … add def discard(self, value, /)" and "App.sample yields at …:37: return the value, and undo it in discard". Together they give the full fix and the line of the yield.
- s5 (3): both faults show, but each fix line is off: it asks for an existing `def fingerprint` and says "add def discard" with no pointer to `dicard`.

PORT_Q:
- s1 (5): "drop Checkpoints, as App has no method of it". This gives the exact fix and the reason.
- s2 (5): "… subclasses Samples and no Fingerprints: add Fingerprints". Exact.
- s3 (5): "lacks discard of Samples: rename dicard at tests/flaskr/test_blog.py:39 to discard". This gives the exact fix and the line.
- s4 (5): the same two lines as M.
- s5 (5): two lines, "add Fingerprints" and "rename dicard at …:39 to discard". One run is enough to fix both faults.

PORT_W:
- s1 (5): the same line as Q, "drop Checkpoints, as App has no method of it".
- s2 (5): the same line as Q, "add Fingerprints".
- s3 (5): the same line as Q, "rename dicard at …:39 to discard".
- s4 (2): only "lacks discard … add def discard(self, value, /)". The yield is hidden. After a stub `discard`, run 2 showed "App.sample yields at …:37 …".
- s5 (3): only "add Fingerprints", which is exact but hides `dicard`. Run 2 showed "rename dicard at …:39 to discard".

**3. Strong and weak points**

ORIGINAL_pytest:
- The criterion does not apply: there are no stock bases, so the runner prints no stock-fault lines.

PORT_T:
- The criterion does not apply: a fixture is a plain function, and the seeds have nothing to act on.

PORT_K:
- Strong: it names the stock and the line of its class. The check name `[stock-without-fingerprints]` tells what broke (s2).
- Weak: it shows only the first fault, and nothing tells the tester that more may follow. s4 and s5 each needed a second run.
- Weak: two fix lines are not correct as written. "add … def fingerprint" asks for a method that exists (s2, s5). "add def discard" leaves a typo that goes green unnoticed (s3, 32 passed).
- Weak: "drop one of them" leaves the choice to the tester, and the wrong choice gets more wrong advice (s1).

PORT_M:
- Strong: it shows every fault at once. s4 tells the whole pytest-to-stock move: return the value, undo it in `discard`, yield at `:37`.
- Weak: it has the same inexact fix lines as K in s1, s2, s3 and s5. In s4 the symptom ("lacks discard") is printed before the cause ("yields").

PORT_Q:
- Strong: every fault in every seed shows in one run. Each fix line is exact, names a line where it can, and gives a reason (s1).
- Weak: in s4 the symptom line comes before the cause line, as in M. Each fault also prints 12 times (24 lines in s4 and s5).

PORT_W:
- Strong: when a seed has one fault, its line is exact (s1, s2, s3).
- Weak: it shows only the first fault, and nothing hints at more. In s4 that hidden fault is the root cause (the yield). In s5 the second run is needed to learn about `dicard`.

**4.** As asked, there is no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**
- K and M ask for `def fingerprint(self, value, /)` when the class has one at `:44`. A tester who adds a second one after it would replace the real fingerprint with the new one.
- In K and M, following "add def discard" literally gives a green run that hides the `dicard` typo (`out_K_s3stub.txt`: 32 passed, exit 0).
- In K and W, the first-fault-only rule is stated only in FORM.md:228, never in the output.
- Every stock-fault line repeats once per test or case: 12 identical lines for one fault in one class.
- In M and Q s4, the order puts the symptom first and the cause second.
- My seed 2 kept the `Fingerprints` import, now unused. The runner said nothing about it.

I did not run the seeds in ORIGINAL_pytest or PORT_T, only their baselines. I did not run the type checkers: the criterion is the runner's printed lines.
