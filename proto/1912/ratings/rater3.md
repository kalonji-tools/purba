REPORT, reviewer 3

1. SCORES, criterion 8

| | both | one left | a broken file |
|---|---|---|---|
| V | 4 | 4 | 3 |
| W | 5 | 5 | 2 |
| X | 2 | 1 | 2 |
| Y | 4 | 4 | 3 |
| Z | 3 | 3 | 4 |

| | older command |
|---|---|
| L1 | 5 |
| L2 | 1 |
| L3 | 1 |
| L4 | 3 |
| L5 | 3 |
| L6 | 3 |

2. V TO Z

V
- Strong: both faults come with source, and again at the end: "FAILED ...test_progressive_format", "ERROR ...test_a_lent_book_is_out - RuntimeError", "1 failed, 21 passed, 1 error".
- Weak: no screen offers a command to run again.
- Step 2: my own `pytest --lf` gave "2 passed, 1 error". Not done; true.
- Broken file: line and caret are shown, but "Interrupted: 1 error during collection" stops everything. The shelf fault is not on the screen, so "1 error" can be read as "only one thing is wrong".

W
- Strong: "21 passed, 1 failed; 1 project error", then "rerun 1 failed, 1 project error: purba @.purba/failed.q ...". Same words in both lines: I saw at once that the run covers everything.
- Step 2: "2 cases: 2 passed; 1 project error". Not done; true.
- One left: "rerun 1 project error" ran exactly that case. After the mend: "1 case: 1 passed"; true.
- Weak, broken file: "2 project errors", then "rerun 1 project error". It can be read as either one; it is the shelf. With `shop/` mended and the file still broken, the offered run gave "1 case: 1 passed", exit 0. That looks done and is false.

X
- Strong: the loguru failure is clear: left, right and a caret.
- Weak, both: "1 failed · 21 passed"; the shelf fault is only "1 warning  (--warnings to expand)", with no word of a broken teardown.
- Step 2: no run-again offer, only `--warnings`. It gave "22 passed", exit 0, plus a box "fixture 'shelf' teardown failed". My own `--lf` (tried later, same state) gave "1 passed" and no warning. Both look done; false.
- One left: "22 passed", exit 0. A tester stops here.
- Broken file: good line and caret, but "collected 0 items" and "1 collection error" hide the shelf fault, and do not say that 22 tests did not run.

Y
- Strong: "rerun 1 failed, 1 passed with a project error" covers both, and explains why a "passed" test runs again.
- Step 2: "2 cases: 2 passed; 1 project error". Not done; true.
- Weak: "rerun 1 passed ..." made me stop: why run a pass again? For **both**, the line can also be read as two tests that share one error.
- Broken file: under "2 project errors", "rerun 1 passed with a project error" tells which one: the test. It does not say that the file is left out. With `shop/` mended and the file still broken: "1 case: 1 passed", exit 0; false.

Z
- Both: the count line names both kinds, but the offer is "rerun 1 failed". The project error is left out without a word.
- Step 2: "1 case: 1 passed", exit 0, nothing else. It reads as done; false. It misled me most of steps 1 to 4.
- One left: "rerun: purba --random-seed 1438762526" runs the whole project, but does not say so, or why. After the mend, "22 cases: 22 passed" is true of everything.
- Broken file: the same offer covers everything. With only `shop/` mended it still said "22 passed; 1 project error"; true.

3. ALMOST THE SAME SCREEN: W, Y, Z

Only the "rerun" line differs.
- Both: W and Y run both faults, Z only the failure. In Z that cost me the shelf fault until I ran the whole project.
- One left: W and Y run 1 case, Z runs 22: wider than needed, but its green means more.
- Broken file: W and Y drop the file in silence, Z keeps it.
- W against Y: W matches the count line and reads faster. Y is more exact, but odd at first sight. With a broken file W left me guessing; Y did not.

L1, L3, L5 and L6 print the same kind of first screens; only the answer to the older command differs.

4. L1 TO L6 (commands after the two first runs)

L1: 2 commands. Refused: "holds the failures of another run, with --random-seed 3201538220, not 4050356583: pass --random-seed 3201538220 to run those, or give the id of a test in place of @.purba/failed.q to keep 4050356583". I did the second (`purba test_raffle.py::test_a_ticket_is_at_most_1000 --random-seed 4050356583`): 183089 again. It says what, why and both ways out. It leaves out which test the file holds.

L2: never. The first screen offers nothing and shows no seed. Running test_raffle.py again gave 439751, not 151932; `--lf` gave 110617. I saw no seed option in its help.

L3: 2 commands. The older command ran test_dice.py with the raffle's seed, without a warning: "reading   611189", a value from neither first screen. Only the test name shows the mistake, and "rerun 1 failed" offers it again. It misled me. My own `purba test_raffle.py --random-seed 1749212810` gave 460125.

L4: 1 command, my own. Nothing offered, but the header has "Using --randomly-seed=441385055". `pytest test_raffle.py --randomly-seed=441385055` gave 153393 again. No line says that the header serves this purpose.

L5: 2 commands. Refused: "holds the failures of another run, with --random-seed 2661665851, not 2956624569". Clear on why, but no next step. My own `purba test_raffle.py --random-seed 2956624569` gave 401293.

L6: 3 commands; 2 if you see through "those". Refused as L5, plus "pass --random-seed 1287438331 to run those". Word for word, that gave the dice (713708). It is correct, but the only way out shown, and it leads away from the raffle. My own `purba test_raffle.py --random-seed 3299485771` gave 994428.

5. ROUGH EDGES (not scored)

- W, Y, Z: the broken file gets a "SyntaxError: ..." with no line number, on the first line, far above the end.
- W, Y, Z: one test prints "passed" and then "project error"; I read it twice.
- L1, L5, L6: at 120 columns the refusal is cut inside a seed ("405035658" / "3"), which is risky to copy.
- V: a one-line syntax error comes under a long traceback of the runner's own files.
- X: `--help` calls `--warnings` "captured Python warnings"; I did not expect a broken teardown there.
