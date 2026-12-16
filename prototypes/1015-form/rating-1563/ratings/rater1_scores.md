The four ports in the form with stocks differ in one line only: `run.py:924`, `each, exact = …`. Their `test_blog.py`, `cases.py` and `NOTES.md` are byte-identical, and `FORM.md` differs only at line 228. `each` decides whether a refused stock lists every fault or only its first. `exact` decides whether the fix names the exact base to drop or the method to rename, or gives a generic "add …". PORT_M has both, PORT_K has only `exact`, PORT_Q has only `each`, and PORT_W has neither. Every seed was a real fault in all four, so no cell is "no fault". Each seeded run printed `32 cases: 20 passed · 0 failed · 12 refused` and exited 1, and each unchanged copy passed 32/32 with exit 0. The key finding: where a generic fix line is followed literally, it can produce a wrong change that passes without any warning (Q and W, seed 3).

Rubric: 5 = the line names the fault, the stock and its line, and an exact fix that works. 3 = the fault and stock are right, but the fix is ambiguous or partly wrong, or only part of the faults is shown. 2 = the fix misleads, or the cause is hidden. 1 = half the faults are hidden and what is shown is off.

**1. Table**

| version | seed 1 | seed 2 | seed 3 | seed 4 | seed 5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | not scored | not scored | not scored | not scored | not scored |
| PORT_T (oxitest) | not scored | not scored | not scored | not scored | not scored |
| PORT_K | 5 | 5 | 5 | 2 | 3 |
| PORT_M | 5 | 5 | 5 | 5 | 5 |
| PORT_Q | 3 | 3 | 2 | 5 | 2 |
| PORT_W | 3 | 3 | 2 | 2 | 1 |

ORIGINAL_pytest and PORT_T have no `App` class and no stock bases. Their baselines passed 32/32 with exit 0.

**2. Evidence for each score** (each line was printed once for each of the 12 cases)

PORT_K (`each=False, exact=True`):
- Seed 1, score 5: `App at tests/flaskr/test_blog.py:22 subclasses Samples and Checkpoints: drop Checkpoints, as App has no method of it`. It names the fault, the stock and its line, and which base to drop and why.
- Seed 2, score 5: `[stock-without-fingerprints] App at …:22 subclasses Samples and no Fingerprints: add Fingerprints`. The fix is exact, and it does not ask for the `fingerprint` method the class already has.
- Seed 3, score 5: `App at …:22 lacks discard of Samples: rename dicard at tests/flaskr/test_blog.py:39 to discard`. It names the typo and its line (I checked: line 39 is `def dicard`).
- Seed 4, score 2: `App at …:22 lacks discard of Samples: add def discard(self, value, /)`. That is the only line. It never names `sample` or its `yield` (the cause). I added an empty `discard`, and only then did the second run print `App.sample yields at …:37: return the value, and undo it in discard`. The fix took two rounds, and the first line points away from the cause.
- Seed 5, score 3: only `[stock-without-fingerprints] … add Fingerprints`. That fix is exact, but the `dicard` fault is hidden. After I followed the line, the next run printed `rename dicard at …:39 to discard`.

PORT_M (`each=True, exact=True`):
- Seed 1, score 5: the same line as K, `drop Checkpoints, as App has no method of it`.
- Seed 2, score 5: the same line as K, `add Fingerprints`.
- Seed 3, score 5: the same line as K, `rename dicard at …:39 to discard`.
- Seed 4, score 5: it prints two lines, `lacks discard of Samples: add def discard(self, value, /)` and `App.sample yields at tests/flaskr/test_blog.py:37: return the value, and undo it in discard`. Line 37 is `yield app`. Together the lines give the cause, the place and the whole fix. The symptom comes before the cause, but both are on screen.
- Seed 5, score 5: it prints two lines, `[stock-without-fingerprints] … add Fingerprints` and `lacks discard … rename dicard at …:39 to discard`. Both faults are exact in one run.

