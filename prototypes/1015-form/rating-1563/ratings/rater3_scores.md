**What I found.** The four ports in the form with stocks (K, Q, T, W) refuse every one of the five seeds. In every case the flaskr file gives "12 refused" and the run exits 1. With no seed, every port gives "32 passed" and exits 0, which matches the NOTES claim. The four ports are byte-identical except for one flag pair in the runner, `run.py:924 each, exact = …`. FORM.md:228 is reworded to match that flag in T and W. The flag sets two things, and they explain all the score differences:
- **all faults or the first fault only:** K and Q print every fault of a stock. T and W print only the first one, and their FORM says so.
- **generic fix or exact fix:** K and T give a generic fix. Q and W name the base class to drop and the misspelled method to rename, and they stop asking for a `def fingerprint` that the class already has.

Every line in every port names the stock and the line of its class: `App at tests/flaskr/test_blog.py:22`. No seed ran with no fault, so no cell is "no fault".

**1. Table** (criterion 8: what the line tells)

| version | seed 1 | seed 2 | seed 3 | seed 4 | seed 5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | not scored | not scored | not scored | not scored | not scored |
| PORT_M (oxitest) | not scored | not scored | not scored | not scored | not scored |
| PORT_K (all faults, generic fix) | 3 | 3 | 3 | 5 | 3 |
| PORT_Q (all faults, exact fix) | 5 | 5 | 5 | 5 | 5 |
| PORT_T (first fault, generic fix) | 3 | 3 | 3 | 2 | 2 |
| PORT_W (first fault, exact fix) | 5 | 5 | 5 | 2 | 3 |

What the scores mean:
- **5:** the line tells what broke, which stock and the exact change.
- **4:** all three, with noise.
- **3:** what broke and which stock, but the change is left open, partly wrong, or a second fault is hidden.
- **2:** the root fault is hidden, or the shown fix cannot finish the job.
- **1:** nothing usable.

**2. Evidence per score**

All output is in `/tmp/rate.An0uWl/blind/rater3/_review/out_<P>_s<n>.txt`. In each run, the line below is repeated under all 12 refused flaskr cases. Every seed run exits 1.

ORIGINAL_pytest and PORT_M: their `app` is a plain fixture function, not an `App` class (`conftest.py:16 def app():`, `__fixtures__.py:25 def app(tmp: TempDir)`). No seed applies, so all cells are not scored.

PORT_K
- **Seed 1 (3):** `subclasses Samples and Checkpoints: drop one of them`. The line tells what broke and where, but not which base to drop. I tested the wrong pick (drop Samples): the next run gave 3 new faults, "lacks open / checkpoint / restore of Checkpoints" (`out_K_seed1_dropS.txt`).
- **Seed 2 (3):** `[stock-without-fingerprints] … subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)`. "Add Fingerprints" is right. "And def fingerprint" asks for a method that App already has at :44.
- **Seed 3 (3):** `App at …:22 lacks discard of Samples: add def discard(self, value, /)`. The line says "add" where the right fix is a rename. It points at :22, not at `dicard` on :39. Followed literally, it leaves the real teardown in a dead method.
- **Seed 4 (5):** two lines, `lacks discard of Samples: add def discard(self, value, /)` and `App.sample yields at …:37: return the value, and undo it in discard`. Together they say all of it: return instead of yield, and move the teardown into a new `discard`. Nit: the consequence (no discard) prints before the cause (the yield).
- **Seed 5 (3):** both faults print, but each carries its own flaw: the redundant `and def fingerprint(…)` and "add def discard" in place of the rename.

PORT_Q
- **Seed 1 (5):** `drop Checkpoints, as App has no method of it`. It gives the target and the reason.
- **Seed 2 (5):** `… subclasses Samples and no Fingerprints: add Fingerprints`. Exact.
- **Seed 3 (5):** `lacks discard of Samples: rename dicard at tests/flaskr/test_blog.py:39 to discard`. It gives the cause, the line and the fix.
- **Seed 4 (5):** the same two lines as K. The exact fix adds nothing here, and nothing is missing.
- **Seed 5 (5):** two lines, `add Fingerprints` and `rename dicard at …:39 to discard`. One run surfaces both faults with exact fixes.

