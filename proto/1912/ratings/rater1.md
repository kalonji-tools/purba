**1. Scores (criterion 8)**

| | both | one left | and a broken file |
|---|---|---|---|
| V | 2 | 4 | 4 |
| W | 3 | 3 | 2 |
| X | 5 | 5 | 3 |
| Y | 4 | 4 | 3 |
| Z | 2 | 1 | 2 |

| | older command |
|---|---|
| L1 | 5 |
| L2 | 2 |
| L3 | 3 |
| L4 | 1 |
| L5 | 2 |
| L6 | 1 |

**2. V to Z**

V
- Strong: names both faults, with `raised in close() at shop/shelf.py:14`. On one left and on a broken file it offers the whole run (`rerun: purba --random-seed 2112013436`). That covers everything and never said "clean" too early.
- Weak: on both, `rerun 1 failed:` leaves out the project error counted one line above, without saying so.
- Step 2: the offer gave `1 case: 1 passed`, exit 0. It reads as done. **Not true**: the shelf fault was still there.
- `rerun:` has no count: it repeats 22 cases for one error without saying so.

W
- Strong: the end lists `FAILED …test_progressive_format` and `ERROR …test_a_lent_book_is_out`, each with a reason, plus source and a caret.
- Weak: offers nothing for running again on any screen. I used `pytest --lf` from my own knowledge.
- Step 2: `--lf` gave `2 passed, 1 error`, exit 1. It did not say done. True.
- Broken file: `Interrupted: 1 error during collection`. No test ran, and nothing says that the shelf error is still there.

X
- Strong: `rerun 1 failed, 1 project error:` uses the words and counts of the line above, `1 failed; 1 project error`, so you can check that nothing is left out.
- Step 2: `2 cases: 2 passed; 1 project error`, then `rerun 1 project error:`, exit 4. It did not say done. True.
- Weak: a broken file gives `2 project errors`, then `rerun 1 project error:`. It can be read as either one. It is the shelf; the broken file is dropped without a word.
- After that offer, the next screen says only `1 project error`. With the shelf mended, the same offer said `1 case: 1 passed`, exit 0, while the file was still broken. Not true as "done".

Y
- Strong: same cover as X, and `1 passed with a project error` says which kind of case comes back.
- Step 2: `2 cases: 2 passed; 1 project error`, exit 4. It did not say done. True.
- Weak: `rerun 1 failed, 1 passed with a project error:` first reads as "1 failed, 1 passed": why run a passed test again?
- Broken file: same gap and same false clean end as X (`1 case: 1 passed`, exit 0).

Z
- Strong: the loguru failure is clear: both values, a caret, the test's own message.
- Weak: the shelf fault is only `1 warning  (--warnings to expand)`. One left ends `22 passed`, exit 0, which reads as clean. It is not.
- Step 2: no rerun offered. The one offer, `--warnings`, ran all 22 and showed `fixture 'shelf' teardown failed`, without file and line of the cause, still `22 passed`, exit 0. My own `--lf` gave `1 passed`, exit 0: says done, **not true**.
- Broken file: file, line and caret are given, but `collected 0 items`; nothing about the shelf.

**3. Almost the same screens**

V, X and Y differ only in the rerun line.
- Both: V's offer cost me a false clean end. X and Y brought the shelf error back.
- One left: V repeats 22 cases; X and Y repeat 1. All three offers are correct, before and after the mend.
- Broken file: V's offer covers both errors. X and Y cover one of two and do not say so. Y's "1 passed with…" lets you work out that it is not the broken file; X's words do not.
- When only the broken file is left, all three print the same `rerun: purba --random-seed …`, and that is right.

L1, L3, L5 and L6 have the same first screens. They differ only in the answer to the older command (section 4).

**4. L1 to L6** (commands counted after the two first runs)

- L1: 2 commands. Refused: `holds the failures of another run, with --random-seed 667054495, not 1982200334`. It gives both ways on, and `give the id of a test in place of @.purba/failed.q to keep 1982200334` brought back 322258. Leaves out: which test the file holds now, and the id to type.
- L2: 2 commands. No offer. `pytest --lf` ran the dice and the raffle, with new values (297490, not 530300), without saying so. The header `Using --randomly-seed=3430104663` then worked with the file name, but no screen says what it is for.
- L3: 2 commands. Refused, with the same reason as L1 and then nothing. True, but it does not say what to type. I joined the file name and the seed from the first screen: 436101 again.
- L4: gave up after 3. No offer, no seed on screen. `--lf` ran only the dice, a new run of the raffle gave 104556 (not 334990), and `--random-seed` is an `unexpected argument`.
- L5: 3 commands. Refused, then `pass --random-seed 2578514652 to run those`. I did so word for word and got the dice (696798). The only way it shows leads away from the raffle. Id plus old seed, my own idea, gave 881670.
- L6: 2 commands. Not refused: it ran the **dice** with the raffle's seed and showed 596731, which is neither earlier failure. No warning; only the test's name gives it away. Id plus old seed gave 411707.

**5. Rough edges**

- V, X, Y: the broken file's line gives no line number: `tests/test_new.py project error: SyntaxError: Expected a parameter or the end of the parameter list`.
- V, X, Y, L1, L3, L5, L6: `@.purba/failed.q` is overwritten by the next failing run, and the first screen does not say that its command goes stale.
- After a partial run, `1 case: 1 passed` never says that other cases did not run.
- Long lines break inside words and numbers at column 120 (`not 170079917` / `4`), which spoils reading a seed.

**How I worked**: for the `--lf` of Z I first repeated step 1, because `--warnings` had already run. For some later runs I filtered out passing lines or read only the end of the screen. The commands on screen name the runners (`purba`, `pytest`, `oxitest`), so only V, X, Y and L1, L3, L5, L6 were blind among themselves. My session also loaded general notes on the purba project by itself; I used none for scoring.