PORT_Q (`each=True, exact=False`):
- Seed 1, score 3: `subclasses Samples and Checkpoints: drop one of them`. The fault and the stock are right, but the line does not say which base to drop. I followed it the wrong way (dropped Samples, in a copy of W), and the next run printed `lacks open of Checkpoints: add def open(self)`, which steers further down the wrong path.
- Seed 2, score 3: `… add Fingerprints and def fingerprint(self, value, /)`. Half of this fix asks for a method that is already at `:44`.
- Seed 3, score 2: `lacks discard of Samples: add def discard(self, value, /)`. It does not point at `dicard`. I followed it literally in a copy of W, whose line is the same: I added an empty `discard` and kept `dicard`. The run printed `32 passed … exit=0`, so the cleanup never runs and there is no warning.
- Seed 4, score 5: the same two lines as M (the diff of the fault lines is empty).
- Seed 5, score 2: it shows both faults, but both fixes are off. The lines are `add Fingerprints and def fingerprint(self, value, /)` and `add def discard(self, value, /)`, which has the same silent-pass risk as seed 3.

PORT_W (`each=False, exact=False`):
- Seed 1, score 3: `drop one of them`. This is the line I followed the wrong way above.
- Seed 2, score 3: `add Fingerprints and def fingerprint(self, value, /)`.
- Seed 3, score 2: `add def discard(self, value, /)`. I measured the silent pass here (32 passed, exit 0).
- Seed 4, score 2: the same single line as K. The yield appears only after a second run.
- Seed 5, score 1: only `add Fingerprints and def fingerprint(self, value, /)`, which hides `dicard` and asks for a method the class already has. After I added Fingerprints, the next run printed `add def discard(self, value, /)`, the misleading seed-3 line.

**3. Strong and weak points**

- **PORT_K**
  - Strong: every line it prints is exact. It names the base to drop, the misspelled method with its file and line, and it does not ask for `def fingerprint`.
  - Weak: it shows only the first fault (`FORM.md:228` says so). In seed 4, the first fault in its order is the symptom (`lacks discard`), not the cause (the yield at `:37`), because `stock_fault` checks missing methods before it checks yields (`run.py:919-921`). Seeds 4 and 5 each needed a second run.
- **PORT_M**
  - Strong: all faults are in one run, and each has an exact fix. This holds for two faults together (seeds 4 and 5, 24 fault lines in total).
  - Weak: in seed 4 the symptom line comes before the cause line. Each stock line is repeated for each of the 12 cases (24 lines when there are two faults).
- **PORT_Q**
  - Strong: it shows every fault at once, so the yield in seed 4 is never hidden.
  - Weak: its fix text is generic. `drop one of them` is ambiguous. `and def fingerprint` asks for what exists. `add def discard` misses the typo and can lead to a silent passing run with the cleanup lost.
- **PORT_W**
  - Strong: it always names the stock with its file and line (`App at tests/flaskr/test_blog.py:22`), and it always refuses before any case runs, so no database is touched.
  - Weak: it has the weaknesses of both K and Q. Seed 5 gives half the faults with an off fix, and the next round gives another misleading fix.

**4.** There is no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**

- A stock with an empty `discard` and an unused `dicard` passes 32/32 with exit 0 (`_review/out_W_p3.txt`). Nothing flags a method that is close to the name of a stock method.
- A stock fault is printed for each case, not once for each stock: 12 identical lines, or 24 for two faults, in each run of every version.
- In K and W, the order of the checks hides a `yield` behind `lacks discard`, though `FORM.md` lists "a fixture whose function yields" as a refusal of its own.
- `drop one of them`, followed the wrong way, gives `lacks open of Checkpoints: add def open(self)`, which leads further from the fix.
- The wording `so none of its 1 case(s) runs` is awkward. Each refusal's header line names the test or case line, not the stock.
- The claim in `NOTES.md` that all 32 cases pass is verified for all four form ports, for PORT_T and for the original.

Scratch files are in `/tmp/rate.An0uWl/blind/rater1/_review/`: the seed files are `seeds/s1.py` to `seeds/s5.py`, the follow-up files are `seeds/p1.py`, `p3.py`, `p4.py` and `p5.py`, and the runner output with exit codes is in `out_<port>_s<n>.txt` and `out_<port>_p<n>.txt`.

What I did not check: I did not run the type checkers, because criterion 8 is about the runner's printed lines. I ran each follow-up only on K or W, and for Q I relied on its line being identical to W's.