PORT_T
- **Seed 1 (3):** the same line as K, `drop one of them`.
- **Seed 2 (3):** the same line as K, with the redundant `and def fingerprint(self, value, /)`.
- **Seed 3 (3):** the same line as K, `add def discard(self, value, /)`.
- **Seed 4 (2):** one line only, `lacks discard of Samples: add def discard(self, value, /)`. The yield, which is the root fault, is not shown, and the line does not say what the new method should hold (that code sits after the yield). I added an empty `discard` and ran again: the run gave `App.sample yields at …:37: return the value, and undo it in discard` (`out_T_seed4_fix1.txt`). It takes two runs.
- **Seed 5 (2):** one line only, the stock-without-fingerprints line with the redundant `and def fingerprint`. The misspelled `discard` is hidden. After I added Fingerprints, the next run gave `lacks discard of Samples: add def discard(self, value, /)` (`out_T_seed5_fix1.txt`). It takes two runs, and both lines are imprecise.

PORT_W
- **Seed 1 (5):** `drop Checkpoints, as App has no method of it`.
- **Seed 2 (5):** `add Fingerprints`.
- **Seed 3 (5):** `rename dicard at tests/flaskr/test_blog.py:39 to discard`.
- **Seed 4 (2):** the same as T, one line `lacks discard of Samples: add def discard(self, value, /)`. The exact fix finds nothing to rename, and the yield shows only on the next run (`out_W_seed4_fix1.txt`).
- **Seed 5 (3):** one line, `… subclasses Samples and no Fingerprints: add Fingerprints`. The shown fault is exact, but the misspelling is hidden. The next run gave `rename dicard at …:39 to discard` (`out_W_seed5_fix1.txt`).

**3. Strong and weak points**

- **PORT_K.** It shows every fault in one run, which matters most in seed 4, where the yield line explains the "lacks discard" line. Its weakness is fix wording that is generic or wrong for the class at hand:
  - "drop one of them", where the wrong pick gave 3 new faults;
  - "and def fingerprint" for a method that exists at :44;
  - "add def discard" where `dicard` at :39 needs a rename.
- **PORT_Q.** It shows every fault, each with an exact fix and a line number: the `drop Checkpoints, as App has no method of it` line, and the rename to `discard` with its line. Seeds 4 and 5 were each fully told in one run. I saw no weak point on these seeds. Its prints match K on seed 4, where exactness has nothing to add.
- **PORT_T.** Every line names the stock and its line. Its weaknesses stack:
  - It shows the first fault only, and no line says that more faults may follow: "more" occurs 0 times in `out_T_s4/s5`.
  - The generic fix wording has the same flaws as K.
  - Seeds 4 and 5 each needed a second run. In seed 4 the hidden fault is the root cause.
- **PORT_W.** Each single fault it prints carries an exact fix: seeds 1, 2 and 3 all scored 5. Its weakness is the first-fault-only rule:
  - In seed 4, the shown line (add discard) is a consequence of the hidden yield.
  - In seed 5, the rename appears only on the next run.
  - No line says "first of N".

**4.** There is no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**

- **Repeated lines.** One fault on one class prints 12 times, once per refused test or case, and 24 times when there are two faults. The count line says "12 refused" but never names App as the single cause. This is the same in all four ports.
- **Inconsistent layout.** A test with one case prints "refused: … so none of its 1 case(s) runs", but a test with several cases prints one refused line per case. The same stock fault therefore appears in two layouts.
- **Fault order.** In K and Q, the missing-method faults print before the yield fault, so seed 4 shows the consequence before the cause (`run.py` `stock_fault`, the yield check runs after the missing-method loop).
- **Rename hint scope (off-seed).** The exact fix's rename hint only looks at methods that do not belong to a stock base (`own` in `run.py stock_fault`). When I dropped Samples in seed 1 under Q, App still had `sample` and `discard`, yet Q gave no "rename sample to open" hint, only 3 "add def …" lines (`out_Q_seed1_dropS.txt`).
- **Docs match behaviour.** FORM.md:228 in K and Q ("A refusal names every fault at once") and in T and W ("…a refusal of a stock names only its first fault") each match what its runner did.

I did not run ORIGINAL_pytest or PORT_M, because all their cells are not scored, and I did not run the type checkers. The seeded files are in `/tmp/rate.An0uWl/blind/rater3/_review/seeds/`, and my port copies are `/tmp/rate.An0uWl/blind/rater3/_review/PORT_<P>_s<n>/`.
